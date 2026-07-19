//! REST API Server for Gibraltar-Code
//!
//! Provides HTTP endpoints for inter-session communication
//! when running in server mode (Enterprise feature).

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use chrono::{DateTime, Utc};

use crate::license::LicenseTier;
use crate::session::Session;
use crate::message::Message;
use crate::task::Task;

/// API server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiConfig {
    pub host: String,
    pub port: u16,
    pub rate_limit: RateLimitConfig,
    pub auth_required: bool,
}

impl Default for ApiConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 8080,
            rate_limit: RateLimitConfig::default(),
            auth_required: true,
        }
    }
}

/// Rate limiting configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateLimitConfig {
    /// Requests per minute
    pub requests_per_minute: u32,
    /// Burst allowance
    pub burst_size: u32,
}

impl Default for RateLimitConfig {
    fn default() -> Self {
        Self {
            requests_per_minute: 60,
            burst_size: 10,
        }
    }
}

/// API key for authentication
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKey {
    pub key: String,
    pub created_at: DateTime<Utc>,
    pub last_used: Option<DateTime<Utc>>,
    pub permissions: Vec<String>,
    pub rate_limit_override: Option<u32>,
}

/// Rate limiter state
pub struct RateLimiter {
    /// Map of API key to request timestamps
    requests: RwLock<HashMap<String, Vec<DateTime<Utc>>>>,
    config: RateLimitConfig,
}

impl RateLimiter {
    pub fn new(config: RateLimitConfig) -> Self {
        Self {
            requests: RwLock::new(HashMap::new()),
            config,
        }
    }

    /// Check if request is allowed
    pub fn check(&self, api_key: &str) -> Result<bool, String> {
        let now = Utc::now();
        let window_start = now - chrono::Duration::seconds(60);

        let mut requests = self.requests.write().map_err(|e| e.to_string())?;
        let key_requests = requests.entry(api_key.to_string()).or_default();

        // Clean old requests
        key_requests.retain(|t| *t > window_start);

        if key_requests.len() >= self.config.requests_per_minute as usize {
            return Ok(false);
        }

        key_requests.push(now);
        Ok(true)
    }
}

/// Health check response
#[derive(Debug, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
    pub uptime_seconds: u64,
}

/// Readiness check response
#[derive(Debug, Serialize, Deserialize)]
pub struct ReadinessResponse {
    pub status: String,
    pub checks: ReadinessChecks,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ReadinessChecks {
    pub storage: String,
    pub git_remote: String,
    pub license: String,
}

/// API request for sending messages
#[derive(Debug, Serialize, Deserialize)]
pub struct SendMessageRequest {
    pub to: String,
    pub content: String,
    pub priority: Option<String>,
}

/// API response for sending messages
#[derive(Debug, Serialize, Deserialize)]
pub struct SendMessageResponse {
    pub id: String,
    pub status: String,
    pub timestamp: DateTime<Utc>,
}

/// API request for creating tasks
#[derive(Debug, Serialize, Deserialize)]
pub struct CreateTaskRequest {
    pub title: String,
    pub description: Option<String>,
    pub assign_to: String,
    pub priority: Option<String>,
    pub depends_on: Option<Vec<String>>,
}

/// API response for creating tasks
#[derive(Debug, Serialize, Deserialize)]
pub struct CreateTaskResponse {
    pub id: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

/// Error response
#[derive(Debug, Serialize, Deserialize)]
pub struct ErrorResponse {
    pub error: String,
    pub code: String,
    pub request_id: Option<String>,
}

/// Metrics in Prometheus format
#[derive(Debug, Default)]
pub struct Metrics {
    pub requests_total: HashMap<String, u64>,
    pub request_duration_seconds: Vec<f64>,
    pub active_sessions: u64,
    pub pending_messages: u64,
    pub error_count: u64,
}

impl Metrics {
    pub fn to_prometheus(&self) -> String {
        let mut output = String::new();

        // Request totals
        output.push_str("# HELP gibraltar-code_requests_total Total number of requests\n");
        output.push_str("# TYPE gibraltar-code_requests_total counter\n");
        for (endpoint, count) in &self.requests_total {
            output.push_str(&format!(
                "gibraltar-code_requests_total{{endpoint=\"{}\"}} {}\n",
                endpoint, count
            ));
        }

        // Active sessions
        output.push_str("# HELP gibraltar-code_active_sessions Number of active sessions\n");
        output.push_str("# TYPE gibraltar-code_active_sessions gauge\n");
        output.push_str(&format!("gibraltar-code_active_sessions {}\n", self.active_sessions));

        // Pending messages
        output.push_str("# HELP gibraltar-code_pending_messages Number of pending messages\n");
        output.push_str("# TYPE gibraltar-code_pending_messages gauge\n");
        output.push_str(&format!("gibraltar-code_pending_messages {}\n", self.pending_messages));

        // Error count
        output.push_str("# HELP gibraltar-code_errors_total Total number of errors\n");
        output.push_str("# TYPE gibraltar-code_errors_total counter\n");
        output.push_str(&format!("gibraltar-code_errors_total {}\n", self.error_count));

        output
    }
}

/// API server state
pub struct ApiState {
    pub config: ApiConfig,
    pub rate_limiter: RateLimiter,
    pub metrics: RwLock<Metrics>,
    pub start_time: DateTime<Utc>,
    pub license_tier: LicenseTier,
}

impl ApiState {
    pub fn new(config: ApiConfig, license_tier: LicenseTier) -> Self {
        Self {
            rate_limiter: RateLimiter::new(config.rate_limit.clone()),
            config,
            metrics: RwLock::new(Metrics::default()),
            start_time: Utc::now(),
            license_tier,
        }
    }

    pub fn uptime_seconds(&self) -> u64 {
        (Utc::now() - self.start_time).num_seconds() as u64
    }
}

/// Validate API key
pub fn validate_api_key(key: &str) -> Result<bool> {
    // API keys start with "cg-" prefix
    if !key.starts_with("cg-") {
        return Ok(false);
    }

    // Check minimum length
    if key.len() < 20 {
        return Ok(false);
    }

    Ok(true)
}

/// Generate request ID for tracing
pub fn generate_request_id() -> String {
    format!("req-{}", uuid::Uuid::new_v4().to_string()[..8].to_string())
}

/// Check if endpoint requires authentication
pub fn requires_auth(path: &str) -> bool {
    // Public endpoints that don't require auth
    let public_paths = ["/health", "/readiness", "/metrics", "/openapi.json"];
    !public_paths.contains(&path)
}

// Note: Actual HTTP server implementation would use axum, actix-web, or warp
// This module provides the data structures and logic for the API

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_api_key() {
        assert!(validate_api_key("cg-trial-abc123-xyz789-timestamp").unwrap());
        assert!(!validate_api_key("invalid-key").unwrap());
        assert!(!validate_api_key("cg-short").unwrap());
    }

    #[test]
    fn test_rate_limiter() {
        let config = RateLimitConfig {
            requests_per_minute: 5,
            burst_size: 2,
        };
        let limiter = RateLimiter::new(config);

        // First 5 requests should succeed
        for _ in 0..5 {
            assert!(limiter.check("test-key").unwrap());
        }

        // 6th request should fail
        assert!(!limiter.check("test-key").unwrap());
    }

    #[test]
    fn test_metrics_prometheus_format() {
        let mut metrics = Metrics::default();
        metrics.requests_total.insert("/v1/messages".to_string(), 100);
        metrics.active_sessions = 5;
        metrics.pending_messages = 10;
        metrics.error_count = 2;

        let output = metrics.to_prometheus();
        assert!(output.contains("gibraltar-code_requests_total"));
        assert!(output.contains("gibraltar-code_active_sessions 5"));
        assert!(output.contains("gibraltar-code_pending_messages 10"));
    }

    #[test]
    fn test_requires_auth() {
        assert!(!requires_auth("/health"));
        assert!(!requires_auth("/readiness"));
        assert!(!requires_auth("/metrics"));
        assert!(requires_auth("/v1/messages"));
        assert!(requires_auth("/v1/sessions"));
    }
}
