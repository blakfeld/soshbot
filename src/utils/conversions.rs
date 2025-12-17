use crate::http::error::AppError;
use anyhow::Result;

/// Safely convert i64 to u64 for timestamp values
/// 
/// SQLite stores timestamps as INTEGER (i64), but our Rust types use u64.
/// This function ensures safe conversion with proper error handling.
/// 
/// # Errors
/// Returns `AppError::Validation` if the value is negative (invalid timestamp)
/// 
/// # Examples
/// ```
/// use soshbot::utils::conversions::i64_to_u64;
/// 
/// let timestamp: i64 = 1699123456;
/// let result = i64_to_u64(timestamp).unwrap();
/// assert_eq!(result, 1699123456u64);
/// ```
pub fn i64_to_u64(val: i64) -> Result<u64, AppError> {
    if val < 0 {
        return Err(AppError::validation(&format!(
            "Invalid timestamp: negative value {}",
            val
        )));
    }
    Ok(val as u64)
}

/// Convert u64 to i64 for database storage
/// 
/// This is a safe conversion as u64 values within i64::MAX range
/// can always be represented as i64. For timestamps, this should
/// never be an issue in practice.
/// 
/// # Panics
/// This function will panic if the value exceeds i64::MAX.
/// In practice, this should never happen for timestamp values.
/// 
/// # Examples
/// ```
/// use soshbot::utils::conversions::u64_to_i64;
/// 
/// let timestamp: u64 = 1699123456;
/// let result = u64_to_i64(timestamp);
/// assert_eq!(result, 1699123456i64);
/// ```
pub fn u64_to_i64(val: u64) -> i64 {
    if val > i64::MAX as u64 {
        panic!("Timestamp value {} exceeds i64::MAX", val);
    }
    val as i64
}

/// Convert Option<i64> to Option<u64> for timestamp values
/// 
/// Returns None if the input is None, or if the value is negative.
/// 
/// # Examples
/// ```
/// use soshbot::utils::conversions::option_i64_to_u64;
/// 
/// let some: Option<i64> = Some(1699123456);
/// assert_eq!(option_i64_to_u64(some), Some(1699123456u64));
/// 
/// let none: Option<i64> = None;
/// assert_eq!(option_i64_to_u64(none), None);
/// 
/// let negative: Option<i64> = Some(-1);
/// assert_eq!(option_i64_to_u64(negative), None);
/// ```
pub fn option_i64_to_u64(val: Option<i64>) -> Option<u64> {
    val.and_then(|v| if v >= 0 { Some(v as u64) } else { None })
}

/// Convert Option<u64> to Option<i64> for database storage
/// 
/// # Panics
/// This function will panic if the value exceeds i64::MAX.
/// 
/// # Examples
/// ```
/// use soshbot::utils::conversions::option_u64_to_i64;
/// 
/// let some: Option<u64> = Some(1699123456);
/// assert_eq!(option_u64_to_i64(some), Some(1699123456i64));
/// 
/// let none: Option<u64> = None;
/// assert_eq!(option_u64_to_i64(none), None);
/// ```
pub fn option_u64_to_i64(val: Option<u64>) -> Option<i64> {
    val.map(u64_to_i64)
}

/// Convert Option<i64> to Option<u32> for width/height/duration values
/// 
/// Returns None if the input is None, or if the value is negative or exceeds u32::MAX.
/// 
/// # Examples
/// ```
/// use soshbot::utils::conversions::option_i64_to_u32;
/// 
/// let some: Option<i64> = Some(1920);
/// assert_eq!(option_i64_to_u32(some), Some(1920u32));
/// 
/// let none: Option<i64> = None;
/// assert_eq!(option_i64_to_u32(none), None);
/// 
/// let negative: Option<i64> = Some(-1);
/// assert_eq!(option_i64_to_u32(negative), None);
/// ```
pub fn option_i64_to_u32(val: Option<i64>) -> Option<u32> {
    val.and_then(|v| {
        if v >= 0 && v <= u32::MAX as i64 {
            Some(v as u32)
        } else {
            None
        }
    })
}

/// Convert Option<u32> to Option<i64> for database storage
/// 
/// # Examples
/// ```
/// use soshbot::utils::conversions::option_u32_to_i64;
/// 
/// let some: Option<u32> = Some(1920);
/// assert_eq!(option_u32_to_i64(some), Some(1920i64));
/// 
/// let none: Option<u32> = None;
/// assert_eq!(option_u32_to_i64(none), None);
/// ```
pub fn option_u32_to_i64(val: Option<u32>) -> Option<i64> {
    val.map(|v| v as i64)
}

// ============================================================================
// Store Layer Conversions (using anyhow::Error)
// ============================================================================

/// Convert i64 to u64 for store layer (returns anyhow::Error)
/// 
/// This is a convenience wrapper for the store layer that uses anyhow::Error
/// instead of AppError.
pub fn i64_to_u64_store(val: i64) -> Result<u64> {
    i64_to_u64(val).map_err(|e| anyhow::anyhow!("{}", e))
}

/// Convert i64 to u64, using 0 as fallback for invalid values
/// 
/// This is useful in store layer where we want to handle invalid data gracefully
/// rather than failing. Use with caution - only when you're certain invalid values
/// should be treated as 0.
pub fn i64_to_u64_or_zero(val: i64) -> u64 {
    if val < 0 {
        0
    } else {
        val as u64
    }
}

/// Parse a timestamp string to u64
/// 
/// Accepts various timestamp formats:
/// - Unix timestamp (seconds since epoch): "1699123456"
/// - ISO 8601 datetime: "2023-11-04T12:34:56Z"
/// 
/// # Errors
/// Returns `AppError::Validation` if the string cannot be parsed
/// 
/// # Examples
/// ```
/// use soshbot::utils::conversions::parse_timestamp;
/// 
/// let unix_ts = parse_timestamp("1699123456").unwrap();
/// assert_eq!(unix_ts, 1699123456u64);
/// ```
pub fn parse_timestamp(s: &str) -> Result<u64, AppError> {
    // Try parsing as Unix timestamp first
    if let Ok(ts) = s.parse::<u64>() {
        return Ok(ts);
    }
    
    // Try parsing as ISO 8601 datetime
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(s) {
        return Ok(dt.timestamp() as u64);
    }
    
    // Try parsing with common formats
    let formats = [
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%dT%H:%M:%SZ",
    ];
    
    for format in &formats {
        if let Ok(dt) = chrono::NaiveDateTime::parse_from_str(s, format) {
            return Ok(dt.and_utc().timestamp() as u64);
        }
    }
    
    Err(AppError::validation(&format!(
        "Invalid timestamp format: '{}'",
        s
    )))
}

/// Convert a timestamp to a formatted string
/// 
/// # Examples
/// ```
/// use soshbot::utils::conversions::format_timestamp;
/// 
/// let timestamp = 1699123456u64;
/// let formatted = format_timestamp(timestamp);
/// // Returns: "2023-11-04 12:34:16"
/// ```
pub fn format_timestamp(ts: u64) -> String {
    chrono::DateTime::<chrono::Utc>::from_timestamp(ts as i64, 0)
        .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
        .unwrap_or_else(|| ts.to_string())
}

/// Convert a timestamp to ISO 8601 format
/// 
/// # Examples
/// ```
/// use soshbot::utils::conversions::format_timestamp_iso;
/// 
/// let timestamp = 1699123456u64;
/// let formatted = format_timestamp_iso(timestamp);
/// // Returns: "2023-11-04T12:34:16Z"
/// ```
pub fn format_timestamp_iso(ts: u64) -> String {
    chrono::DateTime::<chrono::Utc>::from_timestamp(ts as i64, 0)
        .map(|dt| dt.to_rfc3339())
        .unwrap_or_else(|| ts.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_i64_to_u64_valid() {
        assert_eq!(i64_to_u64(1699123456).unwrap(), 1699123456u64);
        assert_eq!(i64_to_u64(0).unwrap(), 0u64);
    }

    #[test]
    fn test_i64_to_u64_invalid() {
        assert!(i64_to_u64(-1).is_err());
        assert!(i64_to_u64(-100).is_err());
    }

    #[test]
    fn test_u64_to_i64_valid() {
        assert_eq!(u64_to_i64(1699123456u64), 1699123456i64);
        assert_eq!(u64_to_i64(0u64), 0i64);
    }

    #[test]
    fn test_parse_timestamp_unix() {
        assert_eq!(parse_timestamp("1699123456").unwrap(), 1699123456u64);
    }

    #[test]
    fn test_parse_timestamp_iso() {
        let result = parse_timestamp("2023-11-04T12:34:56Z");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_timestamp_invalid() {
        assert!(parse_timestamp("invalid").is_err());
        assert!(parse_timestamp("").is_err());
    }

    #[test]
    fn test_format_timestamp() {
        let ts = 1699123456u64;
        let formatted = format_timestamp(ts);
        assert!(!formatted.is_empty());
        assert!(formatted.contains("2023"));
    }

    #[test]
    fn test_format_timestamp_iso() {
        let ts = 1699123456u64;
        let formatted = format_timestamp_iso(ts);
        assert!(formatted.contains("T"));
        assert!(formatted.contains("Z") || formatted.contains("+"));
    }

    #[test]
    fn test_option_i64_to_u64() {
        assert_eq!(option_i64_to_u64(Some(1699123456)), Some(1699123456u64));
        assert_eq!(option_i64_to_u64(None), None);
        assert_eq!(option_i64_to_u64(Some(-1)), None);
        assert_eq!(option_i64_to_u64(Some(0)), Some(0u64));
    }

    #[test]
    fn test_option_u64_to_i64() {
        assert_eq!(option_u64_to_i64(Some(1699123456u64)), Some(1699123456i64));
        assert_eq!(option_u64_to_i64(None), None);
        assert_eq!(option_u64_to_i64(Some(0u64)), Some(0i64));
    }

    #[test]
    fn test_option_i64_to_u32() {
        assert_eq!(option_i64_to_u32(Some(1920)), Some(1920u32));
        assert_eq!(option_i64_to_u32(None), None);
        assert_eq!(option_i64_to_u32(Some(-1)), None);
        assert_eq!(option_i64_to_u32(Some(u32::MAX as i64)), Some(u32::MAX));
        assert_eq!(option_i64_to_u32(Some(u32::MAX as i64 + 1)), None);
    }

    #[test]
    fn test_option_u32_to_i64() {
        assert_eq!(option_u32_to_i64(Some(1920u32)), Some(1920i64));
        assert_eq!(option_u32_to_i64(None), None);
        assert_eq!(option_u32_to_i64(Some(0u32)), Some(0i64));
    }
}

