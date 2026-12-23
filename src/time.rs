//! 上海时区时间辅助。

use chrono::{FixedOffset, Utc};

pub fn shanghai_offset() -> FixedOffset {
    FixedOffset::east_opt(8 * 3600).expect("UTC+8")
}

pub fn now_shanghai() -> chrono::DateTime<FixedOffset> {
    Utc::now().with_timezone(&shanghai_offset())
}

/// `2026-08-21T12:00:00+08:00`
pub fn shanghai_datetime() -> String {
    now_shanghai().format("%Y-%m-%dT%H:%M:%S+08:00").to_string()
}

/// `2026-08-21`
pub fn shanghai_date() -> String {
    now_shanghai().format("%Y-%m-%d").to_string()
}

/// `12:00`
pub fn shanghai_hhmm() -> String {
    now_shanghai().format("%H:%M").to_string()
}

/// `2026/08/21 12:00:00`
pub fn log_ts() -> String {
    now_shanghai().format("%Y/%m/%d %H:%M:%S").to_string()
}

/// 校验 "HH:MM"（小时、分钟均为两位数字，且范围合法）。
/// 统一入口，供 web / service / scheduler 共用，避免多处重复实现。
pub fn valid_hhmm(t: &str) -> bool {
    let parts: Vec<&str> = t.split(':').collect();
    if parts.len() != 2 || parts[0].len() != 2 || parts[1].len() != 2 {
        return false;
    }
    matches!(
        (parts[0].parse::<u32>(), parts[1].parse::<u32>()),
        (Ok(h), Ok(m)) if h < 24 && m < 60
    )
}

/// 判定 unix 时间戳是否对应合理日期（>= 2025-01-01 UTC）。
///
/// OpenWrt 无 RTC 电池的设备上电时内核时钟常回到 1970-01-01，NTP 校时前若直接
/// 按本地时钟触发补签，会把 `today` 记成 1970-01-01，甚至因 TLS 证书尚未生效而
/// 白白消耗失败重试次数。低于 2025 年的时钟一律视为「尚未完成校时」。
pub fn clock_timestamp_plausible(ts: i64) -> bool {
    ts >= 1_735_689_600 // 2025-01-01T00:00:00Z
}

/// 当前系统时钟是否已完成有效校时。
pub fn clock_plausible() -> bool {
    clock_timestamp_plausible(Utc::now().timestamp())
}

/// 将 "H:M" / "HH:MM" 归一化为零填充的 "HH:MM"；非法或空返回 None。
/// 归一化后可用字符串字典序直接比较时间先后。
pub fn normalize_hhmm(s: &str) -> Option<String> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    let (h, m) = s.split_once(':')?;
    let h: u32 = h.trim().parse().ok()?;
    let m: u32 = m.trim().parse().ok()?;
    if h > 23 || m > 59 {
        return None;
    }
    Some(format!("{:02}:{:02}", h, m))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_plausibility_rejects_epoch_and_1970_boot() {
        assert!(!clock_timestamp_plausible(0));
        assert!(!clock_timestamp_plausible(1_704_067_199)); // 2023-12-31
        assert!(clock_timestamp_plausible(1_735_689_600)); // 2025-01-01
        assert!(clock_timestamp_plausible(1_800_000_000)); // 2027-01-15
    }

    #[test]
    fn hhmm_normalization_still_strict() {
        assert_eq!(normalize_hhmm("6:10").as_deref(), Some("06:10"));
        assert!(normalize_hhmm("24:00").is_none());
        assert!(valid_hhmm("06:10"));
        assert!(!valid_hhmm("6:10"));
    }
}
