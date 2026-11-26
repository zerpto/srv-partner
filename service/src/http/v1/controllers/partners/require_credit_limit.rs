use loco_rs::app::AppContext;
use zerpto_core::http::{problem::Problem, session::CurrentSession};

/// Setting or changing a credit limit needs its own permission, beside the one
/// to manage the partner.
pub(super) async fn require_credit_limit(
    session: &CurrentSession,
    ctx: &AppContext,
) -> Result<(), Problem> {
    session
        .require_any(ctx, &["zerpto.partner.credit-limits.manage"])
        .await
}
