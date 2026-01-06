// Copyright 2025 The OAS Authors
// SPDX-License-Identifier: Apache-2.0

//! RBAC error types.

use std::fmt;

/// Result type for RBAC operations.
pub type RbacResult<T> = Result<T, RbacError>;

/// Errors that can occur in RBAC operations.
#[derive(Debug)]
pub enum RbacError {
    /// User not found in RBAC database
    UserNotFound(String),

    /// Access denied for user
    AccessDenied { user: String, permission: String },

    /// Failed to load config file
    ConfigLoadFailed {
        path: std::path::PathBuf,
        source: std::io::Error,
    },

    /// Failed to parse config file
    ConfigParseFailed {
        path: std::path::PathBuf,
        message: String,
    },

    /// Invalid role string
    InvalidRole(String),
}

impl fmt::Display for RbacError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RbacError::UserNotFound(user) => write!(f, "User not found: {}", user),
            RbacError::AccessDenied { user, permission } => {
                write!(f, "Access denied: user '{}' lacks permission '{}'", user, permission)
            }
            RbacError::ConfigLoadFailed { path, .. } => {
                write!(f, "Failed to load RBAC config from: {}", path.display())
            }
            RbacError::ConfigParseFailed { path, message } => {
                write!(f, "Failed to parse RBAC config from {}: {}", path.display(), message)
            }
            RbacError::InvalidRole(role) => write!(f, "Invalid role: {}", role),
        }
    }
}

impl std::error::Error for RbacError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            RbacError::ConfigLoadFailed { source, .. } => Some(source),
            _ => None,
        }
    }
}
