use argon2::{ThreadMode, Variant, Version};

const PW_VARIANT: &str = "PW_VARIANT";
const PW_VERSION: &str = "PW_VERSION";
const PW_MEM_COST: &str = "PW_MEM_COST";
const PW_TIME_COST: &str = "PW_TIME_COST";
const PW_LANES: &str = "PW_LANES";
const PW_THREAD_MODE: &str = "PW_THREAD_MODE";
const PW_SECRET_FILE: &str = "PW_SECRET_FILE";
const PW_AD_FILE: &str = "PW_AD_FILE";
const PW_HASH_LEN: &str = "PW_HASH_LEN";

/// Extracts the password hashing algorithm from the environment.
pub fn get_variant() -> argon2::Variant {
    std::env::var(PW_VARIANT)
        .map(|x| match x.as_str() {
            "argon2id" => Variant::Argon2id,
            "argon2i" => Variant::Argon2i,
            "argon2d" => Variant::Argon2d,
            _ => Variant::Argon2id,
        })
        .unwrap_or(Variant::Argon2id)
}

/// Extracts the password hashing version from the environment.
pub fn get_version() -> argon2::Version {
    std::env::var(PW_VERSION)
        .map(|x| match x.as_str() {
            "10" => Version::Version10,
            "13" => Version::Version13,
            _ => Version::Version13,
        })
        .unwrap_or(Version::Version13)
}

/// Extracts the password memory cost (in kilobytes) from the environment.
pub fn get_mem_cost() -> u32 {
    std::env::var(PW_MEM_COST)
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(1024)
}

pub fn get_time_cost() -> u32 {
    std::env::var(PW_TIME_COST)
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(2)
}

pub fn get_lanes() -> u32 {
    std::env::var(PW_LANES)
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(2)
}

pub fn get_thread_mode() -> ThreadMode {
    std::env::var(PW_THREAD_MODE)
        .ok()
        .map(|x| match x.as_str() {
            "parallel" => ThreadMode::Parallel,
            "sequential" => ThreadMode::Sequential,
            _ => ThreadMode::Parallel,
        })
        .unwrap_or(ThreadMode::Parallel)
}

pub fn get_secret() -> Vec<u8> {
    std::env::var(PW_SECRET_FILE)
        .ok()
        .and_then(|file_name| std::fs::read(file_name).ok())
        .unwrap_or_default()
}

pub fn get_associated_data() -> Vec<u8> {
    std::env::var(PW_AD_FILE)
        .ok()
        .and_then(|file_name| std::fs::read(file_name).ok())
        .unwrap_or_default()
}

pub fn get_hash_len() -> u32 {
    std::env::var(PW_HASH_LEN)
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(128)
}
