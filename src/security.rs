//! 密码学与凭证生成工具。
//!
//! - 用户口令使用 Argon2id 哈希后存储；
//! - 个人访问 Token 只存储 SHA-256 摘要，明文仅在创建时返回一次；
//! - 会话 ID 使用密码学安全随机数生成。

use argon2::{
    Argon2, PasswordHash, PasswordHasher as _, PasswordVerifier, password_hash::SaltString,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Digest, Sha256};

use crate::error::AppError;

/// 个人访问 Token 的明文前缀，用于识别用户输入的是 Token 而非口令。
pub const TOKEN_PREFIX: &str = "forge_";

/// Argon2 口令哈希与校验。
pub struct PasswordCrypto;

impl PasswordCrypto {
    /// 使用 Argon2id 生成口令哈希。
    pub fn hash(password: &str) -> Result<String, AppError> {
        let mut salt_bytes = [0u8; 16];
        getrandom::fill(&mut salt_bytes)
            .map_err(|error| AppError::Internal(format!("盐值生成失败: {error}")))?;
        let salt = SaltString::encode_b64(&salt_bytes)
            .map_err(|error| AppError::Internal(format!("盐值编码失败: {error}")))?;

        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|hash| hash.to_string())
            .map_err(|error| AppError::Internal(format!("口令哈希失败: {error}")))
    }

    /// 校验明文口令与已存储的哈希是否匹配。
    pub fn verify(password: &str, stored_hash: &str) -> bool {
        let parsed = match PasswordHash::new(stored_hash) {
            Ok(parsed) => parsed,
            Err(_) => return false,
        };
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
    }
}

/// Token 与随机 ID 生成器。
pub struct TokenCrypto;

impl TokenCrypto {
    /// 生成一个个人访问 Token。
    ///
    /// 返回 `(明文, 摘要, 展示前缀)`。明文只在此刻可见，数据库仅保存摘要。
    pub fn generate_token() -> Result<(String, String, String), AppError> {
        let random = Self::random_bytes(32)?;
        let plain = format!("{TOKEN_PREFIX}{}", URL_SAFE_NO_PAD.encode(random));
        let digest = Self::sha256_hex(plain.as_bytes());
        let prefix = plain.chars().take(12).collect();
        Ok((plain, digest, prefix))
    }

    /// 生成指定字节长度的 URL 安全随机字符串，用作会话 ID。
    pub fn random_id(byte_len: usize) -> Result<String, AppError> {
        Ok(URL_SAFE_NO_PAD.encode(Self::random_bytes(byte_len)?))
    }

    /// 计算输入内容的 SHA-256 十六进制摘要。
    pub fn sha256_hex(input: &[u8]) -> String {
        let digest = Sha256::digest(input);
        digest.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    /// 生成密码学安全随机字节。
    fn random_bytes(len: usize) -> Result<Vec<u8>, AppError> {
        let mut buffer = vec![0u8; len];
        getrandom::fill(&mut buffer)
            .map_err(|error| AppError::Internal(format!("随机数生成失败: {error}")))?;
        Ok(buffer)
    }
}
