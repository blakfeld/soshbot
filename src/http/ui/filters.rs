//! Askama template filters used by the server-rendered UI.
//!
//! Askama resolves custom filters via a `filters::...` module path. Modules that
//! derive `askama::Template` can `use crate::http::ui::filters as filters;` to
//! make these available to templates.

use askama::{Error as AskamaError, Result as AskamaResult};

/// Format a UNIX timestamp (seconds) as a human-readable date.
pub fn timestamp_to_date(ts: &u64, _values: &dyn askama::Values) -> AskamaResult<String> {
    use chrono::{DateTime, Utc};

    let secs = i64::try_from(*ts).map_err(|_| AskamaError::Custom("timestamp out of range".into()))?;
    let dt: DateTime<Utc> =
        DateTime::from_timestamp(secs, 0).ok_or_else(|| AskamaError::Custom("invalid timestamp".into()))?;

    Ok(dt.format("%Y-%m-%d").to_string())
}


