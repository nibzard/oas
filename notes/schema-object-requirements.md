# Schema Object Requirements Extraction

Extracted from OpenAPI 3.1 Specification Section 4.8.24
Spec URL: https://spec.openapis.org/oas/v3.1.0.html#schema-object

## Overview

The Schema Object is a superset of the JSON Schema Specification Draft 2020-12. It allows the definition of input and output data types, including objects, primitives, and arrays.

## Key Architectural Points

### Schema Object vs JSON Schema
- Schema Object is a **superset** of JSON Schema Draft 2020-12
- Property definitions follow JSON Schema and do not add additional semantics unless stated
- OAS defers to JSON Schema for application-defined behavior (e.g., annotations)
- Schema Objects within the OAS dialect use the OAS base vocabulary plus JSON Schema Draft 2020-12 vocabularies

### OAS Dialect Identifier
- Dialect ID: `https://spec.openapis.org/oas/3.1/dialect/base`
- This identifies the OAS Schema Object dialect for OAS 3.1

## Extracted Normative Requirements

### 1. Schema Dialect Definition (Section 4.8.24.1)

#### 1.1 OAS Dialect Schema ID
- **Requirement**: "The OpenAPI Schema Object dialect for this version of the specification is identified by the URI `https://spec.openapis.org/oas/3.1/dialect/base`"
- **Level**: MUST (identification)
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#schema-object
- **Validation**: This is the identifier for the OAS 3.1 dialect
- **Note**: Tooling MUST support this dialect ID
- **Proposed Rule ID**: N/A (this is informational/identification)

### 2. Extended Properties (Section 4.8.24.1)

#### 2.1 Description Property Extension
- **Requirement**: "description - [CommonMark] syntax MAY be used for rich text representation"
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#schema-object
- **Validation**: If present, description should be valid CommonMark markdown
- **Note**: Extends JSON Schema description to allow CommonMark
- **Proposed Rule ID**: `OAS31.SCHEMA.DESCRIPTION_COMMONMARK`

#### 2.2 Format Property Extension
- **Requirement**: "format - See Data Type Formats for further details. While relying on JSON Schema's defined formats, the OAS offers a few additional predefined formats"
- **Level**: MAY (extension)
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#schema-object
- **Validation**: OAS defines additional formats beyond JSON Schema
- **Note**: See Section 4.4 Data Types for OAS-specific formats (int32, int64, float, double, password)
- **Proposed Rule ID**: `OAS31.SCHEMA.FORMAT_OAS_EXTENSION`

### 3. Additional Properties Support (Section 4.8.24.1)

#### 3.1 Arbitrary Properties Allowed
- **Requirement**: "In addition to the JSON Schema properties comprising the OAS dialect, the Schema Object supports keywords from any other vocabularies, or entirely arbitrary properties"
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#schema-object
- **Validation**: Schema Objects can have additional properties beyond JSON Schema
- **Note**: This allows custom vocabularies and extensions
- **Proposed Rule ID**: N/A (allowing extensions is intentional)

### 4. OAS-Specific Fixed Fields (Section 4.8.24.2)

#### 4.1 Discriminator Field
- **Requirement**: "Adds support for polymorphism. The discriminator is an object name that is used to differentiate between other schemas which may satisfy the payload description"
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#schema-object
- **Validation**: If present, must be a valid Discriminator Object
- **Note**: See Composition and Inheritance section for details
- **Proposed Rule ID**: `OAS31.SCHEMA.DISCRIMINATOR_VALID`

#### 4.2 XML Field Usage Constraint
- **Requirement**: "This MAY be used only on properties schemas. It has no effect on root schemas"
- **Level**: MAY (with constraint)
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#schema-object
- **Validation**: xml field should only be used on property schemas, not root schemas
- **Note**: Warn if xml is used on a root schema (informational)
- **Proposed Rule ID**: `OAS31.SCHEMA.XML_ON_ROOT`

#### 4.3 External Docs Field
- **Requirement**: "Additional external documentation for this schema"
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#schema-object
- **Validation**: If present, must be a valid External Documentation Object
- **Proposed Rule ID**: `OAS31.SCHEMA.EXTERNAL_DOCS_VALID`

#### 4.4 Example Field Deprecated
- **Requirement**: "__Deprecated:__ The `example` property has been deprecated in favor of the JSON Schema `examples` keyword. Use of `example` is discouraged, and later versions of this specification may remove it"
- **Level**: NOT RECOMMENDED (deprecated)
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#schema-object
- **Validation**: Warn if deprecated example field is used
- **Note**: Should use JSON Schema examples keyword instead
- **Proposed Rule ID**: `OAS31.SCHEMA.DEPRECATED_EXAMPLE`

### 5. Specification Extensions (Section 4.8.24.2)

#### 5.1 Extensions Without x- Prefix
- **Requirement**: "This object MAY be extended with Specification Extensions, though as noted, additional properties MAY omit the `x-` prefix within this object"
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#schema-object
- **Validation**: Schema Objects can have extensions without x- prefix (unlike other OAS objects)
- **Note**: This is unique to Schema Objects - other OAS objects require x- prefix
- **Proposed Rule ID**: N/A (this is intentional flexibility)

### 6. Composition and Inheritance / Polymorphism (Section 4.8.24.2.1)

#### 6.1 AllOf Composition
- **Requirement**: "The OpenAPI Specification allows combining and extending model definitions using the `allOf` property of JSON Schema, in effect offering model composition"
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#schema-object-composition
- **Validation**: Uses JSON Schema allOf keyword
- **Note**: allOf takes an array validated independently but composing a single object
- **Proposed Rule ID**: Delegated to JSON Schema validation

#### 6.2 Discriminator Property Required Field
- **Requirement**: "As such, the `discriminator` field MUST be a required field"
- **Level**: MUST (when discriminator is used)
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#schema-object-composition
- **Validation**: When discriminator is used, the property it references must be required
- **Note**: The discriminator property name must be in the required array
- **Proposed Rule ID**: `OAS31.SCHEMA.DISCRIMINATOR_PROPERTY_REQUIRED`

#### 6.3 Inline Schemas Cannot Be Used in Polymorphism
- **Requirement**: "As such, inline schema definitions, which do not have a given id, _cannot_ be used in polymorphism"
- **Level**: CANNOT
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#schema-object-composition
- **Validation**: Inline schemas (not in components/schemas) cannot be discriminator targets
- **Note**: Discriminator values must map to named schemas
- **Proposed Rule ID**: `OAS31.SCHEMA.INLINE_DISCRIMINATOR_TARGET`

### 7. XML Modeling (Section 4.8.24.2.2)

#### 7.1 XML Property Metadata
- **Requirement**: "The xml property allows extra definitions when translating the JSON definition to XML"
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#schema-object-xml
- **Validation**: Informational - for XML serialization
- **Note**: See XML Object section (4.8.26) for details
- **Proposed Rule ID**: Delegated to XML Object validation

### 8. Schema Dialect Specification (Section 4.8.24.2.3)

#### 8.1 $schema Keyword MAY Be Present
- **Requirement**: "The `$schema` keyword MAY be present in any root Schema Object"
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#schema-dialects
- **Validation**: If present, $schema determines dialect for processing
- **Note**: Allows schemas from different JSON Schema drafts
- **Proposed Rule ID**: `OAS31.SCHEMA.DOLLAR_SCHEMA_VALID`

#### 8.2 $schema MUST Be Used If Present
- **Requirement**: "if present MUST be used to determine which dialect should be used when processing the schema"
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#schema-dialects
- **Validation**: Tooling must respect the $schema keyword value
- **Proposed Rule ID**: `OAS31.SCHEMA.DOLLAR_SCHEMA_HONORED`

#### 8.3 Tooling MUST Support OAS Dialect
- **Requirement**: "Tooling MUST support the OAS dialect schema id"
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#schema-dialects
- **Validation**: OAS 3.1 validators must support the OAS base dialect
- **Note**: Dialect ID: https://spec.openapis.org/oas/3.1/dialect/base
- **Proposed Rule ID**: N/A (validator capability requirement)

#### 8.4 Tooling MAY Support Other Dialects
- **Requirement**: "and MAY support additional values of `$schema`"
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#schema-dialects
- **Validation**: Tooling option to support other JSON Schema drafts
- **Note**: Optional capability beyond OAS dialect
- **Proposed Rule ID**: N/A (optional feature)

#### 8.5 Default Dialect from jsonSchemaDialect
- **Requirement**: "If this default is not set, then the OAS dialect schema id MUST be used for these Schema Objects"
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#schema-dialects
- **Validation**: If OpenAPI object doesn't set jsonSchemaDialect, use OAS dialect
- **Note**: Default is OAS dialect unless overridden
- **Proposed Rule ID**: `OAS31.SCHEMA.DEFAULT_DIALECT_OAS`

#### 8.6 Schema $schema Overrides Default
- **Requirement**: "The value of `$schema` within a Schema Object always overrides any default"
- **Level**: MUST (precedence)
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#schema-dialects
- **Validation**: Schema-specific $schema takes precedence over document-level default
- **Note**: Per-schema override of jsonSchemaDialect
- **Proposed Rule ID**: `OAS31.SCHEMA.DOLLAR_SCHEMA_OVERRIDES`

#### 8.7 External Schema Resources Follow JSON Schema Rules
- **Requirement**: "When a Schema Object is referenced from an external resource which is not an OAS document (e.g. a bare JSON Schema resource), then the value of the `$schema` keyword for schemas within that resource MUST follow JSON Schema rules"
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#schema-dialects
- **Validation**: External non-OAS schemas follow JSON Schema spec for $schema
- **Note**: External JSON Schema files use their own $schema rules
- **Proposed Rule ID**: `OAS31.SCHEMA.EXTERNAL_DIALECT_RULES`

### 9. Discriminator Object Requirements (Section 4.8.25)

#### 9.1 Property Name Required
- **Requirement**: "The name of the property in the payload that will hold the discriminator value"
- **Level**: REQUIRED
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#discriminator-object
- **Validation**: Discriminator must have propertyName field
- **Proposed Rule ID**: `OAS31.DISCRIMINATOR.MISSING_PROPERTY_NAME`

#### 9.2 Inline Schemas Not Considered
- **Requirement**: "When using the discriminator, _inline_ schemas will not be considered"
- **Level**: MUST NOT
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#discriminator-object
- **Validation**: Discriminator cannot reference inline schemas
- **Note**: Only named schemas in components/schemas can be discriminator targets
- **Proposed Rule ID**: `OAS31.DISCRIMINATOR.INLINE_TARGET`

#### 9.3 Discriminator Legal Only With Composition Keywords
- **Requirement**: "The discriminator object is legal only when using one of the composite keywords `oneOf`, `anyOf`, `allOf`"
- **Level**: MUST (constraint)
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#discriminator-object
- **Validation**: Discriminator should only be used with oneOf/anyOf/allOf
- **Proposed Rule ID**: `OAS31.DISCRIMINATOR.REQUIRES_COMPOSITION`

#### 9.4 Discriminator Property Must Be Present
- **Requirement**: "The expectation now is that a property with name `petType` __MUST__ be present in the response payload"
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#discriminator-object
- **Validation**: The discriminator property must exist in the payload
- **Note**: Required for polymorphism to work
- **Proposed Rule ID**: `OAS31.DISCRIMINATOR.PROPERTY_MUST_EXIST`

#### 9.5 Mapping Keys MUST Be Strings
- **Requirement**: "Mapping keys _MUST_ be string values"
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#discriminator-object
- **Validation**: Discriminator mapping keys must be strings
- **Proposed Rule ID**: `OAS31.DISCRIMINATOR.MAPPING_KEYS_STRING`

#### 9.6 Unmatched Discriminator Value SHOULD Fail Validation
- **Requirement**: "If the discriminator _value_ does not match an implicit or explicit mapping, no schema can be determined and validation _SHOULD_ fail"
- **Level**: SHOULD
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#discriminator-object
- **Validation**: Discriminator value that doesn't map to a schema should cause validation failure
- **Proposed Rule ID**: `OAS31.DISCRIMINATOR.UNMAPPED_VALUE`

#### 9.7 All Possible Schemas MUST Be Listed
- **Requirement**: "In both the `oneOf` and `anyOf` use cases, all possible schemas _MUST_ be listed explicitly"
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#discriminator-object
- **Validation**: All schemas in the composition must be listed
- **Note**: Ensures discriminator can map to all valid schemas
- **Proposed Rule ID**: `OAS31.DISCRIMINATOR.ALL_SCHEMAS_LISTED`

### 10. JSON Schema Dialect Dependencies

The following requirements are delegated to JSON Schema Draft 2020-12:
- All JSON Schema Core keywords ($id, $ref, $defs, etc.)
- All JSON Schema Validation keywords (type, properties, required, etc.)
- All JSON Schema vocabulary behaviors
- Format validation (see OAS extensions in Section 4.4)

**Note**: While JSON Schemas are referenced in the spec, the normative source is the **OpenAPI Specification text itself**, not the JSON Schema documents. The JSON Schema references are informational.

### 11. Related Media Type Requirements (Section 4.8.14)

#### 11.1 contentMediaType SHALL Be Ignored in Media Type Object
- **Requirement**: "However, when the media type is already specified by the Media Type Object's key, or by the `contentType` field of an Encoding Object, the `contentMediaType` keyword SHALL be ignored if present"
- **Level**: SHALL
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#media-type-object
- **Validation**: contentMediaType is ignored when media type is already specified
- **Note**: Prevents conflicts between OAS and JSON Schema media type specifications
- **Proposed Rule ID**: `OAS31.SCHEMA.CONTENT_MEDIATYPE_IGNORED`

#### 11.2 Binary Content MAY Omit Schema
- **Requirement**: "Content transferred in binary (octet-stream) MAY omit `schema`"
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#media-type-object
- **Validation**: Binary content types (image/png, application/octet-stream) can have empty schema
- **Proposed Rule ID**: `OAS31.MEDIA.BINARY_OMIT_SCHEMA`

#### 11.3 Multipart REQUIRES Schema
- **Requirement**: "To upload multiple files, a `multipart` media type _MUST_ be used" and "a `schema` is _REQUIRED_ to define the input parameters to the operation when using `multipart` content"
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#media-type-object
- **Validation**: multipart/form-data must have a schema
- **Proposed Rule ID**: `OAS31.MEDIA.MULTIPART_REQUIRES_SCHEMA`

## Summary Table

| Rule | Level | Testable | Status |
|------|-------|----------|--------|
| Description supports CommonMark | MAY | Yes | New rule needed |
| Format OAS extensions | MAY | Yes | New rule needed |
| XML field on root schema | MAY | Yes | New rule needed |
| Example field deprecated | NOT RECOMMENDED | Yes | New rule needed |
| Discriminator property required | MUST | Yes | New rule needed |
| Inline schemas in polymorphism | CANNOT | Yes | New rule needed |
| $schema keyword valid | MAY | Yes | New rule needed |
| $schema must be honored | MUST | No | Validator behavior |
| Tooling must support OAS dialect | MUST | No | Validator capability |
| Default dialect is OAS | MUST | No | Validator behavior |
| $schema overrides default | MUST | Yes | New rule needed |
| External schemas follow JSON Schema rules | MUST | No | External validation |
| Discriminator propertyName required | REQUIRED | Yes | New rule needed |
| Inline schemas not considered | MUST NOT | Yes | New rule needed |
| Discriminator requires composition | MUST | Yes | New rule needed |
| Discriminator property must exist | MUST | Yes | New rule needed |
| Mapping keys must be strings | MUST | Yes | New rule needed |
| Unmatched discriminator value | SHOULD | Yes | New rule needed |
| All schemas must be listed | MUST | Yes | New rule needed |
| contentMediaType ignored | SHALL | Yes | New rule needed |
| Binary may omit schema | MAY | Yes | New rule needed |
| Multipart requires schema | MUST | Yes | New rule needed |

## Proposed New Rules

```yaml
# Schema structure and dialect rules
- id: OAS31.SCHEMA.DOLLAR_SCHEMA_VALID
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#schema-dialects"
  description: "Schema $schema keyword must be a valid URI identifying a JSON Schema dialect"
  status: proposed

- id: OAS31.SCHEMA.DOLLAR_SCHEMA_OVERRIDES
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#schema-dialects"
  description: "Schema $schema value must override the document-level jsonSchemaDialect default"
  status: proposed

- id: OAS31.SCHEMA.DEFAULT_DIALECT_OAS
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#schema-dialects"
  description: "Schemas without $schema must use the OAS dialect (or jsonSchemaDialect default)"
  status: proposed

- id: OAS31.SCHEMA.DEPRECATED_EXAMPLE
  oas_version: "3.1"
  level: NOT RECOMMENDED
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#schema-object"
  description: "Schema example property is deprecated; use JSON Schema examples keyword instead"
  status: proposed

- id: OAS31.SCHEMA.XML_ON_ROOT
  oas_version: "3.1"
  level: MAY
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#schema-object"
  description: "Schema xml field should only be used on property schemas, not root schemas"
  status: proposed

# Discriminator rules
- id: OAS31.SCHEMA.DISCRIMINATOR_PROPERTY_REQUIRED
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#schema-object-composition"
  description: "When discriminator is used, the property it references must be in the required array"
  status: proposed

- id: OAS31.SCHEMA.INLINE_DISCRIMINATOR_TARGET
  oas_version: "3.1"
  level: CANNOT
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#schema-object-composition"
  description: "Inline schemas cannot be used as discriminator targets in polymorphism"
  status: proposed

- id: OAS31.DISCRIMINATOR.MISSING_PROPERTY_NAME
  oas_version: "3.1"
  level: REQUIRED
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#discriminator-object"
  description: "Discriminator object must contain a propertyName field"
  status: proposed

- id: OAS31.DISCRIMINATOR.REQUIRES_COMPOSITION
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#discriminator-object"
  description: "Discriminator object should only be used with oneOf, anyOf, or allOf composition keywords"
  status: proposed

- id: OAS31.DISCRIMINATOR.UNMAPPED_VALUE
  oas_version: "3.1"
  level: SHOULD
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#discriminator-object"
  description: "Discriminator value that does not match any mapping should cause validation to fail"
  status: proposed

- id: OAS31.DISCRIMINATOR.ALL_SCHEMAS_LISTED
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#discriminator-object"
  description: "All possible schemas in oneOf/anyOf must be explicitly listed for discriminator"
  status: proposed

# Media type related schema rules
- id: OAS31.SCHEMA.CONTENT_MEDIATYPE_IGNORED
  oas_version: "3.1"
  level: SHALL
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#media-type-object"
  description: "Schema contentMediaType keyword shall be ignored when media type is already specified"
  status: proposed

- id: OAS31.MEDIA.MULTIPART_REQUIRES_SCHEMA
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#media-type-object"
  description: "Multipart form-data media type must have a schema defined"
  status: proposed
```

## Test Cases Needed

### PASS cases:
1. Schema with valid $schema keyword pointing to OAS dialect
2. Schema with $schema overriding jsonSchemaDialect default
3. Schema without $schema using default OAS dialect
4. Discriminator with property in required array
5. Discriminator used with oneOf/anyOf/allOf
6. Discriminator mapping with all schemas listed
7. Binary content (image/png) with empty schema object
8. Multipart content with schema defined
9. Schema using JSON Schema examples keyword (not deprecated example)
10. Schema with xml field on property schema

### FAIL cases:
1. Discriminator without propertyName field
2. Discriminator property not in required array
3. Discriminator used without oneOf/anyOf/allOf
4. Inline schema used as discriminator target
5. Discriminator value that doesn't map to any schema
6. Multipart content without schema
7. Schema using deprecated example property (warning)

### WARN cases:
1. Schema with xml field on root schema
2. Schema with deprecated example property (suggest examples keyword)
3. Discriminator with unmapped value
4. Schema with contentMediaType when media type already specified

## Notes for Implementation

### Schema Dialect Resolution
1. Check if Schema Object has $schema keyword
2. If yes, use that dialect (overrides everything)
3. If no, check OpenAPI object's jsonSchemaDialect field
4. If neither, default to OAS dialect: https://spec.openapis.org/oas/3.1/dialect/base

### Discriminator Validation Flow
1. Verify discriminator object has propertyName
2. Verify propertyName is in the schema's required array
3. Verify discriminator is used with oneOf/anyOf/allOf
4. Verify all schemas in composition are named (in components/schemas)
5. Verify discriminator mapping keys are strings
6. Verify all discriminator values map to valid schemas

### Polymorphism Constraints
- Inline schemas (not in components/schemas) cannot be discriminator targets
- Discriminator property must be required in the schema
- All possible schemas must be explicitly listed in composition
- Discriminator mapping is optional but provides explicit schema names

### XML Schema Handling
- xml field is only meaningful on property schemas
- Warn if xml is used on root schema (has no effect)
- XML Object section (4.8.26) defines xml field structure

### Format Handling
- OAS extends JSON Schema formats: int32, int64, float, double, password
- See Section 4.4 Data Types for OAS-specific format definitions
- Format is an optional annotation in JSON Schema

### External Schema References
- External JSON Schema files ($ref to .json or .yaml) follow JSON Schema rules
- Their $schema keyword must follow JSON Schema specification
- OAS dialect only applies to schemas within OAS documents

## Related Sections

- **Data Types** (Section 4.4): Defines OAS-specific type formats
- **Relative References in URIs** (Section 4.6): Schema $ref resolution rules
- **Media Type Object** (Section 4.8.14): Schema usage in request/response bodies
- **Discriminator Object** (Section 4.8.25): Polymorphism support
- **XML Object** (Section 4.8.26): XML serialization metadata
- **JSON Schema Draft 2020-12**: Normative reference for schema keywords
- **RFC 3986**: URI Generic Syntax (for $schema URIs)

## External Dependencies

The following external specifications are normative references for the Schema Object:
- [JSON Schema Core 2020-12](https://datatracker.ietf.org/doc/html/draft-bhutton-json-schema-01)
- [JSON Schema Validation 2020-12](https://datatracker.ietf.org/doc/html/draft-bhutton-json-schema-validation-01)

**Important**: These are referenced for informational purposes. The normative requirements for OAS are in the OpenAPI Specification text itself.
