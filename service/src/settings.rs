use loco_rs::prelude::*;
use serde::Deserialize;

/// This service's own part of the `settings:` block of `config/*.yaml`.
/// Shared parts (gRPC, events, storage) are
/// `zerpto_core::settings::CoreSettings`, read from the same block.
#[derive(Debug, Deserialize)]
pub struct Settings {
    /// The reference-data service's gRPC address (`REFERENCE_DATA_GRPC_URL`), asked to check an
    /// address.
    ///
    /// Empty means it is not configured, and an address cannot be checked (the request fails with
    /// `503`).
    #[serde(default)]
    pub reference_data_url: String,
    /// The invoicing service's gRPC address (`INVOICING_GRPC_URL`), asked whether a customer has
    /// open invoices or a vendor open bills before it is archived.
    ///
    /// Empty means invoicing does not serve `OpenDocuments` yet: the check is skipped (with a
    /// warning) and the partner is archived.
    #[serde(default)]
    pub invoicing_url: String,
}

impl Settings {
    /// # Errors
    ///
    /// When the `settings:` block is missing or malformed.
    pub fn load(ctx: &AppContext) -> Result<Self> {
        ctx.config.settings()
    }
}
