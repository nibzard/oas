//! Validator adapters for running different OpenAPI validators

pub mod validator;
pub mod oas_verify;

pub use validator::ValidatorAdapter;
pub use oas_verify::OasVerifyAdapter;
