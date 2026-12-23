//! 定时签到调度器。
//!
//! 设计目标（针对 OpenWrt / 5G 弱网与无 RTC 电池设备）：
//! 1. **时钟与网络双门禁**：1970 开机时钟（NTP 未同步）和 DNS/TCP 不可达时只等待，
//!    不消耗任何签到尝试次数，网络/时钟恢复后下一次心跳立即补签。
//! 2. **当日未成功即幂等待办**：不再用「内存里触发过一次就永不重试」的 `fired_on`；
//!    以 `state.json` 的 `signed_today` 为幂等真值，部分成功（`partial`）同样会补签未完成项。
//! 3. **指数退避 + 持久化进度**：失败后按 5m / 10m / 20m / 30m / 60m 退避重试，
//!    尝试次数与下次重试时间落盘 `scheduler-state.json`，重启后不会失忆或重试风暴。
//! 4. **配置变更即时唤醒**：修改签到时间或重试次数后通过 `Notify` 立即重算，无需等满 15s。

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::service::{self, AppState};

const TICK_INTERVAL: Duration = Duration::from_secs(15);
const STATE_FILE: &str = "scheduler-state.json";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct AccountScheduleProgress {
    #[serde(default)]
    pub date: String,
    /// 当日已执行的计划尝试次数（首次 + 已发生的重试）。
    #[serde(default)]
    pub attempts: u32,
    #[serde(default)]
    pub next_retry_unix: i64,
    /// 「今日尝试次数已用尽」提示是否已打过，避免每 15s 刷日志。
    #[serde(default)]
    pub exhausted_notified: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct PersistedProgress {
    #[serde(default)]
    accounts: HashMap<String, AccountScheduleProgress>,
}

/// 运行期调度状态（存放在 `AppState.scheduler_state` 的 std Mutex 中）。
///
/// 约束：任何持锁分支都不得跨越 `.await`（锁内只做内存更新与 <1KB 的原子落盘）。
#[derive(Debug, Default)]
pub(crate) struct SchedulerRuntime {
    pub accounts: HashMap<String, AccountScheduleProgress>,
    pub clock_ok: bool,
    pub network_ok: bool,
    pub last_offline_log_unix: i64,
}

pub(crate) fn load_runtime(store: &crate::store::Store) -> SchedulerRuntime {
    let accounts = load_accounts_from_file(store.data_dir()).unwrap_or_default();
    SchedulerRuntime {
        accounts,
        clock_ok: true,
        network_ok: true,
        last_offline_log_unix: 0,
    }
}

fn load_accounts_from_file(dir: &Path) -> Result<HashMap<String, AccountScheduleProgress>, String> {
    let path = dir.join(STATE_FILE);
    let content = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let parsed: PersistedProgress =
        serde_json::from_str(&content).map_err(|e| format!("解析 {STATE_FILE} 失败：{e}"))?;
    Ok(parsed.accounts)
}

fn persist_accounts(dir: &Path, accounts: &HashMap<String, AccountScheduleProgress>) {
    let body = match serde_json::to_vec(&PersistedProgress {
        accounts: accounts.clone(),
    }) {
        Ok(v) => v,
        Err(e) => {
            tracing_eprintln(format!("序列化调度进度失败：{e}"));
            return;
        }
    };
    let tmp: PathBuf = dir.join(format!("{STATE_FILE}.tmp"));
    if let Err(e) = std::fs::write(&tmp, &body) {
        tracing_eprintln(format!("写入调度进度临时文件失败：{e}"));
        return;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600));
    }
    if let Err(e) = std::fs::rename(&tmp, dir.join(STATE_FILE)) {
        tracing_eprintln(format!("替换调度进度文件失败：{e}"));
    }
}

fn tracing_eprintln(msg: String) {
    eprintln!("[scheduler] {msg}");
}

fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// 第 `attempts` 次失败后的退避秒数（attempts 已含刚失败的那一次）。
fn backoff_secs(attempts: u32) -> i64 {
    match attempts {
        0 | 1 => 300,
        2 => 600,
        3 => 1_200,
        4 => 1_800,
        _ => 3_600,
    }
}

pub(crate) fn max_daily_attempts(max_retries: u32) -> u32 {
    max_retries.clamp(0, 20).saturating_add(1)
}

#[derive(Debug, Default, PartialEq, Eq)]
struct DuePlan {
    due_ids: Vec<String>,
    deferred_count: usize,
}

/// 纯函数计算当前应执行的账号集合，便于覆盖各类边界单测。
///
/// 判定规则：
/// - 今日已成功（`signed_today`）→ 跳过；
/// - 未到今日设定时刻（`HH:MM` 字典序比较）→ 跳过；
/// - 当日已尝试次数达到上限 → 计入 `deferred_count`（并在后续打一次耗尽提示）；
/// - 仍在退避等待期 → 计入 `deferred_count`；
/// - 其余全部进入 `due_ids`（断网恢复、重启补签、修改时间到更早时刻自然覆盖）。
fn compute_due(
    now_hhmm: &str,
    today: &str,
    now_unix: i64,
    config: &crate::models::Config,
    accounts: &[(String, bool)],
    progress: &HashMap<String, AccountScheduleProgress>,
) -> DuePlan {
    let default_norm =
        crate::time::normalize_hhmm(&config.default_schedule).unwrap_or_else(|| "06:10".into());
    let limit = max_daily_attempts(config.max_retries);
    let mut plan = DuePlan::default();

    for (id, signed_today) in accounts {
        if *signed_today {
            continue;
        }
        let sched = config
            .schedules
            .get(id)
            .and_then(|s| crate::time::normalize_hhmm(s))
            .unwrap_or_else(|| default_norm.clone());
        if now_hhmm < sched.as_str() {
            continue;
        }
        if let Some(p) = progress.get(id) {
            if p.date == today && (p.attempts >= limit || now_unix < p.next_retry_unix) {
                plan.deferred_count += 1;
                continue;
            }
        }
        plan.due_ids.push(id.clone());
    }
    plan
}

/// 手动/计划任务成功后清理对应账号的重试进度。
pub(crate) fn clear_progress_for(state: &AppState, ids: &[String]) {
    let mut guard = state.scheduler_state.lock().unwrap();
    let before = guard.accounts.len();
    for id in ids {
        guard.accounts.remove(id);
    }
    if guard.accounts.len() != before {
        persist_accounts(state.store.data_dir(), &guard.accounts);
    }
}

/// 签到时间或重试次数调整后：重置未成功账号的退避与当日计数，并立即唤醒调度器。
pub(crate) fn reset_progress_for_change(state: &AppState, only: Option<&str>) {
    let today = crate::time::shanghai_date();
    let mut guard = state.scheduler_state.lock().unwrap();
    guard.accounts.retain(|id, p| {
        if only.is_some_and(|target| target != id.as_str()) {
            return true;
        }
        if p.date != today {
            return false;
        }
        p.attempts = 0;
        p.next_retry_unix = 0;
        p.exhausted_notified = false;
        true
    });
    persist_accounts(state.store.data_dir(), &guard.accounts);
    drop(guard);
    state.scheduler_notify.notify_one();
}

pub(crate) fn progress_snapshot(state: &AppState) -> HashMap<String, AccountScheduleProgress> {
    let today = crate::time::shanghai_date();
    state
        .scheduler_state
        .lock()
        .unwrap()
        .accounts
        .iter()
        .filter(|(_, p)| p.date == today)
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

pub(crate) fn health_snapshot(state: &AppState) -> (bool, bool) {
    let guard = state.scheduler_state.lock().unwrap();
    (guard.clock_ok, guard.network_ok)
}

fn prune_and_upsert_before_run(
    state: &AppState,
    due_ids: &[String],
    today: &str,
    valid_ids: &HashSet<String>,
) {
    let mut guard = state.scheduler_state.lock().unwrap();
    guard
        .accounts
        .retain(|id, p| p.date == today && valid_ids.contains(id));
    for id in due_ids {
        let entry = guard
            .accounts
            .entry(id.clone())
            .or_insert_with(|| AccountScheduleProgress {
                date: today.to_string(),
                ..Default::default()
            });
        entry.date = today.to_string();
        entry.attempts = entry.attempts.saturating_add(1);
        entry.next_retry_unix = 0;
        entry.exhausted_notified = false;
    }
    persist_accounts(state.store.data_dir(), &guard.accounts);
}

pub fn spawn(state: Arc<AppState>) {
    tokio::spawn(async move {
        state.push_log_category(
            "info",
            "scheduler",
            format!(
                "定时调度器已启动：以今日已签状态幂等判断，时钟/网络未就绪不消耗重试次数（心跳 {}s，修改配置即时唤醒）",
                TICK_INTERVAL.as_secs()
            ),
        );
        let mut interval = tokio::time::interval(TICK_INTERVAL);
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

        loop {
            tokio::select! {
                _ = interval.tick() => {}
                _ = state.scheduler_notify.notified() => {}
            }

            if !crate::time::clock_plausible() {
                let mut guard = state.scheduler_state.lock().unwrap();
                let should_log = guard.clock_ok || guard.last_offline_log_unix + 1800 < now_unix();
                guard.clock_ok = false;
                if should_log {
                    guard.last_offline_log_unix = now_unix();
                }
                drop(guard);
                if should_log {
                    state.push_log_category("warn", "scheduler", "系统时钟尚未完成 NTP 同步，暂缓定时签到判定（校时后自动执行，不消耗重试次数）"
                            .into(),
                    );
                }
                continue;
            }

            let now_hhmm = crate::time::shanghai_hhmm();
            let today = crate::time::shanghai_date();
            let now_ts = now_unix();

            let (accounts_info, name_map, config, valid_ids) = {
                let accounts = state.accounts.read().await;
                let st_map = state.state.read().await;
                let config = state.config.read().await;
                let info: Vec<(String, bool)> = accounts
                    .iter()
                    .map(|a| {
                        let signed = st_map.get(&a.id).is_some_and(|d| d == &today);
                        (a.id.clone(), signed)
                    })
                    .collect();
                let names: HashMap<String, String> = accounts
                    .iter()
                    .map(|a| (a.id.clone(), a.name.clone()))
                    .collect();
                let ids: HashSet<String> = accounts.iter().map(|a| a.id.clone()).collect();
                (info, names, config.clone(), ids)
            };

            let plan = {
                let guard = state.scheduler_state.lock().unwrap();
                compute_due(
                    &now_hhmm,
                    &today,
                    now_ts,
                    &config,
                    &accounts_info,
                    &guard.accounts,
                )
            };

            // 顺便清理跨日/已删账号残留，并打一次「尝试次数耗尽」提示（每日一次）。
            let mut exhausted_ids: Vec<(String, u32)> = Vec::new();
            {
                let mut guard = state.scheduler_state.lock().unwrap();
                let before = guard.accounts.len();
                guard
                    .accounts
                    .retain(|id, p| p.date == today && valid_ids.contains(id));
                let mut dirty = guard.accounts.len() != before;
                for (id, _) in &accounts_info {
                    if plan.due_ids.contains(id) {
                        continue;
                    }
                    let sched = config
                        .schedules
                        .get(id)
                        .and_then(|s| crate::time::normalize_hhmm(s))
                        .unwrap_or_else(|| config.default_schedule.clone());
                    if now_hhmm.as_str() < sched.as_str() {
                        continue;
                    }
                    if let Some(p) = guard.accounts.get_mut(id) {
                        if !p.exhausted_notified
                            && p.attempts >= max_daily_attempts(config.max_retries)
                        {
                            p.exhausted_notified = true;
                            exhausted_ids.push((id.clone(), p.attempts));
                            dirty = true;
                        }
                    }
                }
                if dirty {
                    persist_accounts(state.store.data_dir(), &guard.accounts);
                }
            }
            for (id, attempts) in exhausted_ids {
                let name = name_map.get(&id).map(String::as_str).unwrap_or("未知账号");
                state.push_account_log(
                    "warn",
                    "scheduler",
                    &id,
                    name,
                    format!("今日定时签到已达最大尝试次数 {attempts}，暂停自动重试；可修改签到时间重新触发或手动签到"),
                );
            }

            if plan.due_ids.is_empty() {
                continue;
            }

            // 时钟正常且存在待签到账号：先做上游网络预检，避免断网时白白消耗尝试次数。
            if let Err(reason) = state.api.network_ready().await {
                let should_log = {
                    let mut guard = state.scheduler_state.lock().unwrap();
                    guard.network_ok = false;
                    if guard.last_offline_log_unix + 1800 < now_ts {
                        guard.last_offline_log_unix = now_ts;
                        true
                    } else {
                        false
                    }
                };
                if should_log {
                    state.push_log_category("warn", "scheduler", format!(
                            "有 {} 个账号已到签到时间，但当前网络未就绪（{}），将在网络恢复后自动补签（本次不消耗重试次数）",
                            plan.due_ids.len(),
                            reason
                        ),
                    );
                }
                continue;
            }
            {
                let mut guard = state.scheduler_state.lock().unwrap();
                guard.clock_ok = true;
                guard.network_ok = true;
            }

            prune_and_upsert_before_run(&state, &plan.due_ids, &today, &valid_ids);
            state.push_log_category(
                "info",
                "scheduler",
                format!(
                    "定时任务触发：北京时间 {now_hhmm}，执行/补签 {} 个账号（延后 {} 个）",
                    plan.due_ids.len(),
                    plan.deferred_count
                ),
            );

            let result = service::run_scheduled_signin(&state, Some(&plan.due_ids)).await;
            let finished_ts = now_unix();
            let mut retry_logs: Vec<(String, String, String, u32)> = Vec::new();
            {
                let mut guard = state.scheduler_state.lock().unwrap();
                for r in &result.accounts {
                    match r.status.as_str() {
                        "success" | "skipped" => {
                            guard.accounts.remove(&r.id);
                        }
                        _ => {
                            if let Some(p) = guard.accounts.get_mut(&r.id) {
                                p.next_retry_unix = finished_ts + backoff_secs(p.attempts);
                                let remaining = max_daily_attempts(config.max_retries)
                                    .saturating_sub(p.attempts);
                                retry_logs.push((
                                    r.name.clone(),
                                    r.id.clone(),
                                    r.error.clone().unwrap_or_else(|| "部分项目未成功".into()),
                                    remaining,
                                ));
                            }
                        }
                    }
                }
                // 若配置在本轮执行期间把 only 列表中部分账号清空（例如删除账号），移除幽灵项。
                guard.accounts.retain(|id, _| valid_ids.contains(id));
                persist_accounts(state.store.data_dir(), &guard.accounts);
            }

            for (name, id, err, remaining) in retry_logs {
                state.push_account_log(
                    "warn",
                    "scheduler",
                    &id,
                    &name,
                    format!("本次定时签到未完成（{err}），已按指数退避安排自动重试（剩余 {remaining} 次）"),
                );
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn acc(id: &str, signed: bool) -> (String, bool) {
        (id.to_string(), signed)
    }

    fn cfg(
        default_schedule: &str,
        schedules: HashMap<String, String>,
        max_retries: u32,
    ) -> crate::models::Config {
        crate::models::Config {
            default_schedule: default_schedule.to_string(),
            schedules,
            max_retries,
            ..Default::default()
        }
    }

    #[test]
    fn compute_due_skips_signed_and_future_schedule() {
        let mut schedules = HashMap::new();
        schedules.insert("b".to_string(), "20:00".to_string());
        let accounts = vec![acc("a", false), acc("b", false), acc("c", true)];
        let config = cfg("06:10", schedules, 5);
        let plan = compute_due(
            "10:00",
            "2026-12-23",
            1_000_000,
            &config,
            &accounts,
            &HashMap::new(),
        );
        assert_eq!(plan.due_ids, vec!["a".to_string()]);
    }

    #[test]
    fn compute_due_retries_after_backoff_and_stops_at_cap() {
        let mut progress = HashMap::new();
        progress.insert(
            "a".to_string(),
            AccountScheduleProgress {
                date: "2026-12-23".into(),
                attempts: 1,
                next_retry_unix: 2_000,
                exhausted_notified: false,
            },
        );
        let config = cfg("06:10", HashMap::new(), 2);
        let accounts = vec![acc("a", false)];
        let before_backoff =
            compute_due("10:05", "2026-12-23", 1_000, &config, &accounts, &progress);
        assert_eq!(before_backoff.deferred_count, 1);
        assert!(before_backoff.due_ids.is_empty());

        let after_backoff =
            compute_due("10:05", "2026-12-23", 2_001, &config, &accounts, &progress);
        assert_eq!(after_backoff.due_ids, vec!["a".to_string()]);

        // 当日达到 max_retries=1（共 2 次）后停止；新的一天进度自动失效
        progress.insert(
            "a".to_string(),
            AccountScheduleProgress {
                date: "2026-12-23".into(),
                attempts: 2,
                next_retry_unix: 0,
                exhausted_notified: false,
            },
        );
        let capped_cfg = cfg("06:10", HashMap::new(), 1);
        let capped = compute_due(
            "11:00",
            "2026-12-23",
            9_999,
            &capped_cfg,
            &accounts,
            &progress,
        );
        assert!(capped.due_ids.is_empty());
        assert_eq!(capped.deferred_count, 1);
        let next_day = compute_due(
            "06:10",
            "2026-12-24",
            10_000,
            &capped_cfg,
            &accounts,
            &progress,
        );
        assert_eq!(next_day.due_ids, vec!["a".to_string()]);
    }

    #[test]
    fn schedule_change_to_earlier_time_runs_if_unsigned() {
        let accounts = vec![acc("a", false)];
        let mut schedules = HashMap::new();
        schedules.insert("a".to_string(), "08:00".to_string());
        // 当日早些时候已在旧时间触发过（attempts=1），改时间且未完成仍可执行
        let mut progress = HashMap::new();
        progress.insert(
            "a".to_string(),
            AccountScheduleProgress {
                date: "2026-12-23".into(),
                attempts: 1,
                next_retry_unix: 0,
                exhausted_notified: false,
            },
        );
        let config = cfg("06:10", schedules, 5);
        let plan = compute_due("08:00", "2026-12-23", 50_000, &config, &accounts, &progress);
        assert_eq!(plan.due_ids, vec!["a".to_string()]);
        assert!(crate::time::valid_hhmm("06:10"));
    }
}
