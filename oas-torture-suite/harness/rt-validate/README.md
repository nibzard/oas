# Runtime Validation Test Harness

Test infrastructure for runtime validation features in the OpenAPI Torture Suite.

## Overview

The runtime validation harness provides tools for testing runtime/dynamic validation capabilities including:

- **Undefined Operation Detection**: Detect API calls to operations not defined in the spec
- **Schema Drift Detection**: Detect when actual API behavior differs from the schema
- **Deprecated Usage Tracking**: Track usage of fields/operations marked as deprecated
- **Status Code Mismatch**: Detect response status codes not defined in the spec

## Components

### Mock Server (`mock_server.rs`)

A configurable HTTP server that simulates various API behaviors for testing.

```rust
use rt_validate_harness::MockServer;

let server = MockServer::new("127.0.0.1:0".parse().unwrap());
let running = server.start().await?;

println!("Server listening on {}", running.addr());
```

### Proxy Client (`proxy_client.rs`)

Client for sending requests through a validation proxy and capturing results.

```rust
use rt_validate_harness::ProxyClient;

let client = ProxyClient::new("http://localhost:8080".to_string())
    .with_openapi_spec(Path::new("openapi.yaml"))?;

let response = client.send_request(request).await?;
let report = client.get_validation_report().await?;
```

### Traffic Generator (`traffic_generator.rs`)

Generates HTTP traffic for load and stress testing.

```rust
use rt_validate_harness::{TrafficGenerator, ScenarioBuilder};
use rt_validate_harness::traffic_generator::{GeneratorConfig, Scenario};

let generator = TrafficGenerator::new(client)
    .with_config(GeneratorConfig {
        target_rps: 100,
        concurrent_workers: 4,
        ..Default::default()
    });

let stats = generator.run().await?;
println!("Sent {} requests at {:.2} rps", stats.total_sent, stats.actual_rps);
```

### Test Scenarios (`scenarios.rs`)

Predefined test scenarios for runtime validation rules.

```rust
use rt_validate_harness::Scenarios;

let scenarios = Scenarios::all();
for scenario in scenarios {
    println!("Testing: {}", scenario.name);
    // Execute scenario and verify outcome
}
```

## Usage

### Running a Single Scenario

```rust
use rt_validate_harness::{ProxyClient, Scenarios};
use rt_validate_harness::proxy_client::ProxyRequest;

let scenario = Scenarios::undefined_operation();
let client = ProxyClient::new("http://localhost:8080".to_string());

for req in scenario.requests {
    let response = client.send_request(req).await?;
    // Verify expected outcome
}
```

### Load Testing

```rust
use rt_validate_harness::{TrafficGenerator, ScenarioBuilder};
use rt_validate_harness::traffic_generator::GeneratorConfig;

let scenario = ScenarioBuilder::new("load-test")
    .weight(10)
    .add_request(/* ... */)
    .build();

let generator = TrafficGenerator::new(client)
    .with_config(GeneratorConfig {
        target_rps: 1000,
        concurrent_workers: 10,
        duration: Some(Duration::from_secs(60)),
        scenarios: vec![scenario],
    });

let stats = generator.run().await?;
```

## Running Tests

```bash
cd harness/rt-validate
cargo test
```

## Integration with Torture Suite

This harness is designed to work with the OAS31.RUNTIME.* rule family:

- `OAS31.RUNTIME.UNDEFINED_OPERATION`
- `OAS31.RUNTIME.SCHEMA_DRIFT`
- `OAS31.RUNTIME.DEPRECATED_USAGE`
- `OAS31.RUNTIME.STATUS_CODE_MISMATCH`

Each scenario validates a specific runtime detection rule and can be integrated into the main Torture Suite test runner.

## License

Apache-2.0
