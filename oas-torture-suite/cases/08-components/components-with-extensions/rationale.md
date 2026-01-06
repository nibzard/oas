This test validates that Component Objects with proper OpenAPI extensions pass validation. According to the OpenAPI 3.1.0 specification, fields beginning with `x-` are considered extensions and are allowed in any object that extends the base OpenAPI model.

This tests proper extension handling in components with various data types (strings, arrays, objects).
#components #extensions #validation