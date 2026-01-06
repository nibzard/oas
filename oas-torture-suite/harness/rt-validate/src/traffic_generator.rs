//! Traffic generator for load and stress testing
//!
//! Generates HTTP traffic for testing runtime validation features
//! under various load conditions.

use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::time::MissedTickBehavior;
use tracing::warn;

use crate::proxy_client::{ProxyClient, ProxyRequest};
use crate::{HarnessError, HarnessResult};

/// Traffic generator for load testing
pub struct TrafficGenerator {
    client: Arc<ProxyClient>,
    config: GeneratorConfig,
}

/// Configuration for traffic generation
#[derive(Debug, Clone)]
pub struct GeneratorConfig {
    /// Target requests per second
    pub target_rps: u64,
    /// Number of concurrent workers
    pub concurrent_workers: usize,
    /// Duration to run (None for indefinite)
    pub duration: Option<Duration>,
    /// Request scenarios to execute
    pub scenarios: Vec<Scenario>,
}

impl Default for GeneratorConfig {
    fn default() -> Self {
        Self {
            target_rps: 10,
            concurrent_workers: 1,
            duration: None,
            scenarios: Vec::new(),
        }
    }
}

/// A request scenario
#[derive(Debug, Clone)]
pub struct Scenario {
    pub name: String,
    pub weight: u32,
    pub requests: Vec<ProxyRequest>,
}

/// Statistics from traffic generation
#[derive(Debug, Clone)]
pub struct GenerationStats {
    pub total_sent: u64,
    pub total_success: u64,
    pub total_errors: u64,
    pub actual_rps: f64,
    pub avg_latency_ms: f64,
    pub p50_latency_ms: f64,
    pub p95_latency_ms: f64,
    pub p99_latency_ms: f64,
    pub duration_secs: f64,
}

/// Internal worker state
struct WorkerState {
    sent: u64,
    errors: u64,
    latencies: Vec<u64>,
}

impl TrafficGenerator {
    /// Create a new traffic generator
    pub fn new(client: Arc<ProxyClient>) -> Self {
        Self {
            client,
            config: GeneratorConfig::default(),
        }
    }

    /// Set configuration
    pub fn with_config(mut self, config: GeneratorConfig) -> Self {
        self.config = config;
        self
    }

    /// Add a scenario
    pub fn add_scenario(mut self, scenario: Scenario) -> Self {
        self.config.scenarios.push(scenario);
        self
    }

    /// Run the traffic generator
    pub async fn run(&self) -> HarnessResult<GenerationStats> {
        if self.config.scenarios.is_empty() {
            return Err(HarnessError::Generation("No scenarios defined".to_string()));
        }

        let start_time = Instant::now();
        let end_time = self.config.duration.map(|d| start_time + d);

        let state = Arc::new(tokio::sync::Mutex::new(WorkerState {
            sent: 0,
            errors: 0,
            latencies: Vec::new(),
        }));

        let mut workers = Vec::new();

        for _worker_id in 0..self.config.concurrent_workers {
            let client = self.client.clone();
            let scenarios = self.config.scenarios.clone();
            let target_rps = self.config.target_rps;
            let rps_per_worker = target_rps as f64 / self.config.concurrent_workers as f64;
            let state = state.clone();

            let handle = tokio::spawn(async move {
                let interval = Duration::from_secs_f64(1.0 / rps_per_worker);
                let mut ticker = tokio::time::interval(interval);
                ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);

                loop {
                    tokio::select! {
                        _ = ticker.tick() => {
                            if let Some(end) = end_time {
                                if Instant::now() >= end {
                                    break;
                                }
                            }

                            let scenario = Self::select_scenario(&scenarios);
                            if let Some(req) = Self::select_request(&scenario) {
                                let req_start = Instant::now();

                                match Self::send_request(&client, &req).await {
                                    Ok(_) => {
                                        let latency = req_start.elapsed().as_millis() as u64;
                                        let mut s = state.lock().await;
                                        s.sent += 1;
                                        s.latencies.push(latency);
                                    }
                                    Err(e) => {
                                        warn!("Request failed: {}", e);
                                        let mut s = state.lock().await;
                                        s.sent += 1;
                                        s.errors += 1;
                                    }
                                }
                            }
                        }
                    }
                }
            });

            workers.push(handle);
        }

        // Wait for all workers to complete
        for worker in workers {
            worker.await.map_err(|e| {
                HarnessError::Generation(format!("Worker failed: {}", e))
            })?;
        }

        let total_duration = start_time.elapsed();
        let final_state = state.lock().await;

        Ok(self.calculate_stats(
            &final_state,
            total_duration,
        ))
    }

    /// Select a scenario based on weights
    fn select_scenario(scenarios: &[Scenario]) -> Scenario {
        let total_weight: u32 = scenarios.iter().map(|s| s.weight).sum();
        let mut rng = rand::random::<u32>() % total_weight;

        for scenario in scenarios {
            if rng < scenario.weight {
                return scenario.clone();
            }
            rng -= scenario.weight;
        }

        scenarios.first().unwrap().clone()
    }

    /// Select a request from a scenario
    fn select_request(scenario: &Scenario) -> Option<ProxyRequest> {
        if scenario.requests.is_empty() {
            return None;
        }
        let idx = rand::random::<usize>() % scenario.requests.len();
        scenario.requests.get(idx).cloned()
    }

    /// Send a single request
    async fn send_request(
        client: &ProxyClient,
        req: &ProxyRequest,
    ) -> HarnessResult<()> {
        client.send_request(req.clone()).await?;
        Ok(())
    }

    /// Calculate statistics from worker state
    fn calculate_stats(&self, state: &WorkerState, duration: Duration) -> GenerationStats {
        let total_sent = state.sent;
        let total_errors = state.errors;
        let total_success = total_sent - total_errors;

        let duration_secs = duration.as_secs_f64();
        let actual_rps = if duration_secs > 0.0 {
            total_sent as f64 / duration_secs
        } else {
            0.0
        };

        let mut sorted_latencies = state.latencies.clone();
        sorted_latencies.sort();

        let avg_latency_ms = if !sorted_latencies.is_empty() {
            sorted_latencies.iter().sum::<u64>() as f64 / sorted_latencies.len() as f64
        } else {
            0.0
        };

        let p50_latency_ms = Self::percentile(&sorted_latencies, 50);
        let p95_latency_ms = Self::percentile(&sorted_latencies, 95);
        let p99_latency_ms = Self::percentile(&sorted_latencies, 99);

        GenerationStats {
            total_sent,
            total_success,
            total_errors,
            actual_rps,
            avg_latency_ms,
            p50_latency_ms,
            p95_latency_ms,
            p99_latency_ms,
            duration_secs,
        }
    }

    /// Calculate percentile
    fn percentile(sorted: &[u64], p: u64) -> f64 {
        if sorted.is_empty() {
            return 0.0;
        }
        let idx = (p as f64 / 100.0 * sorted.len() as f64).floor() as usize;
        sorted.get(idx).copied().unwrap_or(0) as f64
    }
}

/// Builder for creating scenarios
pub struct ScenarioBuilder {
    scenario: Scenario,
}

impl ScenarioBuilder {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            scenario: Scenario {
                name: name.into(),
                weight: 1,
                requests: Vec::new(),
            },
        }
    }

    pub fn weight(mut self, weight: u32) -> Self {
        self.scenario.weight = weight;
        self
    }

    pub fn add_request(mut self, request: ProxyRequest) -> Self {
        self.scenario.requests.push(request);
        self
    }

    pub fn build(self) -> Scenario {
        self.scenario
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::Method;

    #[test]
    fn test_scenario_builder() {
        let scenario = ScenarioBuilder::new("test")
            .weight(10)
            .add_request(ProxyRequest {
                method: Method::GET,
                path: "/test".to_string(),
                query_params: None,
                headers: None,
                body: None,
            })
            .build();

        assert_eq!(scenario.name, "test");
        assert_eq!(scenario.weight, 10);
        assert_eq!(scenario.requests.len(), 1);
    }

    #[test]
    fn test_percentile_calculation() {
        let data = vec![10, 20, 30, 40, 50];
        assert_eq!(TrafficGenerator::percentile(&data, 50), 30.0);
    }
}
