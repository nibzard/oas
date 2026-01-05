# Request Body Without Content - FAIL Test

## Purpose
Validates that a Request Body Object MUST contain a `content` field. This test verifies the validator correctly identifies when a Request Body Object is missing this required field.

## Specification Reference
OpenAPI Specification 3.1.0, Section 4.8.13 - Request Body Object:

> The Request Body Object **MUST** contain either a `content` field or a (deprecated) `schema` field.

For OAS 3.1, the `content` field is the required mechanism for describing request body payload. The `schema` field was deprecated in 3.1.

## Test Case Description
This test provides a minimal OAS 3.1 document with:
- A path `/users` with a POST operation
- A `requestBody` object that includes a `description` field
- **Missing** the required `content` field

The Request Body Object exists but is incomplete, lacking the mandatory `content` map.

## Expected Behavior
The validator MUST:
1. Detect that the Request Body Object at `/paths/~1users/post/requestBody` lacks a `content` field
2. Report a FAIL outcome
3. Return error with code `OAS31.REQUESTBODY.CONTENT_REQUIRED`
4. Indicate ERROR severity (this is a structural requirement violation)

## Why This Is a Failure
The `content` field is REQUIRED in the Request Body Object for OAS 3.1. Without it:
- The request body payload format cannot be described
- Media type negotiation cannot be defined
- Schema validation for the request body cannot be specified
- The API contract is incomplete and unusable

This differs from a missing Request Body Object entirely (which is valid - no body expected). Here the object exists but is incomplete.
