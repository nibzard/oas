// Copyright 2025 The OAS Authors
// SPDX-License-Identifier: Apache-2.0

//! Role-Based Access Control (RBAC) module.
//!
//! Defines roles, permissions, and enforcement logic for enterprise features.

mod config;
mod error;
mod roles;

pub use config::{RoleConfig, UserEntry};
pub use error::{RbacError, RbacResult};
pub use roles::{Permission, Role};

use std::fs;
use std::path::Path;

/// RBAC engine for checking permissions.
#[derive(Debug, Clone)]
pub struct RbacEngine {
    /// RBAC configuration
    pub config: RoleConfig,
}

impl RbacEngine {
    /// Create a new RBAC engine from a config file.
    pub fn from_file<P: AsRef<Path>>(path: P) -> RbacResult<Self> {
        let content = fs::read_to_string(path.as_ref())
            .map_err(|e| RbacError::ConfigLoadFailed {
                path: path.as_ref().to_path_buf(),
                source: e,
            })?;

        let config: RoleConfig = serde_json::from_str(&content)
            .map_err(|e| RbacError::ConfigParseFailed {
                path: path.as_ref().to_path_buf(),
                message: e.to_string(),
            })?;

        Ok(Self { config })
    }

    /// Create a new RBAC engine with default (empty) config.
    pub fn with_default_config() -> Self {
        Self {
            config: RoleConfig::default(),
        }
    }

    /// Check if a user has a specific permission.
    ///
    /// Returns `Ok(true)` if the user has the permission, `Ok(false)` if not.
    pub fn has_permission(&self, user_id: &str, permission: Permission) -> RbacResult<bool> {
        let user = self
            .config
            .users
            .iter()
            .find(|u| u.id == user_id || u.email.as_ref().is_some_and(|e| e == user_id))
            .ok_or(RbacError::UserNotFound(user_id.to_string()))?;

        Ok(user.role.has_permission(permission))
    }

    /// Check if a user has a specific permission, returning an error if not.
    ///
    /// This is a convenience wrapper around `has_permission` that returns
    /// an error when the permission is denied.
    pub fn require_permission(
        &self,
        user_id: &str,
        permission: Permission,
    ) -> RbacResult<()> {
        if !self.has_permission(user_id, permission)? {
            return Err(RbacError::AccessDenied {
                user: user_id.to_string(),
                permission: permission.to_string(),
            });
        }
        Ok(())
    }

    /// Get the role for a user.
    pub fn get_role(&self, user_id: &str) -> RbacResult<Role> {
        self.config
            .users
            .iter()
            .find(|u| u.id == user_id || u.email.as_ref().is_some_and(|e| e == user_id))
            .ok_or(RbacError::UserNotFound(user_id.to_string()))
            .map(|u| u.role)
    }

    /// Add a user to the RBAC config (in memory only).
    pub fn add_user(&mut self, user: UserEntry) {
        self.config.users.push(user);
    }

    /// Get the default config path.
    ///
    /// Looks for `~/.config/oas-verify/rbac.json` or uses the provided path.
    pub fn default_config_path() -> Option<std::path::PathBuf> {
        let home = dirs::home_dir()?;
        Some(home.join(".config/oas-verify/rbac.json"))
    }

    /// Auto-load RBAC engine from default path if it exists.
    pub fn auto_load() -> RbacResult<Self> {
        if let Some(path) = Self::default_config_path() {
            if path.exists() {
                return Self::from_file(path);
            }
        }
        Ok(Self::with_default_config())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_role_permissions() {
        assert!(Role::Admin.has_permission(Permission::Sign));
        assert!(Role::Admin.has_permission(Permission::Validate));
        assert!(Role::Admin.has_permission(Permission::Verify));
        assert!(Role::Admin.has_permission(Permission::ConfigurePolicy));

        assert!(Role::Contributor.has_permission(Permission::Sign));
        assert!(Role::Contributor.has_permission(Permission::Validate));
        assert!(!Role::Contributor.has_permission(Permission::Verify));
        assert!(!Role::Contributor.has_permission(Permission::ConfigurePolicy));

        assert!(!Role::Auditor.has_permission(Permission::Sign));
        assert!(!Role::Auditor.has_permission(Permission::Validate));
        assert!(Role::Auditor.has_permission(Permission::Verify));
        assert!(!Role::Auditor.has_permission(Permission::ConfigurePolicy));
    }

    #[test]
    fn test_rbac_engine() {
        let mut engine = RbacEngine::with_default_config();

        // Add test users
        engine.add_user(UserEntry {
            id: "user1".to_string(),
            email: Some("user1@example.com".to_string()),
            role: Role::Admin,
        });

        engine.add_user(UserEntry {
            id: "user2".to_string(),
            email: Some("user2@example.com".to_string()),
            role: Role::Contributor,
        });

        engine.add_user(UserEntry {
            id: "user3".to_string(),
            email: Some("user3@example.com".to_string()),
            role: Role::Auditor,
        });

        // Test admin
        assert!(engine
            .has_permission("user1", Permission::Sign)
            .unwrap());
        assert!(engine
            .has_permission("user1", Permission::ConfigurePolicy)
            .unwrap());

        // Test contributor
        assert!(engine
            .has_permission("user2", Permission::Sign)
            .unwrap());
        assert!(!engine
            .has_permission("user2", Permission::Verify)
            .unwrap());

        // Test auditor
        assert!(!engine
            .has_permission("user3", Permission::Sign)
            .unwrap());
        assert!(engine
            .has_permission("user3", Permission::Verify)
            .unwrap());

        // Test lookup by email
        assert!(engine
            .has_permission("user1@example.com", Permission::Sign)
            .unwrap());
    }

    #[test]
    fn test_require_permission() {
        let mut engine = RbacEngine::with_default_config();

        engine.add_user(UserEntry {
            id: "auditor".to_string(),
            email: None,
            role: Role::Auditor,
        });

        // Should fail - auditor can't sign
        assert!(engine
            .require_permission("auditor", Permission::Sign)
            .is_err());

        // Should succeed - auditor can verify
        assert!(engine
            .require_permission("auditor", Permission::Verify)
            .is_ok());
    }

    #[test]
    fn test_user_not_found() {
        let engine = RbacEngine::with_default_config();
        assert!(engine
            .has_permission("nonexistent", Permission::Validate)
            .is_err());
    }
}
