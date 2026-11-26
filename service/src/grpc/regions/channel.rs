use loco_rs::app::AppContext;
use tonic::transport::Channel;
use zerpto_core::{helpers, http::problem::Problem};

use super::unavailable::unavailable;
use crate::settings::Settings;

/// The lazily connected channel, kept in `ctx.shared_store`: one per app.
#[derive(Clone)]
struct ReferenceDataChannel(Channel);

pub(super) fn channel(ctx: &AppContext) -> Result<Channel, Problem> {
    if let Some(ReferenceDataChannel(channel)) = ctx.shared_store.get::<ReferenceDataChannel>() {
        return Ok(channel);
    }
    let url = Settings::load(ctx)?.reference_data_url;
    if url.trim().is_empty() {
        tracing::error!("REFERENCE_DATA_GRPC_URL is not set");
        return Err(unavailable());
    }
    let channel = helpers::channel(&url).map_err(|err| {
        tracing::error!(error = %err, "invalid reference-data gRPC url");
        unavailable()
    })?;
    ctx.shared_store
        .insert(ReferenceDataChannel(channel.clone()));
    Ok(channel)
}
