mod env_variables;

use crate::crypto::env_variables::{
    get_associated_data, get_hash_len, get_lanes, get_mem_cost, get_secret, get_thread_mode,
    get_time_cost, get_variant, get_version,
};
use crate::data::get_timestamp;
use argon2::{self, Config, ThreadMode, Variant, Version};
use rand_chacha::rand_core::{RngCore, SeedableRng};

pub fn password_hash(password: &str) -> Result<String, String> {
    let config = Config {
        variant: get_variant(),
        version: get_version(),
        mem_cost: get_mem_cost(),
        time_cost: get_time_cost(),
        lanes: get_lanes(),
        thread_mode: get_thread_mode(),
        secret: &get_secret(),
        ad: &get_associated_data(),
        hash_length: get_hash_len(),
    };

    argon2::hash_encoded(password.as_bytes(), &get_salt(), &config)
        .map_err(|err| format!("{}", err))
}

fn get_salt() -> [u8; std::mem::size_of::<u128>()] {
    let mut salt = [0u8; std::mem::size_of::<u128>()];
    rand_chacha::ChaCha20Rng::seed_from_u64(get_timestamp()).fill_bytes(&mut salt);
    salt
}

pub fn check_password(password: &str, hash: &str) -> bool {
    matches!(argon2::verify_encoded(hash, password.as_bytes()), Ok(true))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_check() {
        let hash = password_hash("password").expect("Should hash password");
        assert_eq!(check_password("password", &hash), true);
    }
}
