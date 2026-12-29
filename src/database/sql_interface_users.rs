/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Uwe Martin
 *
 * Permission is hereby granted, free of charge, to any person obtaining a copy
 * of this software and associated documentation files (the "Software"), to deal
 * in the Software without restriction, including without limitation the rights
 * to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
 * copies of the Software, and to permit persons to whom the Software is
 * furnished to do so, subject to the following conditions:
 *
 * The above copyright notice and this permission notice shall be included in all
 * copies or substantial portions of the Software.
 *
 * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
 * AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
 * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
 * OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
 * SOFTWARE.
 */

//! MariaDB user account management and bcrypt credential helpers.
//!
//! Provides the [`UserStore`] trait and its MariaDB implementation [`SqlInterfaceUsers`]
//! for managing REST API user accounts stored in the ``users (name, password)`` table.
//! Passwords are hashed using salted bcrypt (``$2b$`` format, default cost 12) which is
//! directly compatible with PHP ``password_verify()`` in ``aquariumcontrol-api`` and
//! Python ``bcrypt`` in ``aquariumcontrol-database``.

use crate::database::sql_interface_config::SqlInterfaceConfig;
use bcrypt::{hash_with_result, verify, Version, DEFAULT_COST};
use mysql::prelude::Queryable;
use mysql::{params, OptsBuilder, Pool, PooledConn};
use thiserror::Error;

/// Maximum username length matching ``VARCHAR(255)`` in MariaDB ``users.name``.
pub const MAX_USERNAME_LEN: usize = 255;

/// Maximum password length supported by bcrypt without silent truncation.
pub const MAX_PASSWORD_BYTES: usize = 72;

/// Errors returned by user validation, bcrypt hashing, and MariaDB user operations.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum UserManagementError {
    /// Username is empty.
    #[error("Username must not be empty.")]
    EmptyUsername,

    /// Username contains whitespace/control characters or exceeds [`MAX_USERNAME_LEN`].
    #[error("Invalid username: {0}")]
    InvalidUsername(String),

    /// Password is empty.
    #[error("Password must not be empty.")]
    EmptyPassword,

    /// Password exceeds bcrypt's 72-byte input limit.
    #[error("Password must not exceed {MAX_PASSWORD_BYTES} bytes (bcrypt limit).")]
    PasswordTooLong,

    /// Attempted to create a user whose username already exists in the ``users`` table.
    #[error("User '{0}' already exists.")]
    UserAlreadyExists(String),

    /// Attempted to update, verify, or delete a user that does not exist.
    #[error("User '{0}' does not exist.")]
    UserNotFound(String),

    /// Password hashing or verification failed.
    #[error("Password hashing error: {0}")]
    HashError(String),

    /// MariaDB connection or SQL execution failed.
    #[error("Database error: {0}")]
    DatabaseError(String),
}

/// Validates that a username is non-empty, contains no whitespace or control characters,
/// and fits within MariaDB's ``VARCHAR(255)`` column.
// [impl->SW_REQ__tools__user_management_db]
pub fn validate_username(username: &str) -> Result<String, UserManagementError> {
    if username.is_empty() {
        return Err(UserManagementError::EmptyUsername);
    }
    if username.len() > MAX_USERNAME_LEN {
        return Err(UserManagementError::InvalidUsername(format!(
            "exceeds maximum length of {MAX_USERNAME_LEN} bytes"
        )));
    }
    if username
        .chars()
        .any(|c| c.is_whitespace() || c.is_control())
    {
        return Err(UserManagementError::InvalidUsername(
            "must not contain whitespace or control characters".to_string(),
        ));
    }
    Ok(username.to_string())
}

/// Validates that a plaintext password is non-empty and within bcrypt's 72-byte limit.
// [impl->SW_REQ__tools__user_management_db]
pub fn validate_password(password: &str) -> Result<(), UserManagementError> {
    if password.is_empty() {
        return Err(UserManagementError::EmptyPassword);
    }
    if password.len() > MAX_PASSWORD_BYTES {
        return Err(UserManagementError::PasswordTooLong);
    }
    Ok(())
}

/// Hashes a plaintext password using salted bcrypt in ``$2b$`` format (cost 12),
/// compatible with PHP ``password_verify()`` and Python ``bcrypt``.
// [impl->SW_REQ__tools__user_management_db]
pub fn hash_password(password: &str) -> Result<String, UserManagementError> {
    validate_password(password)?;
    let parts = hash_with_result(password, DEFAULT_COST)
        .map_err(|e| UserManagementError::HashError(e.to_string()))?;
    Ok(parts.format_for_version(Version::TwoB))
}

/// Verifies a plaintext password against a stored bcrypt hash (``$2b$`` / ``$2y$`` / ``$2a$``).
// [impl->SW_REQ__tools__user_management_db]
pub fn verify_password_hash(
    password: &str,
    stored_hash: &str,
) -> Result<bool, UserManagementError> {
    verify(password, stored_hash).map_err(|e| UserManagementError::HashError(e.to_string()))
}

/// Abstract user account store implemented by [`SqlInterfaceUsers`] and unit-test mocks.
pub trait UserStore {
    /// Returns all usernames sorted alphabetically.
    fn list_users(&mut self) -> Result<Vec<String>, UserManagementError>;

    /// Returns `true` if a user with the given exact username exists.
    fn user_exists(&mut self, username: &str) -> Result<bool, UserManagementError>;

    /// Creates a new user with a salted bcrypt password hash.
    fn create_user(&mut self, username: &str, password: &str) -> Result<(), UserManagementError>;

    /// Replaces the stored bcrypt password hash of an existing user.
    fn update_password(
        &mut self,
        username: &str,
        new_password: &str,
    ) -> Result<(), UserManagementError>;

    /// Deletes an existing user from the store.
    fn delete_user(&mut self, username: &str) -> Result<(), UserManagementError>;

    /// Verifies a plaintext password against an existing user's stored bcrypt hash.
    fn verify_user(&mut self, username: &str, password: &str) -> Result<bool, UserManagementError>;
}

/// MariaDB backend for managing REST API credentials in the ``users`` table.
pub struct SqlInterfaceUsers {
    conn: PooledConn,
}

impl SqlInterfaceUsers {
    /// Wraps an existing pooled MariaDB connection.
    pub fn new(conn: PooledConn) -> Self {
        Self { conn }
    }

    /// Connects directly to MariaDB using the `[sql_interface]` settings from
    /// ``aquarium_control.toml`` without running daemon startup table/row checks.
    // [impl->SW_REQ__tools__user_management_db]
    pub fn connect(config: &SqlInterfaceConfig) -> Result<Self, UserManagementError> {
        let opts = OptsBuilder::new()
            .ip_or_hostname(Some(config.db_host.as_str()))
            .tcp_port(config.db_port)
            .user(Some(config.db_user.as_str()))
            .pass(Some(config.db_password.as_str()))
            .db_name(Some(config.db_name.as_str()));

        let pool =
            Pool::new(opts).map_err(|e| UserManagementError::DatabaseError(e.to_string()))?;
        let conn = pool
            .get_conn()
            .map_err(|e| UserManagementError::DatabaseError(e.to_string()))?;
        Ok(Self { conn })
    }
}

impl UserStore for SqlInterfaceUsers {
    // [impl->SW_REQ__tools__user_management_db]
    fn list_users(&mut self) -> Result<Vec<String>, UserManagementError> {
        self.conn
            .query("SELECT name FROM users ORDER BY name ASC")
            .map_err(|e| UserManagementError::DatabaseError(e.to_string()))
    }

    // [impl->SW_REQ__tools__user_management_db]
    fn user_exists(&mut self, username: &str) -> Result<bool, UserManagementError> {
        let count: Option<u64> = self
            .conn
            .exec_first(
                "SELECT COUNT(*) FROM users WHERE name = :name",
                params! { "name" => username },
            )
            .map_err(|e| UserManagementError::DatabaseError(e.to_string()))?;
        Ok(count.unwrap_or(0) > 0)
    }

    // [impl->SW_REQ__tools__user_management_db]
    fn create_user(&mut self, username: &str, password: &str) -> Result<(), UserManagementError> {
        let valid_name = validate_username(username)?;
        if self.user_exists(&valid_name)? {
            return Err(UserManagementError::UserAlreadyExists(valid_name));
        }
        let hashed = hash_password(password)?;
        self.conn
            .exec_drop(
                "INSERT INTO users (name, password) VALUES (:name, :password)",
                params! { "name" => &valid_name, "password" => &hashed },
            )
            .map_err(|e| UserManagementError::DatabaseError(e.to_string()))
    }

    // [impl->SW_REQ__tools__user_management_db]
    fn update_password(
        &mut self,
        username: &str,
        new_password: &str,
    ) -> Result<(), UserManagementError> {
        let valid_name = validate_username(username)?;
        if !self.user_exists(&valid_name)? {
            return Err(UserManagementError::UserNotFound(valid_name));
        }
        let hashed = hash_password(new_password)?;
        self.conn
            .exec_drop(
                "UPDATE users SET password = :password WHERE name = :name",
                params! { "name" => &valid_name, "password" => &hashed },
            )
            .map_err(|e| UserManagementError::DatabaseError(e.to_string()))
    }

    // [impl->SW_REQ__tools__user_management_db]
    fn delete_user(&mut self, username: &str) -> Result<(), UserManagementError> {
        let valid_name = validate_username(username)?;
        if !self.user_exists(&valid_name)? {
            return Err(UserManagementError::UserNotFound(valid_name));
        }
        self.conn
            .exec_drop(
                "DELETE FROM users WHERE name = :name",
                params! { "name" => &valid_name },
            )
            .map_err(|e| UserManagementError::DatabaseError(e.to_string()))
    }

    // [impl->SW_REQ__tools__user_management_db]
    fn verify_user(&mut self, username: &str, password: &str) -> Result<bool, UserManagementError> {
        let valid_name = validate_username(username)?;
        let stored_hash: Option<String> = self
            .conn
            .exec_first(
                "SELECT password FROM users WHERE name = :name LIMIT 1",
                params! { "name" => &valid_name },
            )
            .map_err(|e| UserManagementError::DatabaseError(e.to_string()))?;

        match stored_hash {
            Some(hash) => verify_password_hash(password, &hash),
            None => Err(UserManagementError::UserNotFound(valid_name)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    // Verifies validate_username accepts valid identifiers and rejects empty, whitespace, control, and overlong usernames.
    // [utest->SW_REQ__tools__user_management_db]
    fn test_validate_username_rules() {
        assert_eq!(validate_username("admin"), Ok("admin".to_string()));
        assert_eq!(
            validate_username("reef_user-01.app"),
            Ok("reef_user-01.app".to_string())
        );

        assert_eq!(
            validate_username(""),
            Err(UserManagementError::EmptyUsername)
        );
        assert!(matches!(
            validate_username("bad user"),
            Err(UserManagementError::InvalidUsername(_))
        ));
        assert!(matches!(
            validate_username("bad\nuser"),
            Err(UserManagementError::InvalidUsername(_))
        ));
        assert!(matches!(
            validate_username(&"a".repeat(MAX_USERNAME_LEN + 1)),
            Err(UserManagementError::InvalidUsername(_))
        ));
    }

    #[test]
    // Verifies validate_password rejects empty passwords and passwords exceeding bcrypt's 72-byte limit.
    // [utest->SW_REQ__tools__user_management_db]
    fn test_validate_password_rules() {
        assert_eq!(validate_password("s3cr3t!"), Ok(()));
        assert_eq!(validate_password(&"x".repeat(MAX_PASSWORD_BYTES)), Ok(()));
        assert_eq!(
            validate_password(""),
            Err(UserManagementError::EmptyPassword)
        );
        assert_eq!(
            validate_password(&"x".repeat(MAX_PASSWORD_BYTES + 1)),
            Err(UserManagementError::PasswordTooLong)
        );
    }

    #[test]
    // Verifies hash_password generates unique salted $2b$ bcrypt hashes and verify_password_hash validates matching and non-matching credentials.
    // [utest->SW_REQ__tools__user_management_db]
    fn test_hash_and_verify_password() {
        let hash1 = hash_password("ReefControl#2026").expect("first hash should succeed");
        let hash2 = hash_password("ReefControl#2026").expect("second hash should succeed");

        assert!(
            hash1.starts_with("$2b$"),
            "Expected $2b$ bcrypt hash prefix, got: {hash1}"
        );
        assert_ne!(hash1, hash2, "Salted bcrypt hashes must be unique");
        assert!(verify_password_hash("ReefControl#2026", &hash1).unwrap());
        assert!(!verify_password_hash("wrong-password", &hash1).unwrap());

        // PHP password_hash() produces $2y$ hashes; ensure verify accepts those as well.
        let php_style_hash = hash1.replacen("$2b$", "$2y$", 1);
        assert!(verify_password_hash("ReefControl#2026", &php_style_hash).unwrap());
    }
}
