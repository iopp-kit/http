//! Shared outbound HTTP transport primitives.

mod auth;
mod circuit;
mod client;
mod direction;
mod errors;
mod gates;
mod hooks;
mod idempotency;
pub mod pagination;
mod rate_limit;
mod retry;
mod route_interval;
mod settings;

pub use auth::{BearerTokenAuth, SingleFlightRefresh};
pub use circuit::{CircuitPhase, CircuitState};
pub use client::{build_async_client, build_blocking_client, redact_headers, HttpClient};
pub use direction::TransferDirection;
pub use errors::{
    classify_response, refused_before_send_error, IntegrationError, IntegrationErrorKind,
    WriteRefusedError,
};
pub use gates::{host_or_disabled_write_gate, CallableWriteGate};
pub use hooks::{BodySubstringRateLimitClassifier, ResponseClassifier};
pub use idempotency::make_idempotency_key;
pub use pagination::{
    CursorPaginator, LinkHeaderPaginator, OffsetPaginator, PageTokenPaginator, PaginatedListConfig,
    PaginationStrategy,
};
pub use rate_limit::{
    local_rate_limited_error, provider_rate_limited_error, RateLimitBucket,
};
pub use retry::{evaluate_retry, parse_retry_after, RetryDecision, RetryPolicy, run_with_retry};
pub use route_interval::RouteIntervalLimiter;
pub use settings::{BaseIntegrationSettings, RetryPolicySettings, TransportSettings, TrustStore};