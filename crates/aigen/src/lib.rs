//! Generative image back ends for PhotoCraft.
//!
//! A [`Model`] describes one image generator the user has set up: a **local** model run by a
//! ComfyUI server (the workflow is built here from the model's family and files, see [`comfy`]),
//! or a **cloud** model behind an API key (OpenAI and Gemini image APIs, see [`cloud`]).
//! [`generate`] turns a prompt and a size into encoded image bytes (PNG, JPEG or WebP), and
//! [`enhance`] has a cloud text model rewrite a prompt into a richer one.
//!
//! Everything that builds requests and reads responses is pure and tested without a network.
//! The network itself is a [`Transport`], which the app supplies ([`UreqTransport`] on desktop;
//! none in the browser, where generation reports that it is unavailable).
//!
//! Nothing here panics on a hostile response: every failure is an [`Error`] with a message the
//! user can act on.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

pub mod activity;
pub mod bg_removal;
pub mod cloud;
pub mod comfy;
pub mod detect;
pub mod enhance;
pub mod fill;
mod http;
pub mod launch;
pub mod layout;
mod live;
pub mod model;
pub mod nodes;
pub mod pricing;
mod run;
pub mod size;
pub mod split;
pub mod style;
pub mod upscale;
mod ws;

#[cfg(not(target_arch = "wasm32"))]
pub use http::UreqTransport;
pub use http::{MAX_RESPONSE_BYTES, Method, Part, Request, Response, Transport};
#[cfg(not(target_arch = "wasm32"))]
pub use launch::ComfyProcess;
pub use launch::{Launch, LocalServer, ServerState};
pub use enhance::{EnhanceSettings, TextProvider};
pub use fill::{FillMethod, FillQuality, FillSettings};
pub use layout::{LayoutFormat, Region, RegionKind, layout_prompt};
pub use model::{Family, LORA_STRENGTHS, DEFAULT_REFERENCES, Lora, MAX_LORAS, MAX_PRESETS, MAX_REFERENCES, Model, ModelPreset, PRESET_KEPT, PRESET_NAME_MAX, Provider, Settings, preferred_edit};
pub use style::{STYLES, Style, StyleGroup};
pub use run::{Animation, Control, Generated, Job, LoraUse, MAX_FRAME_MS, MAX_FRAMES, MIN_FRAME_MS, MIN_FRAMES, Source, comfy_models, generate, random_seed, source_size};

/// Why a generation failed.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum Error {
    /// The model's settings can't produce a request (missing file name, bad workflow JSON, …).
    #[error("{0}")]
    Config(String),
    /// The server could not be reached, or the connection failed.
    #[error("{0}")]
    Network(String),
    /// The server answered with an error.
    #[error("{0}")]
    Server(String),
    /// The answer was not what the API documents.
    #[error("{0}")]
    BadResponse(String),
    /// The user cancelled.
    #[error("cancelled")]
    Cancelled,
}

pub type Result<T> = std::result::Result<T, Error>;
