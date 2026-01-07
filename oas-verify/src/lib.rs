//! oas-verify: Standards-compliant OpenAPI Validator
//!
//! This library provides OpenAPI document validation with a focus on
//! normative requirements from the specification text.

pub mod node;
pub mod parse;
pub mod normalize;
pub mod ref_resolve;
pub mod rules;
pub mod policy;
pub mod canonicalize;
pub mod fingerprint;
pub mod report;
pub mod diff;
pub mod attestation;
pub mod sbom;
pub mod audit;
pub mod rbac;
pub mod proxy;
pub mod mock;
pub mod arazzo;

/// Re-exports of common types
pub use rules::{ValidationIssue, RuleRegistry};
pub use report::{ValidationReport, ReportFormat};
pub use normalize::{OasVersion, ParseVersionError, detect_version};
pub use parse::load_file;
pub use node::{Node, Location};
pub use ref_resolve::{RefCache, RefError, FetchConfig, RemoteRefAllowlist};
pub use attestation::{
    AttestationPayload, DsseEnvelope, SigningKeyPair,
    AttestationError, sign_attestation, generate_key,
    SignaturePolicy, AllowedSigner,
    DEFAULT_KEY_PATH, ATTESTATION_VERSION,
};
pub use sbom::{Sbom, SbomFormat, SbomError, RefDependency, RefType};
pub use audit::{AuditEvent, AuditWriter, AuditError, EventType, SpecInfo, ValidationInfo, PolicyInfo, OpaPolicyInfo, SignerInfo, SummaryInfo};
pub use audit::AttestationInfo as AuditAttestationInfo;
pub use policy::opa::{
    OpaEngine, OpaConfig, OpaError, OpaResult,
    PolicyContext, PolicyDecision, PolicyViolation,
    SpecMetadata, ValidationSummary,
    EnvironmentInfo, UserInfo, DiffInfo,
};
pub use rbac::{RbacEngine, Role, Permission, RoleConfig, UserEntry, RbacError};
pub use mock::{MockServer, MockServerConfig, ResponseStrategy, MockError};
pub use arazzo::{
    ArazzoDescription, Info, SourceDescription, Workflow, Step,
    OperationTarget, Parameter, ParameterLocation, RequestBody, Replacement,
    Criterion, CriterionType, SuccessAction, FailureAction, Outputs, Components,
    RuntimeExpression, RuntimeExpressionPart, ExpressionParseError,
    parse_expression, validate_expression, contains_expression,
    NormalizedArazzo, ArazzoVersion, DependencyGraph, WorkflowNode, DependencyEdge,
    NormalizationError, DependencyError,
    load_arazzo_file, parse_arazzo_yaml, parse_arazzo_json, summarize_arazzo,
    ArazzoParseError, ArazzoParseResult, ArazzoSummary, WorkflowSummary, StepSummary,
    WorkflowExecutor, SourceLoader, SourceLoaderConfig, HttpClientConfig, ExecutionContext, ExecutionResult, StepResult, ExecutionError,
};

/// oas-verify version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
