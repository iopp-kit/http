//! HTTP session transport kit.

pub mod transport;

pub use transport::{
    classify_response, make_idempotency_key, IntegrationError, IntegrationErrorKind,
    RetryPolicy, TransferDirection, TransportSettings, TrustStore,
};