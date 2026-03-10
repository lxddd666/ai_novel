use bcrypt::{hash, verify};

pub fn encrypt_password(password: &str) -> Result<String, bcrypt::BcryptError> {
    hash(password, 10)
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool, bcrypt::BcryptError> {
    verify(password, hash)
}
