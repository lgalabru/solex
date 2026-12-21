//! Types for Solex release channels.
//!
//! This crate is the integration point for other tools. It has three layers:
//!
//! - [`Channels`]: the embeddable config section (`default_channel` plus a map
//!   of channels). This is what a framework manifest carries under a `solex`
//!   key, and it owns all resolution logic (tag sets, `includes`, which channel
//!   a build targets).
//! - [`Manifest`]: the standalone `Solex.yaml` / `Solex.toml` file, which is a
//!   [`Channels`] section plus `name` and `program_path`.
//! - [`load`] / [`discover`]: read either form from disk, sniffing the format
//!   by extension and accepting any YAML or TOML document that has a top-level
//!   `solex` key.
//!
//! The `spec` feature adds [`spec`], the grammar of `#[channel(...)]`, shared by
//! the proc macros and by `solex features`.
//!
//! No Solana dependencies live here, so the crate is cheap to pull into a CLI.

mod channels;
mod manifest;
#[cfg(feature = "spec")]
pub mod spec;

pub use channels::{
    Channel, Channels, ClusterOverride, Clusters, EDGENET_URL, Feature, Resolved, cluster_name,
    is_valid_channel_name, solana_url,
};
pub use manifest::{
    BuildConfig, CHANNEL_ENV, CLUSTER_ENV, FEATURES_ENV, Format, HOST_FILES, Loaded, MANIFEST_ENV,
    MANIFEST_FILES, METADATA_SEED_MAX, Manifest, MetadataConfig, SECTION_KEY, Source, discover,
    find, load, parse, to_string,
};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("no Solex configuration found (searched upward from {})\n  Looked for {} or a `{SECTION_KEY}` section in Anchor.toml / Quasar.toml", .0.display(), MANIFEST_FILES.join(", "))]
    NotFound(std::path::PathBuf),
    #[error("failed to read {}: {source}", path.display())]
    Io {
        path: std::path::PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("invalid {}: {message}", path.display())]
    Parse {
        path: std::path::PathBuf,
        message: String,
    },
    #[error("{} has no `{SECTION_KEY}` section", .0.display())]
    MissingSection(std::path::PathBuf),
    #[error("unsupported manifest format for {} (expected .toml, .yaml or .yml)", .0.display())]
    UnsupportedFormat(std::path::PathBuf),
    #[error("the `{feature}` feature of solex-types is required to read {}", path.display())]
    FormatDisabled {
        feature: &'static str,
        path: std::path::PathBuf,
    },
    #[error("unknown channel `{name}`; defined channels: {}", defined.join(", "))]
    UnknownChannel { name: String, defined: Vec<String> },
    #[error("channel `{channel}` includes unknown channel `{included}`")]
    UnknownInclude { channel: String, included: String },
    #[error("channel include cycle: {}", path.join(" -> "))]
    IncludeCycle { path: Vec<String> },
    #[error("no channels defined; add at least one entry under `channels`")]
    NoChannels,
    #[error(
        "no channel selected; set {CHANNEL_ENV}, pass --channel, or set `default_channel` \
         (channels: {})",
        defined.join(", ")
    )]
    NoDefault { defined: Vec<String> },
    #[error("channel `{0}` has no `program_id`")]
    MissingProgramId(String),
    #[error("cluster `{cluster}` is not declared for this channel (declared: {})", declared.join(", "))]
    UnknownCluster {
        cluster: String,
        declared: Vec<String>,
    },
    #[error(
        "channel `{channel}` has per-cluster overrides for {}; pass --cluster or set {CLUSTER_ENV} to \
         pick which one to build",
        declared.join(", ")
    )]
    ClusterRequired {
        channel: String,
        declared: Vec<String>,
    },
    #[error(
        "channel `{channel}`: `{key}` is neither a channel field nor one of its clusters ({}); \
         per-cluster overrides are written as [channels.{channel}.<cluster>]",
        if declared.is_empty() { "none declared".to_string() } else { declared.join(", ") }
    )]
    UnknownOverride {
        channel: String,
        key: String,
        declared: Vec<String>,
    },
    #[error("invalid channel name `{0}`: use lowercase letters, digits, `-` or `_`")]
    InvalidChannelName(String),
    #[error("invalid feature name `{0}`: use lowercase letters, digits, `-` or `_`")]
    InvalidFeatureName(String),
    #[error("unknown feature `{name}`; features declared in the manifest: {}", if defined.is_empty() { "none".to_string() } else { defined.join(", ") })]
    UnknownFeature { name: String, defined: Vec<String> },
    #[error("feature `{feature}` refers to unknown channel `{channel}`")]
    FeatureUnknownChannel { feature: String, channel: String },
    #[error("[metadata.{seed}]: {reason}")]
    InvalidMetadata { seed: String, reason: String },
}
