//! Theseus app analytics interface
use std::time::Instant;

pub use modrinth_app_analytics_sdk::types::event::{
    AppEventType, InstanceInfo, MicrosoftSignInFailureReason,
    ModrinthSignInFailureReason,
};

/// Preserve the shared event API without collecting or sending events in Curserinth.
pub fn add_event(_source: &'static str, _event: AppEventType) {}

/// Milliseconds since `start`, for an event's `duration_ms`.
#[must_use]
pub fn elapsed_ms(start: Instant) -> u64 {
    u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX)
}
