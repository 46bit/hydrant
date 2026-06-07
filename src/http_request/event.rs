use chrono::{serde::ts_nanoseconds, DateTime, Utc};
use serde::{Deserialize, Serialize};

/// A single synthetic HTTP request, as emitted by the firehose.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HttpRequestEvent {
    #[serde(with = "ts_nanoseconds")]
    pub timestamp: DateTime<Utc>,
    pub hostname: String,
    pub country: String,
    pub status_code: u16,
    pub request_bytes: u64,
    pub response_bytes: u64,
    pub method: String,
}
