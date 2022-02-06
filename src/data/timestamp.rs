use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub fn create() -> u64 {
    serialize(SystemTime::now())
}

pub fn parse(secs: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(secs)
}

pub fn serialize(system_time: SystemTime) -> u64 {
    system_time
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
