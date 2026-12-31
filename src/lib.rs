//! HTTP session protocol kit.

pub mod client;
pub mod pagination;
pub mod transport;

pub use client::{
    build_async_client, build_blocking_client, redact_headers, AsyncHttpClient, BearerTokenAuth,
    HttpClient, RefreshableAuth, SingleFlightRefresh,
};
pub use transport::{
    classify_response, make_idempotency_key, CallableWriteGate, CircuitPhase, CircuitState,
    evaluate_retry, host_or_disabled_write_gate, IntegrationError,
    IntegrationErrorKind, local_rate_limited_error, parse_retry_after, provider_rate_limited_error,
    refused_before_send_error, RetryDecision, RetryPolicy, run_with_retry, RateLimitBucket,
    RouteIntervalLimiter, TransferDirection, TransportSettings, TrustStore, WriteRefusedError,
    BaseIntegrationSettings, RetryPolicySettings, BodySubstringRateLimitClassifier,
    ResponseClassifier,
};
pub use pagination::{
    CursorPaginator, LinkHeaderPaginator, OffsetPaginator, PageTokenPaginator, PaginatedListConfig,
    PaginationStrategy,
};