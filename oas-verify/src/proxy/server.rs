//! HTTP proxy server for OpenAPI validation
//!
//! Provides forward and reverse proxy capabilities with real-time
//! request/response validation against OpenAPI specifications.

use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper::body::Incoming;
use hyper_util::rt::TokioIo;
use http_body_util::Full;
use hyper::body::Bytes;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;

use crate::proxy::ProxyConfig;

/// Validation proxy server
///
/// Implements HTTP/HTTPS proxy with request/response validation.
/// Supports both forward proxy (explicit configuration) and reverse proxy modes.
#[derive(Debug, Clone)]
pub struct ProxyServer {
    config: Arc<ProxyConfig>,
}

impl ProxyServer {
    /// Create a new proxy server with the given configuration
    pub fn new(config: ProxyConfig) -> Self {
        Self {
            config: Arc::new(config),
        }
    }

    /// Start the proxy server
    ///
    /// Binds to the configured address and begins accepting connections.
    /// This is an async function that runs until the server is stopped.
    pub async fn run(&self) -> Result<(), Box<dyn std::error::Error>> {
        let addr: SocketAddr = self.config.bind_addr.parse()?;
        let listener = TcpListener::bind(addr).await?;

        println!("Proxy server listening on {}", addr);

        loop {
            let (stream, _) = listener.accept().await?;
            let io = TokioIo::new(stream);

            let _config = self.config.clone();

            tokio::task::spawn(async move {
                // TODO: Implement actual proxy logic in task 15B
                let service = service_fn(|_req: Request<Incoming>| {
                    async move {
                        // Placeholder: return 501 Not Implemented
                        Ok::<_, hyper::Error>(Response::new(Full::new(Bytes::from(
                            "Proxy validation not yet implemented",
                        ))))
                    }
                });

                if let Err(err) = http1::Builder::new()
                    .serve_connection(io, service)
                    .await
                {
                    eprintln!("Error serving connection: {:?}", err);
                }
            });
        }
    }
}
