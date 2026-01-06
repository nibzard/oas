This test validates that Link Objects with proper server overrides and parameter passing pass validation. According to the OpenAPI 3.1.0 specification, a Link Object can contain optional fields like `server` (to override the base server), `parameters` (to map request/response data to parameters), and `requestBody`.

This tests valid parameter mapping using runtime expressions and server override functionality.
#links #server-override #parameters #validation #structural