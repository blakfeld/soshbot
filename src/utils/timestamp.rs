use std::time::{SystemTime, UNIX_EPOCH};

/// Get the current Unix timestamp as u64 (seconds since epoch)
/// 
/// This is the standard way to get timestamps throughout the application.
/// Use this instead of manually calling `SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()`
/// 
/// # Examples
/// ```
/// use soshbot::utils::timestamp::now;
/// 
/// let timestamp = now();
/// ```
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("System time is before Unix epoch")
        .as_secs()
}

/// Get the current Unix timestamp as i64 (seconds since epoch)
/// 
/// This is useful for database storage where timestamps are stored as INTEGER (i64).
/// 
/// # Examples
/// ```
/// use soshbot::utils::timestamp::now_i64;
/// 
/// let timestamp = now_i64();
/// ```
pub fn now_i64() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("System time is before Unix epoch")
        .as_secs() as i64
}

/// Get the current Unix timestamp in nanoseconds as u64
/// 
/// Useful for generating unique IDs based on timestamps.
/// 
/// # Examples
/// ```
/// use soshbot::utils::timestamp::now_nanos;
/// 
/// let timestamp = now_nanos();
/// ```
pub fn now_nanos() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("System time is before Unix epoch")
        .as_nanos() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_now_returns_positive_timestamp() {
        let ts = now();
        assert!(ts > 0);
        // Should be roughly current time (within last 10 years)
        let ten_years_ago = 1_000_000_000; // ~31 years ago
        assert!(ts > ten_years_ago);
    }

    #[test]
    fn test_now_i64_returns_positive_timestamp() {
        let ts = now_i64();
        assert!(ts > 0);
    }

    #[test]
    fn test_now_nanos_returns_positive_timestamp() {
        let ts = now_nanos();
        assert!(ts > 0);
        // Nanos should be much larger than seconds
        assert!(ts > 1_000_000_000_000_000_000); // > 1e18
    }

    #[test]
    fn test_now_and_now_i64_are_consistent() {
        let ts_u64 = now();
        let ts_i64 = now_i64();
        // They should be very close (within 1 second)
        assert!((ts_u64 as i64 - ts_i64).abs() <= 1);
    }
}

