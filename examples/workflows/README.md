# Arazzo Workflow Examples

This directory contains example Arazzo 1.0.1 workflows demonstrating common API integration patterns. Each workflow includes a companion OpenAPI specification for reference.

## Overview

**Arazzo** is an OpenAPI Initiative specification for defining API workflows as sequences of calls with dependencies. These examples demonstrate real-world patterns for documenting and testing multi-step API interactions.

For more information on Arazzo, see:
- [PHASE5.md](../../docs/PHASE5.md) - Phase 5 documentation
- [ARAZZO-RESEARCH.md](../../docs/ARAZZO-RESEARCH.md) - Detailed specification research

## Available Workflows

### 1. Authentication Flow (`auth-workflow.yaml`)

Demonstrates complete authentication lifecycle:
- User login with username/password
- Accessing protected resources with bearer tokens
- Token refresh for expired sessions
- Logout with token invalidation

**Files:**
- `auth-workflow.yaml` - Arazzo workflow definition
- `auth-api.yaml` - OpenAPI 3.1 spec for Authentication API

**Key Concepts:**
- Runtime expressions (`$response.body#/accessToken`)
- Parameter mapping
- Step dependencies (`dependsOn`)
- Success criteria validation
- Input/output schemas

### 2. CRUD Operations (`crud-workflow.yaml`)

Demonstrates complete Create, Read, Update, Delete lifecycle:
- Create new resources
- Read/retrieve resources
- Update resource properties
- Delete resources
- Bulk operations

**Files:**
- `crud-workflow.yaml` - Arazzo workflow definition
- `crud-api.yaml` - OpenAPI 3.1 spec for Task Management API

**Key Concepts:**
- Full CRUD workflow patterns
- Response data extraction
- Sequential step dependencies
- Aggregating results across steps

### 3. Pagination Patterns (`pagination-workflow.yaml`)

Demonstrates different pagination strategies:
- Offset-based pagination (page/pageSize)
- Cursor-based pagination
- Async job polling
- Cross-page data analysis

**Files:**
- `pagination-workflow.yaml` - Arazzo workflow definition
- `pagination-api.yaml` - OpenAPI 3.1 spec for Products API

**Key Concepts:**
- Multi-page iteration
- Cursor-based navigation
- Async job status polling with retry
- Aggregating paginated results

### 4. Webhook Integration (`webhook-workflow.yaml`)

Demonstrates webhook patterns for event-driven integrations:
- Configuring webhook endpoints
- Testing webhook delivery
- Signature verification
- Processing webhook events

**Files:**
- `webhook-workflow.yaml` - Arazzo workflow definition
- `webhook-api.yaml` - OpenAPI 3.1 spec for Payment Processing API

**Key Concepts:**
- Webhook setup and testing
- Signature verification
- Async event handling
- Webhook lifecycle management

## Usage

### Validating a Workflow

```bash
# Parse and validate Arazzo workflow
oas-verify parse-arazzo auth-workflow.yaml

# Validate with JSON output
oas-verify parse-arazzo crud-workflow.yaml --format json
```

### Understanding Workflow Structure

Each Arazzo workflow contains:

1. **Root Object**
   - `arazzo`: Version (1.0.1)
   - `info`: Metadata (title, version, description)
   - `sourceDescriptions`: References to OpenAPI specs

2. **Workflows**
   - `workflowId`: Unique identifier
   - `inputs`: JSON Schema for workflow inputs
   - `steps`: Ordered sequence of operations

3. **Steps**
   - `stepId`: Unique step identifier
   - `operationId`: References OpenAPI operation
   - `parameters`: Parameter mapping
   - `dependsOn`: Step dependencies
   - `successCriteria`: Expected conditions
   - `outputs`: Data extraction

### Runtime Expressions

Arazzo uses runtime expressions to reference dynamic data:

```yaml
# Workflow input
$inputs.username

# Response body field
$response.body#/accessToken

# Step output
$steps.login.outputs.sessionToken

# Response header
$response.headers#/X-Request-ID

# Status code
$statusCode
```

## Workflow Examples by Use Case

### Authentication & Authorization
- **File:** `auth-workflow.yaml`
- **Workflows:** `loginAndAccessProfile`, `tokenRefreshFlow`
- **Use Cases:** API authentication, session management

### Data Operations
- **File:** `crud-workflow.yaml`
- **Workflows:** `completeTaskLifecycle`, `bulkTaskOperations`
- **Use Cases:** Resource management, batch operations

### Large Dataset Handling
- **File:** `pagination-workflow.yaml`
- **Workflows:** `paginateAllProducts`, `cursorBasedSearch`, `exportAllProducts`
- **Use Cases:** Search results, data exports, analytics

### Event-Driven Integration
- **File:** `webhook-workflow.yaml`
- **Workflows:** `webhookSetupAndTest`, `paymentWithWebhookNotification`, `verifyIncomingWebhook`
- **Use Cases:** Payment processing, async notifications

## Validation Rules

When creating Arazzo workflows, oas-verify validates:

| Rule ID | Description |
|---------|-------------|
| `OAS31.WORKFLOW.MISSING_REQUIRED_FIELD` | Required field missing |
| `OAS31.WORKFLOW.DUPLICATE_STEP_ID` | Duplicate step ID in workflow |
| `OAS31.WORKFLOW.CIRCULAR_DEPENDENCY` | Circular step dependencies |
| `OAS31.WORKFLOW.INVALID_DEPENDENCY` | dependsOn references non-existent step |
| `OAS31.WORKFLOW.STEP_OPERATION_NOT_FOUND` | operationId not found in spec |
| `OAS31.WORKFLOW.MISSING_REQUIRED_PARAMETER` | Required operation parameter not provided |

## Best Practices

1. **Descriptive Identifiers**: Use clear, descriptive `workflowId` and `stepId` values
2. **Input Validation**: Define JSON Schema for workflow inputs
3. **Error Handling**: Use `onFailure` actions for graceful error handling
4. **Success Criteria**: Always define `successCriteria` for critical steps
5. **Documentation**: Include `summary` and `description` for all workflows and steps
6. **Parameter Mapping**: Explicitly map all parameters to avoid ambiguity
7. **Output Extraction**: Use `outputs` to make downstream steps more readable

## Contributing

When adding new workflow examples:

1. Create companion OpenAPI spec in `{name}-api.yaml`
2. Create Arazzo workflow in `{name}-workflow.yaml`
3. Document the pattern in this README
4. Include comments for complex logic
5. Test with `oas-verify parse-arazzo`

## Resources

- [Arazzo 1.0.1 Specification](https://spec.openapis.org/arazzo/latest.html)
- [PHASE5.md](../../docs/PHASE5.md) - Phase 5 documentation
- [ARAZZO-RESEARCH.md](../../docs/ARAZZO-RESEARCH.md) - Detailed research
- [oas-verify CLI](../../README.md) - Validator documentation
