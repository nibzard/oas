// Copyright 2025 The OAS Authors
// SPDX-License-Identifier: Apache-2.0

//! RBAC configuration structures.

use crate::rbac::roles::Role;
use serde::{Deserialize, Serialize};

/// RBAC configuration.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RoleConfig {
    /// List of users and their role assignments.
    #[serde(default)]
    pub users: Vec<UserEntry>,
}

/// User entry in the RBAC system.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserEntry {
    /// Unique user identifier (e.g., key fingerprint, username)
    pub id: String,

    /// Optional email address for lookup
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,

    /// Assigned role
    pub role: Role,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_role_config_default() {
        let config = RoleConfig::default();
        assert!(config.users.is_empty());
    }

    #[test]
    fn test_user_entry_serialization() {
        let user = UserEntry {
            id: "test-user".to_string(),
            email: Some("test@example.com".to_string()),
            role: Role::Admin,
        };

        let json = serde_json::to_string(&user).unwrap();
        assert!(json.contains("test-user"));
        assert!(json.contains("test@example.com"));
        assert!(json.contains("admin"));

        let deserialized: UserEntry = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.id, user.id);
        assert_eq!(deserialized.email, user.email);
        assert_eq!(deserialized.role, user.role);
    }

    #[test]
    fn test_role_config_serialization() {
        let config = RoleConfig {
            users: vec![
                UserEntry {
                    id: "admin1".to_string(),
                    email: Some("admin@example.com".to_string()),
                    role: Role::Admin,
                },
                UserEntry {
                    id: "contributor1".to_string(),
                    email: Some("contrib@example.com".to_string()),
                    role: Role::Contributor,
                },
            ],
        };

        let json = serde_json::to_string_pretty(&config).unwrap();
        let deserialized: RoleConfig = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.users.len(), 2);
        assert_eq!(deserialized.users[0].role, Role::Admin);
        assert_eq!(deserialized.users[1].role, Role::Contributor);
    }

    #[test]
    fn test_user_entry_without_email() {
        let user = UserEntry {
            id: "key-fingerprint-123".to_string(),
            email: None,
            role: Role::Auditor,
        };

        let json = serde_json::to_string(&user).unwrap();
        // Email should not be in the serialized output when None
        assert!(!json.contains("email"));

        let deserialized: UserEntry = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.id, user.id);
        assert!(deserialized.email.is_none());
        assert_eq!(deserialized.role, user.role);
    }
}
