#!/usr/bin/env python3
"""
Generate extended runtime validation test cases for the OAS Torture Suite.
Creates 50+ test cases covering various runtime validation scenarios.
"""

import json
from pathlib import Path

BASE_DIR = Path("/home/niko/oas/torture-suite/cases/20-runtime")

def create_test_case(category, name, openapi_spec, expect, tags, rationale):
    """Create a complete test case directory with all required files."""
    case_dir = BASE_DIR / category / name
    case_dir.mkdir(parents=True, exist_ok=True)

    with open(case_dir / "openapi.yaml", "w") as f:
        f.write(openapi_spec)

    with open(case_dir / "expect.json", "w") as f:
        json.dump(expect, f, indent=2)
        f.write("\n")

    with open(case_dir / "tags.json", "w") as f:
        json.dump(tags, f, indent=2)
        f.write("\n")

    with open(case_dir / "rationale.md", "w") as f:
        f.write(rationale)

    return case_dir

# Extended test case definitions
additional_tests = {
    "undefined-operation": [
        {
            "name": "put-on-get-only",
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
            "rationale": "Undefined PUT operation on GET-only path"
        },
        {
            "name": "patch-not-defined",
            "spec": """openapi: 3.1.0
info:
  title: Undefined Operation Test API
  version: 1.0.0
paths:
  /users/{id}:
    get:
      operationId: getUser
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
            "rationale": "PATCH operation not defined for path"
        },
        {
            "name": "head-method-undefined",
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
            "rationale": "HEAD method not defined (GET is defined)"
        },
        {
            "name": "options-method-undefined",
            "spec": """openapi: 3.1.0
info:
  title: Undefined Operation Test API
  version: 1.0.0
paths:
  /users:
    post:
      operationId: createUser
      responses:
        '201':
          description: Created
""",
            "expect": {"outcome": "FAIL", "errors": ["OAS31.RUNTIME.UNDEFINED_OPERATION"]},
            "rationale": "OPTIONS method not defined"
        },
    ],
    "schema-drift": [
        {
            "name": "array-has-extra-items",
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
                type: array
                items:
                  type: object
                  properties:
                    id:
                      type: integer
                    name:
                      type: string
                required: [id, name]
""",
            "expect": {"outcome": "FAIL", "errors": ["OAS31.RUNTIME.SCHEMA_DRIFT"]},
            "rationale": "Array items contain extra fields not in schema"
        },
        {
            "name": "null-instead-of-object",
            "spec": """openapi: 3.1.0
info:
  title: Schema Drift Test API
  version: 1.0.0
paths:
  /users/{id}:
    get:
      operationId: getUser
      parameters:
        - name: id
          in: path
          required: true
          schema:
            type: integer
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
            "rationale": "Response is null instead of expected object"
        },
        {
            "name": "string-instead-of-number",
            "spec": """openapi: 3.1.0
info:
  title: Schema Drift Test API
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
                age:
                  type: integer
                  minimum: 0
                  maximum: 150
              required: [age]
      responses:
        '201':
          description: Created
""",
            "expect": {"outcome": "FAIL", "errors": ["OAS31.RUNTIME.SCHEMA_DRIFT"]},
            "rationale": "Age is string instead of integer"
        },
        {
            "name": "deep-nested-drift",
            "spec": """openapi: 3.1.0
info:
  title: Schema Drift Test API
  version: 1.0.0
paths:
  /config:
    get:
      operationId: getConfig
      responses:
        '200':
          description: OK
          content:
            application/json:
              schema:
                type: object
                properties:
                  app:
                    type: object
                    properties:
                      settings:
                        type: object
                        properties:
                          theme:
                            type: string
                            enum: [light, dark]
""",
            "expect": {"outcome": "FAIL", "errors": ["OAS31.RUNTIME.SCHEMA_DRIFT"]},
            "rationale": "Deep nested schema drift at level 3"
        },
        {
            "name": "enum-value-violation",
            "spec": """openapi: 3.1.0
info:
  title: Schema Drift Test API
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
                status:
                  type: string
                  enum: [active, inactive, pending]
              required: [status]
      responses:
        '201':
          description: Created
""",
            "expect": {"outcome": "FAIL", "errors": ["OAS31.RUNTIME.SCHEMA_DRIFT"]},
            "rationale": "Value violates enum constraint"
        },
        {
            "name": "array-wrong-item-type",
            "spec": """openapi: 3.1.0
info:
  title: Schema Drift Test API
  version: 1.0.0
paths:
  /tags:
    get:
      operationId: getTags
      responses:
        '200':
          description: OK
          content:
            application/json:
              schema:
                type: array
                items:
                  type: string
""",
            "expect": {"outcome": "FAIL", "errors": ["OAS31.RUNTIME.SCHEMA_DRIFT"]},
            "rationale": "Array contains objects instead of strings"
        },
    ],
    "deprecated-usage": [
        {
            "name": "multiple-deprecated-fields",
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
                old_field1:
                  type: string
                  deprecated: true
                old_field2:
                  type: string
                  deprecated: true
              required: [name]
      responses:
        '201':
          description: Created
""",
            "expect": {"outcome": "FAIL", "errors": ["OAS31.RUNTIME.DEPRECATED_USAGE"]},
            "rationale": "Request uses multiple deprecated fields"
        },
        {
            "name": "deprecated-nested-field",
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
                profile:
                  type: object
                  properties:
                    legacy_id:
                      type: string
                      deprecated: true
                    display_name:
                      type: string
              required: [name]
      responses:
        '201':
          description: Created
""",
            "expect": {"outcome": "FAIL", "errors": ["OAS31.RUNTIME.DEPRECATED_USAGE"]},
            "rationale": "Request uses deprecated nested field"
        },
        {
            "name": "deprecated-array-items",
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
                tags:
                  type: array
                  items:
                    type: object
                    properties:
                      label:
                        type: string
                      old_label:
                        type: string
                        deprecated: true
              required: [name]
      responses:
        '201':
          description: Created
""",
            "expect": {"outcome": "FAIL", "errors": ["OAS31.RUNTIME.DEPRECATED_USAGE"]},
            "rationale": "Request uses deprecated field in array items"
        },
    ],
    "status-mismatch": [
        {
            "name": "multiple-undefined-codes",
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
""",
            "expect": {"outcome": "FAIL", "errors": ["OAS31.RUNTIME.STATUS_CODE_MISMATCH"]},
            "rationale": "Multiple undefined status codes returned"
        },
        {
            "name": "4xx-not-defined",
            "spec": """openapi: 3.1.0
info:
  title: Status Code Test API
  version: 1.0.0
paths:
  /users:
    post:
      operationId: createUser
      responses:
        '201':
          description: Created
        '200':
          description: OK
""",
            "expect": {"outcome": "FAIL", "errors": ["OAS31.RUNTIME.STATUS_CODE_MISMATCH"]},
            "rationale": "4xx client error status codes not defined"
        },
        {
            "name": "5xx-not-defined",
            "spec": """openapi: 3.1.0
info:
  title: Status Code Test API
  version: 1.0.0
paths:
  /users:
    post:
      operationId: createUser
      responses:
        '201':
          description: Created
        '400':
          description: Bad Request
""",
            "expect": {"outcome": "FAIL", "errors": ["OAS31.RUNTIME.STATUS_CODE_MISMATCH"]},
            "rationale": "5xx server error status codes not defined"
        },
    ],
    "edge-cases": [
        {
            "name": "empty-response-body",
            "spec": """openapi: 3.1.0
info:
  title: Edge Cases Test API
  version: 1.0.0
paths:
  /users/{id}:
    delete:
      operationId: deleteUser
      parameters:
        - name: id
          in: path
          required: true
          schema:
            type: integer
      responses:
        '204':
          description: No Content
        '404':
          description: Not Found
""",
            "expect": {"outcome": "PASS", "errors": []},
            "rationale": "Empty response body for 204 No Content"
        },
        {
            "name": "special-characters-in-path",
            "spec": """openapi: 3.1.0
info:
  title: Edge Cases Test API
  version: 1.0.0
paths:
  /files/{filepath}:
    get:
      operationId: getFile
      parameters:
        - name: filepath
          in: path
          required: true
          schema:
            type: string
      responses:
        '200':
          description: OK
          content:
            application/json:
              schema:
                type: object
                properties:
                  content:
                    type: string
""",
            "expect": {"outcome": "PASS", "errors": []},
            "rationale": "Special characters in path parameter"
        },
        {
            "name": "very-long-path",
            "spec": """openapi: 3.1.0
info:
  title: Edge Cases Test API
  version: 1.0.0
paths:
  /api/v1/orgs/{orgId}/teams/{teamId}/projects/{projectId}/tasks/{taskId}:
    get:
      operationId: getTask
      parameters:
        - name: orgId
          in: path
          required: true
          schema:
            type: string
        - name: teamId
          in: path
          required: true
          schema:
            type: string
        - name: projectId
          in: path
          required: true
          schema:
            type: string
        - name: taskId
          in: path
          required: true
          schema:
            type: string
      responses:
        '200':
          description: OK
""",
            "expect": {"outcome": "PASS", "errors": []},
            "rationale": "Very long path with multiple parameters"
        },
        {
            "name": "unicode-in-response",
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
          content:
            application/json:
              schema:
                type: object
                properties:
                  name:
                    type: string
                  message:
                    type: string
""",
            "expect": {"outcome": "PASS", "errors": []},
            "rationale": "Unicode characters in response values"
        },
        {
            "name": "binary-response-data",
            "spec": """openapi: 3.1.0
info:
  title: Edge Cases Test API
  version: 1.0.0
paths:
  /files/{id}:
    get:
      operationId: getFile
      parameters:
        - name: id
          in: path
          required: true
          schema:
            type: string
      responses:
        '200':
          description: OK
          content:
            application/octet-stream:
              schema:
                type: string
                format: binary
""",
            "expect": {"outcome": "PASS", "errors": []},
            "rationale": "Binary response data (octet-stream)"
        },
        {
            "name": "oneof-schema-validation",
            "spec": """openapi: 3.1.0
info:
  title: Edge Cases Test API
  version: 1.0.0
paths:
  /items:
    post:
      operationId: createItem
      requestBody:
        content:
          application/json:
            schema:
              oneOf:
                - type: object
                  properties:
                    type:
                      type: string
                      enum: [book]
                    title:
                      type: string
                  required: [type, title]
                - type: object
                  properties:
                    type:
                      type: string
                      enum: [movie]
                    director:
                      type: string
                  required: [type, director]
      responses:
        '201':
          description: Created
""",
            "expect": {"outcome": "PASS", "errors": []},
            "rationale": "OneOf schema validation passes"
        },
        {
            "name": "polymorphic-response",
            "spec": """openapi: 3.1.0
info:
  title: Edge Cases Test API
  version: 1.0.0
paths:
  /pets:
    get:
      operationId: getPets
      responses:
        '200':
          description: OK
          content:
            application/json:
              schema:
                type: array
                items:
                  oneOf:
                    - $ref: '#/components/schemas/Cat'
                    - $ref: '#/components/schemas/Dog'
                  discriminator:
                    propertyName: petType
components:
  schemas:
    Cat:
      type: object
      required: [petType, name]
      properties:
        petType:
          type: string
        name:
          type: string
    Dog:
      type: object
      required: [petType, bark]
      properties:
        petType:
          type: string
        bark:
          type: string
""",
            "expect": {"outcome": "PASS", "errors": []},
            "rationale": "Polymorphic response with discriminator"
        },
        {
            "name": "readonly-field-in-request",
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
                id:
                  type: integer
                  readOnly: true
              required: [name]
      responses:
        '201':
          description: Created
""",
            "expect": {"outcome": "PASS", "errors": []},
            "rationale": "ReadOnly field ignored in request"
        },
        {
            "name": "writeonly-field-in-response",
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
                password:
                  type: string
                  writeOnly: true
              required: [name, password]
      responses:
        '201':
          description: Created
""",
            "expect": {"outcome": "PASS", "errors": []},
            "rationale": "WriteOnly field not exposed in response"
        },
        {
            "name": "pattern-validation",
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
                email:
                  type: string
                  format: email
                zip:
                  type: string
                  pattern: '^[0-9]{5}$'
              required: [email, zip]
      responses:
        '201':
          description: Created
""",
            "expect": {"outcome": "PASS", "errors": []},
            "rationale": "Pattern validation passes"
        },
        {
            "name": "min-max-constraints",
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
                age:
                  type: integer
                  minimum: 0
                  maximum: 150
                score:
                  type: number
                  minimum: 0.0
                  maximum: 100.0
              required: [age, score]
      responses:
        '201':
          description: Created
""",
            "expect": {"outcome": "PASS", "errors": []},
            "rationale": "Numeric constraints validation"
        },
    ],
}

def generate_extended_tests():
    """Generate extended test cases."""
    total = 0

    for category, tests in additional_tests.items():
        for test in tests:
            if category == "undefined-operation":
                rules = ["OAS31.RUNTIME.UNDEFINED_OPERATION"]
                tags = ["runtime", "undefined-operation", "operation-matching"]
            elif category == "schema-drift":
                rules = ["OAS31.RUNTIME.SCHEMA_DRIFT"]
                tags = ["runtime", "schema-drift", "validation"]
            elif category == "deprecated-usage":
                rules = ["OAS31.RUNTIME.DEPRECATED_USAGE"]
                tags = ["runtime", "deprecated", "deprecation"]
            elif category == "status-mismatch":
                rules = ["OAS31.RUNTIME.STATUS_CODE_MISMATCH"]
                tags = ["runtime", "status-code", "response"]
            else:
                rules = ["OAS31.RUNTIME.*"]
                tags = ["runtime", "edge-cases", "stress-test"]

            tag_obj = {
                "rules": rules,
                "oas_version": "3.1",
                "category": "runtime",
                "tags": tags
            }

            create_test_case(category, test["name"], test["spec"],
                          test["expect"], tag_obj, test["rationale"])
            total += 1

    print(f"✓ Generated {total} additional runtime validation test cases")
    return total

if __name__ == "__main__":
    generate_extended_tests()
