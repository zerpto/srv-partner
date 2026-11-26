use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

use super::count_open_at::count_open_at;
use crate::{models::business_partners::PartnerKind, settings::Settings};

/// How many invoices (customer) or bills (vendor) are open against the partner,
/// asked of the invoicing service named by `INVOICING_GRPC_URL`.
///
/// `Ok(None)` when no address is configured and the check was skipped.
///
/// # Errors
///
/// `503 invoicing_unavailable` when invoicing is configured and cannot answer:
/// the caller must not archive then (fail closed).
pub async fn count_open(
    ctx: &AppContext,
    kind: PartnerKind,
    tenant_id: Uuid,
    partner_id: Uuid,
) -> Result<Option<u32>, Problem> {
    let url = Settings::load(ctx)?.invoicing_url;
    count_open_at(&url, kind, tenant_id, partner_id).await
}
