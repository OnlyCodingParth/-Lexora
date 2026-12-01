use crate::error::AppError;
use aes_gcm::{
    aead::{Aead, AeadCore, KeyInit, OsRng},
    Aes256Gcm, Nonce,
};
use argon2::{Algorithm, Argon2, Params, Version};
use base64::{engine::general_purpose::STANDARD, Engine};
use rand_core::RngCore;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

pub const KEY_LENGTH: usize = 32;
pub const SALT_LENGTH: usize = 16;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CipherEnvelope {
    pub nonce: String,
    pub ciphertext: String,
}

pub fn random_salt() -> [u8; SALT_LENGTH] {
    let mut salt = [0u8; SALT_LENGTH];
    OsRng.fill_bytes(&mut salt);
    salt
}

pub fn random_key() -> Zeroizing<[u8; KEY_LENGTH]> {
    let mut key = Zeroizing::new([0u8; KEY_LENGTH]);
    OsRng.fill_bytes(key.as_mut());
    key
}

pub fn derive_master_key(password: &str, salt: &[u8]) -> Result<Zeroizing<[u8; KEY_LENGTH]>, AppError> {
    let params = Params::new(64 * 1024, 3, 1, Some(KEY_LENGTH))
        .map_err(|err| AppError::Crypto(format!("Invalid Argon2id parameters: {err}")))?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut output = Zeroizing::new([0u8; KEY_LENGTH]);
    argon
        .hash_password_into(password.as_bytes(), salt, output.as_mut())
        .map_err(|err| AppError::Crypto(format!("Master password derivation failed: {err}")))?;
    Ok(output)
}

pub fn encrypt(key: &[u8; KEY_LENGTH], plaintext: &[u8]) -> Result<CipherEnvelope, AppError> {
    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|_| AppError::Crypto("Unable to initialize AES-256-GCM.".to_string()))?;
    let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
    let ciphertext = cipher
        .encrypt(&nonce, plaintext)
        .map_err(|_| AppError::Crypto("Authenticated encryption failed.".to_string()))?;
    Ok(CipherEnvelope {
        nonce: STANDARD.encode(nonce),
        ciphertext: STANDARD.encode(ciphertext),
    })
}

pub fn decrypt(key: &[u8; KEY_LENGTH], envelope: &CipherEnvelope) -> Result<Vec<u8>, AppError> {
    let nonce_bytes = STANDARD
        .decode(&envelope.nonce)
        .map_err(|_| AppError::Crypto("Encrypted data contains an invalid nonce.".to_string()))?;
    let ciphertext = STANDARD.decode(&envelope.ciphertext).map_err(|_| {
        AppError::Crypto("Encrypted data contains an invalid ciphertext.".to_string())
    })?;
    let nonce = Nonce::from_slice(&nonce_bytes);
    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|_| AppError::Crypto("Unable to initialize AES-256-GCM.".to_string()))?;
    cipher
        .decrypt(nonce, ciphertext.as_ref())
        .map_err(|_| AppError::AuthenticationFailed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derives_and_round_trips_authenticated_ciphertext() {
        let salt = random_salt();
        let key = derive_master_key("a sufficiently long test password", &salt).unwrap();
        let envelope = encrypt(&key, b"Lexora foundation").unwrap();
        assert_eq!(decrypt(&key, &envelope).unwrap(), b"Lexora foundation");
    }

    #[test]
    fn rejects_tampered_ciphertext() {
        let key = random_key();
        let mut envelope = encrypt(&key, b"protected").unwrap();
        envelope.ciphertext.push('a');
        assert!(matches!(
            decrypt(&key, &envelope),
            Err(AppError::AuthenticationFailed)
        ));
    }
}
