use chrono::{DateTime, Utc};

/// The current time, as a port, so use cases that depend on it can be tested.
pub trait Clock: Send + Sync {
    fn now(&self) -> DateTime<Utc>;
}
