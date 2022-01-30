use crate::serdes::Serializable;

// TODO: This is terrible. Definitely need to fix it.
pub fn password_hash(password: &str) -> Vec<u8> {
    password.serialize()
}

// TODO: Also terrible. Definitely need to fix it.
pub fn check_password(password: &str, hash: &[u8]) -> bool {
    &password_hash(password) == hash
}
