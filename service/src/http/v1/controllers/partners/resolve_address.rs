use loco_rs::app::AppContext;
use zerpto_core::http::problem::Problem;

use super::address_problem::address_problem;
use crate::{
    grpc::regions,
    models::address::{Address, AddressInput},
};

/// Has reference-data check the address, when the body has one. Call it
/// outside any database transaction.
pub(super) async fn resolve_address(
    ctx: &AppContext,
    input: Option<AddressInput>,
) -> Result<Option<Address>, Problem> {
    let Some(input) = input else {
        return Ok(None);
    };
    regions::resolve(ctx, input)
        .await?
        .map(Some)
        .map_err(|err| address_problem(&err))
}
