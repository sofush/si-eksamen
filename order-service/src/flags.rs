use std::{
    env,
    sync::{
        Arc,
        atomic::{
            AtomicBool,
            Ordering,
        },
    },
};

use axum::{
    Json,
    extract::State,
};
use serde::{
    Deserialize,
    Serialize,
};
use utoipa::ToSchema;

use crate::App;

#[derive(Clone)]
pub struct FeatureFlags {
    outbox: Arc<AtomicBool>,
    skip_events: Arc<AtomicBool>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema)]
pub struct FeatureFlagSnapshot {
    /// Write OrderPlaced events to the transactional outbox database table.
    pub outbox: bool,
    /// Intentionally skip event publishing to the message queue.
    pub skip_events: bool,
}

#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct UpdateFeatureFlags {
    pub outbox: Option<bool>,
    pub skip_events: Option<bool>,
}

impl FeatureFlags {
    pub fn from_env() -> Self {
        let outbox = env_flag("OUTBOX_ENABLED", false);
        let skip_events = env_flag("SKIP_EVENTS", false);
        Self::new(outbox, skip_events)
    }

    pub fn new(outbox: bool, skip_events: bool) -> Self {
        Self {
            outbox: Arc::new(AtomicBool::new(outbox)),
            skip_events: Arc::new(AtomicBool::new(skip_events)),
        }
    }

    pub fn outbox_enabled(&self) -> bool {
        self.outbox.load(Ordering::SeqCst)
    }

    pub fn skip_events(&self) -> bool {
        self.skip_events.load(Ordering::SeqCst)
    }

    pub fn snapshot(&self) -> FeatureFlagSnapshot {
        FeatureFlagSnapshot {
            outbox: self.outbox_enabled(),
            skip_events: self.skip_events(),
        }
    }

    pub fn update(&self, update: UpdateFeatureFlags) -> FeatureFlagSnapshot {
        let before = self.snapshot();

        if let Some(outbox) = update.outbox {
            self.outbox.store(outbox, Ordering::SeqCst);
        }

        if let Some(skip_events) = update.skip_events {
            self.skip_events.store(skip_events, Ordering::SeqCst);
        }

        let after = self.snapshot();
        tracing::info!(?before, ?after, "runtime feature flags updated");

        after
    }
}

fn env_flag(name: &str, default: bool) -> bool {
    match env::var(name) {
        Ok(value) => match value.to_ascii_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => true,
            "0" | "false" | "no" | "off" => false,
            _ => {
                tracing::warn!(
                    variable = name,
                    value,
                    default,
                    "invalid boolean value for feature flag, using default"
                );
                default
            }
        },
        Err(_) => default,
    }
}

#[utoipa::path(
    get,
    path = "/api/features",
    tag = "features",
    responses(
        (
            status = 200,
            description = "Current runtime feature flags",
            body = FeatureFlagSnapshot
        ),
    ),
)]
pub async fn get_features(
    State(state): State<App>,
) -> Json<FeatureFlagSnapshot> {
    Json(state.features.snapshot())
}

#[utoipa::path(
    patch,
    path = "/api/features",
    tag = "features",
    request_body = UpdateFeatureFlags,
    responses(
        (
            status = 200,
            description = "Updated runtime feature flags",
            body = FeatureFlagSnapshot
        ),
    ),
)]
pub async fn update_features(
    State(state): State<App>,
    Json(update): Json<UpdateFeatureFlags>,
) -> Json<FeatureFlagSnapshot> {
    Json(state.features.update(update))
}
