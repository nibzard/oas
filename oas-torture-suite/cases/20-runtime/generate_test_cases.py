#!/usr/bin/env python3
"""
Generate runtime validation test cases for the OAS Torture Suite.
Creates test cases for undefined operations, schema drift, deprecated usage,
and status code mismatches.
"""

import json
import os
from pathlib import Path

# Base directory
BASE_DIR = Path("/home/niko/oas/oas-torture-suite/cases/20-runtime")

def create_test_case(category, name, openapi_spec, expect, tags, rationale):
    """Create a complete test case directory with all required files."""
    case_dir = BASE_DIR / category / name
    case_dir.mkdir(parents=True, exist_ok=True)

    # Write openapi.yaml
    with open(case_dir / "openapi.yaml", "w") as f:
        f.write(openapi_spec)

    # Write expect.json
    with open(case_dir / "expect.json", "w") as f:
        json.dump(expect, f, indent=2)
        f.write("\n")

    # Write tags.json
    with open(case_dir / "tags.json", "w") as f:
        json.dump(tags, f, indent=2)
        f.write("\n")

    # Write rationale.md
    with open(case_dir / "rationale.md", "w") as f:
        f.write(rationale)

    return case_dir

# ============================================================================
# UNDEFINED OPERATION TEST CASES
# ============================================================================

undefined_tests = [
    {
        "name": "get-undefined-path",
        "spec": """openapi: 3.1.0
info:
  title: Undefined Operation Test API
  version: 1.0.0
paths:
  /users:
    get:
      operationId: getUsers
      responses:
        '200':
          description: OK
""",
        "expect": {"outcome": "PASS", "errors": []},
        "rationale": """# Valid API - No Undefined Operations

This test case validates a well-defined API where all operations are properly
specified in the OpenAPI document. Runtime validation should not detect any
undefined operations when only defined paths are called.

**Valid calls:**
- GET /users (defined in spec)

**Scenario:** PASS - All operations are defined
"""
    },
    {
        "name": "post-undefined-path",
        "spec": """openapi: 3.1.0
info:
  title: Undefined Operation Test API
  version: 1.0.0
paths:
  /users:
    get:
      operationId: getUsers
      responses:
        '200':
          description: OK
""",
        "expect": {"outcome": "FAIL", "errors": ["OAS31.RUNTIME.UNDEFINED_OPERATION"]},
        "rationale": """# Undefined Operation - POST to GET-only Path

This test case validates detection of undefined operations. The spec defines
GET /users, but runtime traffic includes POST /users which is not defined.

**Invalid call:**
- POST /users (not defined in spec)

**Scenario:** FAIL - Operation not defined for this HTTP method
"""
    },
    {
        "name": "path-not-in-spec",
        "spec": """openapi: 3.1.0
info:
  title: Undefined Operation Test API
  version: 1.0.0
paths:
  /users:
    get:
      operationId: getUsers
      responses:
        '200':
          description: OK
""",
        "expect": {"outcome": "FAIL", "errors": ["OAS31.RUNTIME.UNDEFINED_OPERATION"]},
        "rationale": """# Undefined Operation - Path Not in Spec

This test case validates detection of calls to paths that don't exist in the
OpenAPI specification at all.

**Invalid call:**
- GET /products (path not defined in spec)

**Scenario:** FAIL - Path not found in specification
"""
    },
    {
        "name": "undefined-operation-with-params",
        "spec": """openapi: 3.1.0
info:
  title: Undefined Operation Test API
  version: 1.0.0
paths:
  /users/{id}:
    get:
      operationId: getUserById
      parameters:
        - name: id
          in: path
          required: true
          schema:
            type: integer
      responses:
        '200':
          description: OK
""",
        "expect": {"outcome": "FAIL", "errors": ["OAS31.RUNTIME.UNDEFINED_OPERATION"]},
        "rationale": """# Undefined Operation - Wrong HTTP Method

This test case validates detection of undefined operations even when the path
exists but is defined for a different HTTP method.

**Invalid call:**
- DELETE /users/123 (operation not defined for DELETE)

**Scenario:** FAIL - HTTP method not defined for this path
"""
    },
]

# ============================================================================
# SCHEMA DRIFT TEST CASES
# ============================================================================

schema_drift_tests = [
    {
        "name": "response-matches-schema",
        "spec": """openapi: 3.1.0
info:
  title: Schema Drift Test API
  version: 1.0.0
paths:
  /users:
    get:
      operationId: getUsers
      responses:
        '200':
          description: OK
          content:
            application/json:
              schema:
                type: object
                properties:
                  id:
                    type: integer
                  name:
                    type: string
                required: [id, name]
""",
        "expect": {"outcome": "PASS", "errors": []},
        "rationale": """# Valid Response - Schema Matches

This test case validates a response that perfectly matches the defined schema.
All fields are present with correct types and all required fields are included.

**Valid response:**
```json
{"id": 1, "name": "John"}
```

**Scenario:** PASS - Response matches schema exactly
"""
    },
    {
        "name": "extra-field-in-response",
        "spec": """openapi: 3.1.0
info:
  title: Schema Drift Test API
  version: 1.0.0
paths:
  /users:
    get:
      operationId: getUsers
      responses:
        '200':
          description: OK
          content:
            application/json:
              schema:
                type: object
                properties:
                  id:
                    type: integer
                  name:
                    type: string
                required: [id, name]
""",
        "expect": {"outcome": "FAIL", "errors": ["OAS31.RUNTIME.SCHEMA_DRIFT"]},
        "rationale": """# Schema Drift - Extra Field in Response

This test case validates detection of schema drift when the API response
contains fields not defined in the OpenAPI schema.

**Drift response:**
```json
{"id": 1, "name": "John", "email": "john@example.com"}
```

**Issue:** Field `email` is not defined in the schema

**Scenario:** FAIL - Extra field detected (schema drift)
"""
    },
    {
        "name": "wrong-field-type",
        "spec": """openapi: 3.1.0
info:
  title: Schema Drift Test API
  version: 1.0.0
paths:
  /users:
    get:
      operationId: getUsers
      responses:
        '200':
          description: OK
          content:
            application/json:
              schema:
                type: object
                properties:
                  id:
                    type: integer
                  name:
                    type: string
                required: [id, name]
""",
        "expect": {"outcome": "FAIL", "errors": ["OAS31.RUNTIME.SCHEMA_DRIFT"]},
        "rationale": """# Schema Drift - Wrong Field Type

This test case validates detection when response fields have different types
than specified in the schema.

**Drift response:**
```json
{"id": "1", "name": "John"}
```

**Issue:** Field `id` is string but schema specifies integer

**Scenario:** FAIL - Type mismatch detected (schema drift)
"""
    },
    {
        "name": "missing-required-field",
        "spec": """openapi: 3.1.0
info:
  title: Schema Drift Test API
  version: 1.0.0
paths:
  /users:
    get:
      operationId: getUsers
      responses:
        '200':
          description: OK
          content:
            application/json:
              schema:
                type: object
                properties:
                  id:
                    type: integer
                  name:
                    type: string
                required: [id, name]
""",
        "expect": {"outcome": "FAIL", "errors": ["OAS31.RUNTIME.SCHEMA_DRIFT"]},
        "rationale": """# Schema Drift - Missing Required Field

This test case validates detection when required fields are missing from
the API response.

**Drift response:**
```json
{"id": 1}
```

**Issue:** Required field `name` is missing

**Scenario:** FAIL - Required field missing (schema drift)
"""
    },
]

# ============================================================================
# DEPRECATED USAGE TEST CASES
# ============================================================================

deprecated_tests = [
    {
        "name": "no-deprecated-fields",
        "spec": """openapi: 3.1.0
info:
  title: Deprecated Usage Test API
  version: 1.0.0
paths:
  /users:
    post:
      operationId: createUser
      requestBody:
        content:
          application/json:
            schema:
              type: object
              properties:
                name:
                  type: string
                email:
                  type: string
              required: [name, email]
      responses:
        '201':
          description: Created
""",
        "expect": {"outcome": "PASS", "errors": []},
        "rationale": """# Valid Request - No Deprecated Fields

This test case validates a request that uses only current, non-deprecated
fields as defined in the OpenAPI specification.

**Valid request:**
```json
{"name": "John", "email": "john@example.com"}
```

**Scenario:** PASS - No deprecated fields used
"""
    },
    {
        "name": "uses-deprecated-field",
        "spec": """openapi: 3.1.0
info:
  title: Deprecated Usage Test API
  version: 1.0.0
paths:
  /users:
    post:
      operationId: createUser
      requestBody:
        content:
          application/json:
            schema:
              type: object
              properties:
                name:
                  type: string
                email:
                  type: string
                legacy_id:
                  type: string
                  deprecated: true
                  description: Use 'id' field instead
              required: [name]
      responses:
        '201':
          description: Created
""",
        "expect": {"outcome": "FAIL", "errors": ["OAS31.RUNTIME.DEPRECATED_USAGE"]},
        "rationale": """# Deprecated Field Usage

This test case validates detection when a request includes fields marked as
deprecated in the OpenAPI specification.

**Request with deprecated field:**
```json
{"name": "John", "legacy_id": "OLD-123"}
```

**Issue:** Field `legacy_id` is marked as deprecated

**Scenario:** FAIL - Deprecated field detected
"""
    },
    {
        "name": "deprecated-operation",
        "spec": """openapi: 3.1.0
info:
  title: Deprecated Usage Test API
  version: 1.0.0
paths:
  /users/legacy:
    post:
      operationId: legacyCreateUser
      deprecated: true
      requestBody:
        content:
          application/json:
            schema:
              type: object
              properties:
                name:
                  type: string
      responses:
        '201':
          description: Created
""",
        "expect": {"outcome": "FAIL", "errors": ["OAS31.RUNTIME.DEPRECATED_USAGE"]},
        "rationale": """# Deprecated Operation Usage

This test case validates detection when calling an entire operation that is
marked as deprecated in the OpenAPI specification.

**Deprecated operation call:**
- POST /users/legacy (operation marked as deprecated)

**Scenario:** FAIL - Deprecated operation called
"""
    },
]

# ============================================================================
# STATUS CODE MISMATCH TEST CASES
# ============================================================================

status_tests = [
    {
        "name": "defined-status-code",
        "spec": """openapi: 3.1.0
info:
  title: Status Code Test API
  version: 1.0.0
paths:
  /users:
    get:
      operationId: getUsers
      responses:
        '200':
          description: OK
        '404':
          description: Not Found
""",
        "expect": {"outcome": "PASS", "errors": []},
        "rationale": """# Valid Status Code - Defined in Spec

This test case validates a response with a status code that is properly
defined in the OpenAPI specification.

**Valid status codes:**
- 200 OK (defined)
- 404 Not Found (defined)

**Scenario:** PASS - Status code is defined
"""
    },
    {
        "name": "undefined-status-code",
        "spec": """openapi: 3.1.0
info:
  title: Status Code Test API
  version: 1.0.0
paths:
  /users:
    get:
      operationId: getUsers
      responses:
        '200':
          description: OK
        '404':
          description: Not Found
""",
        "expect": {"outcome": "FAIL", "errors": ["OAS31.RUNTIME.STATUS_CODE_MISMATCH"]},
        "rationale": """# Undefined Status Code

This test case validates detection when the API returns a status code not
defined in the OpenAPI specification for that operation.

**Undefined status code:**
- 500 Internal Server Error (not defined in spec)

**Scenario:** FAIL - Status code not defined for this operation
"""
    },
    {
        "name": "default-response-defined",
        "spec": """openapi: 3.1.0
info:
  title: Status Code Test API
  version: 1.0.0
paths:
  /users:
    get:
      operationId: getUsers
      responses:
        '200':
          description: OK
        'default':
          description: Default error response
""",
        "expect": {"outcome": "PASS", "errors": []},
        "rationale": """# Valid Status Code - Default Response Defined

This test case validates that when a 'default' response is defined, any
status code not explicitly listed is acceptable.

**Valid status codes:**
- 200 OK (explicitly defined)
- 500, 403, etc. (covered by 'default' response)

**Scenario:** PASS - Default response covers other codes
"""
    },
]

# ============================================================================
# EDGE CASES TEST CASES
# ============================================================================

edge_case_tests = [
    {
        "name": "large-payload-valid",
        "spec": """openapi: 3.1.0
info:
  title: Edge Cases Test API
  version: 1.0.0
paths:
  /data:
    post:
      operationId: postData
      requestBody:
        content:
          application/json:
            schema:
              type: object
              properties:
                items:
                  type: array
                  items:
                    type: object
                    properties:
                      id:
                        type: integer
                      value:
                        type: string
      responses:
        '201':
          description: Created
""",
        "expect": {"outcome": "PASS", "errors": []},
        "rationale": """# Edge Case - Large Valid Payload

This test case validates handling of large payloads that conform to the schema.
Tests performance and memory handling with valid data.

**Scenario:** PASS - Large payload matches schema
"""
    },
    {
        "name": "concurrent-requests",
        "spec": """openapi: 3.1.0
info:
  title: Edge Cases Test API
  version: 1.0.0
paths:
  /users:
    get:
      operationId: getUsers
      responses:
        '200':
          description: OK
          content:
            application/json:
              schema:
                type: array
                items:
                  type: object
                  properties:
                    id:
                      type: integer
                    name:
                      type: string
""",
        "expect": {"outcome": "PASS", "errors": []},
        "rationale": """# Edge Case - Concurrent Requests

This test case validates handling of multiple concurrent requests to the same
operation. Tests thread safety and concurrent access handling.

**Scenario:** PASS - Concurrent requests handled correctly
"""
    },
    {
        "name": "malformed-json-request",
        "spec": """openapi: 3.1.0
info:
  title: Edge Cases Test API
  version: 1.0.0
paths:
  /users:
    post:
      operationId: createUser
      requestBody:
        content:
          application/json:
            schema:
              type: object
              properties:
                name:
                  type: string
              required: [name]
      responses:
        '201':
          description: Created
        '400':
          description: Bad Request
""",
        "expect": {"outcome": "PASS", "errors": []},
        "rationale": """# Edge Case - Malformed JSON

This test case validates handling of malformed JSON in request bodies.
The API should reject invalid JSON with appropriate error handling.

**Scenario:** PASS - Malformed JSON rejected with 400
"""
    },
    {
        "name": "nested-schema-drift",
        "spec": """openapi: 3.1.0
info:
  title: Edge Cases Test API
  version: 1.0.0
paths:
  /users:
    get:
      operationId: getUsers
      responses:
        '200':
          description: OK
          content:
            application/json:
              schema:
                type: object
                properties:
                  user:
                    type: object
                    properties:
                      id:
                        type: integer
                      name:
                        type: string
                    required: [id, name]
""",
        "expect": {"outcome": "FAIL", "errors": ["OAS31.RUNTIME.SCHEMA_DRIFT"]},
        "rationale": """# Edge Case - Nested Schema Drift

This test case validates detection of schema drift in nested objects.
Drift can occur at any nesting level.

**Drift response:**
```json
{"user": {"id": 1, "name": "John", "extra": "field"}}
```

**Issue:** Extra field in nested object

**Scenario:** FAIL - Nested schema drift detected
"""
    },
]

# ============================================================================
# GENERATE ALL TEST CASES
# ============================================================================

def generate_all_tests():
    """Generate all test cases."""

    for test in undefined_tests:
        tags = {
            "rules": ["OAS31.RUNTIME.UNDEFINED_OPERATION"],
            "oas_version": "3.1",
            "category": "runtime",
            "tags": ["runtime", "undefined-operation", "operation-matching"]
        }
        create_test_case("undefined-operation", test["name"], test["spec"],
                        test["expect"], tags, test["rationale"])

    for test in schema_drift_tests:
        tags = {
            "rules": ["OAS31.RUNTIME.SCHEMA_DRIFT"],
            "oas_version": "3.1",
            "category": "runtime",
            "tags": ["runtime", "schema-drift", "validation"]
        }
        create_test_case("schema-drift", test["name"], test["spec"],
                        test["expect"], tags, test["rationale"])

    for test in deprecated_tests:
        tags = {
            "rules": ["OAS31.RUNTIME.DEPRECATED_USAGE"],
            "oas_version": "3.1",
            "category": "runtime",
            "tags": ["runtime", "deprecated", "deprecation"]
        }
        create_test_case("deprecated-usage", test["name"], test["spec"],
                        test["expect"], tags, test["rationale"])

    for test in status_tests:
        tags = {
            "rules": ["OAS31.RUNTIME.STATUS_CODE_MISMATCH"],
            "oas_version": "3.1",
            "category": "runtime",
            "tags": ["runtime", "status-code", "response"]
        }
        create_test_case("status-mismatch", test["name"], test["spec"],
                        test["expect"], tags, test["rationale"])

    for test in edge_case_tests:
        tags = {
            "rules": ["OAS31.RUNTIME.*"],
            "oas_version": "3.1",
            "category": "runtime",
            "tags": ["runtime", "edge-cases", "stress-test"]
        }
        create_test_case("edge-cases", test["name"], test["spec"],
                        test["expect"], tags, test["rationale"])

    total = (len(undefined_tests) + len(schema_drift_tests) +
             len(deprecated_tests) + len(status_tests) + len(edge_case_tests))

    print(f"✓ Generated {total} runtime validation test cases")
    print(f"  - {len(undefined_tests)} undefined operation tests")
    print(f"  - {len(schema_drift_tests)} schema drift tests")
    print(f"  - {len(deprecated_tests)} deprecated usage tests")
    print(f"  - {len(status_tests)} status code mismatch tests")
    print(f"  - {len(edge_case_tests)} edge case tests")

if __name__ == "__main__":
    generate_all_tests()
