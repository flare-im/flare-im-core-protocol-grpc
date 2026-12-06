//! 时间换算。本 crate 不读系统时钟，所有「现在」都由调用方以 Unix 毫秒传入。

use time::{OffsetDateTime, format_description::well_known::Rfc3339};

pub const SECOND_MS: i64 = 1_000;
pub const MINUTE_MS: i64 = 60 * SECOND_MS;
pub const HOUR_MS: i64 = 60 * MINUTE_MS;
pub const DAY_MS: i64 = 24 * HOUR_MS;

/// 解析 RFC 3339 时间为 Unix 毫秒；格式错误返回 `None`。
pub fn parse_rfc3339_ms(value: &str) -> Option<i64> {
    if !matches!(value.as_bytes().get(10), Some(b'T' | b't' | b' ')) {
        return None;
    }
    let time = OffsetDateTime::parse(value, &Rfc3339).ok()?;
    i64::try_from(time.unix_timestamp_nanos().div_euclid(1_000_000)).ok()
}

/// Unix 毫秒格式化为 RFC 3339（UTC，秒精度）。超出 RFC 3339 范围时退回纪元，
/// 只用于开发模式合成清单与签名工具，不参与校验判定。
pub fn format_rfc3339_ms(ms: i64) -> String {
    OffsetDateTime::from_unix_timestamp(ms.div_euclid(SECOND_MS))
        .ok()
        .and_then(|time| time.format(&Rfc3339).ok())
        .unwrap_or_else(|| "1970-01-01T00:00:00Z".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc3339_round_trip() {
        let ms = parse_rfc3339_ms("2026-11-04T08:00:00Z").unwrap();
        assert_eq!(ms, 1_793_779_200_000);
        assert_eq!(format_rfc3339_ms(ms), "2026-11-04T08:00:00Z");
        assert_eq!(parse_rfc3339_ms("2026-11-04 09:00:00+01:00"), Some(ms));
        assert_eq!(parse_rfc3339_ms("2026-11-04_08:00:00Z"), None);
        assert_eq!(parse_rfc3339_ms("2026-11-04 08:00"), None);
        assert_eq!(parse_rfc3339_ms("1969-12-31T23:59:59.9999Z"), Some(-1));
        assert_eq!(format_rfc3339_ms(-1), "1969-12-31T23:59:59Z");
    }
}
