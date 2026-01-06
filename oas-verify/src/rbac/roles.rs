// Copyright 2025 The OAS Authors
// SPDX-License-Identifier: Apache-2.0

//! Role and permission definitions.

use serde::{Deserialize, Serialize};

/// Role in the RBAC system.
///
/// Roles have a hierarchy: Admin > Contributor > Auditor
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// Administrator with full access
    Admin,
    /// Contributor can sign and validate
    Contributor,
    /// Auditor can only verify
    Auditor,
}

impl Role {
    /// Check if this role has a specific permission.
    pub fn has_permission(self, permission: Permission) -> bool {
        match self {
            Role::Admin => true, // Admin has all permissions
            Role::Contributor => matches!(
                permission,
                Permission::Sign | Permission::Validate | Permission::Read
            ),
            Role::Auditor => matches!(
                permission,
                Permission::Verify | Permission::Read | Permission::AuditLog
            ),
        }
    }

    /// Get all permissions for this role.
    pub fn permissions(self) -> Vec<Permission> {
        Permission::all()
            .into_iter()
            .filter(|p| self.has_permission(*p))
            .collect()
    }
}

impl std::fmt::Display for Role {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Role::Admin => write!(f, "admin"),
            Role::Contributor => write!(f, "contributor"),
            Role::Auditor => write!(f, "auditor"),
        }
    }
}

impl std::str::FromStr for Role {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "admin" => Ok(Role::Admin),
            "contributor" => Ok(Role::Contributor),
            "auditor" => Ok(Role::Auditor),
            _ => Err(format!("invalid role: {}", s)),
        }
    }
}

/// Permission in the RBAC system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Permission {
    /// Sign an OpenAPI document
    Sign,
    /// Validate an OpenAPI document
    Validate,
    /// Verify signatures and attestations
    Verify,
    /// Configure OPA policies
    ConfigurePolicy,
    /// Read documents and metadata
    Read,
    /// Access audit logs
    AuditLog,
}

impl Permission {
    /// Get all defined permissions.
    pub fn all() -> Vec<Self> {
        vec![
            Permission::Sign,
            Permission::Validate,
            Permission::Verify,
            Permission::ConfigurePolicy,
            Permission::Read,
            Permission::AuditLog,
        ]
    }
}

impl std::fmt::Display for Permission {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Permission::Sign => write!(f, "sign"),
            Permission::Validate => write!(f, "validate"),
            Permission::Verify => write!(f, "verify"),
            Permission::ConfigurePolicy => write!(f, "configure_policy"),
            Permission::Read => write!(f, "read"),
            Permission::AuditLog => write!(f, "audit_log"),
        }
    }
}

impl std::str::FromStr for Permission {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "sign" => Ok(Permission::Sign),
            "validate" => Ok(Permission::Validate),
            "verify" => Ok(Permission::Verify),
            "configure_policy" => Ok(Permission::ConfigurePolicy),
            "read" => Ok(Permission::Read),
            "audit_log" => Ok(Permission::AuditLog),
            _ => Err(format!("invalid permission: {}", s)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_role_from_str() {
        assert_eq!(Role::from_str("admin").unwrap(), Role::Admin);
        assert_eq!(Role::from_str("ADMIN").unwrap(), Role::Admin);
        assert_eq!(Role::from_str("contributor").unwrap(), Role::Contributor);
        assert_eq!(Role::from_str("auditor").unwrap(), Role::Auditor);
        assert!(Role::from_str("invalid").is_err());
    }

    #[test]
    fn test_permission_from_str() {
        assert_eq!(Permission::from_str("sign").unwrap(), Permission::Sign);
        assert_eq!(Permission::from_str("validate").unwrap(), Permission::Validate);
        assert_eq!(Permission::from_str("verify").unwrap(), Permission::Verify);
        assert!(Permission::from_str("invalid").is_err());
    }

    #[test]
    fn test_role_permissions_comprehensive() {
        // Admin should have all permissions
        for perm in Permission::all() {
            assert!(Role::Admin.has_permission(perm));
        }

        // Contributor specific permissions
        assert!(Role::Contributor.has_permission(Permission::Sign));
        assert!(Role::Contributor.has_permission(Permission::Validate));
        assert!(Role::Contributor.has_permission(Permission::Read));
        assert!(!Role::Contributor.has_permission(Permission::Verify));
        assert!(!Role::Contributor.has_permission(Permission::ConfigurePolicy));
        assert!(!Role::Contributor.has_permission(Permission::AuditLog));

        // Auditor specific permissions
        assert!(!Role::Auditor.has_permission(Permission::Sign));
        assert!(!Role::Auditor.has_permission(Permission::Validate));
        assert!(Role::Auditor.has_permission(Permission::Verify));
        assert!(!Role::Auditor.has_permission(Permission::ConfigurePolicy));
        assert!(Role::Auditor.has_permission(Permission::Read));
        assert!(Role::Auditor.has_permission(Permission::AuditLog));
    }
}
