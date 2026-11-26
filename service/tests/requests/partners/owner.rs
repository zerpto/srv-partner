use loco_rs::app::AppContext;
use uuid::Uuid;

use crate::requests::support::{token_for, AuthorizationStub, InvoicingStub, RegionsStub};

/// A signed-in user of a fresh tenant holding every partner permission, while
/// the stand-ins for IAM, reference-data and (unless left out) invoicing are
/// alive.
pub struct Owner {
    pub token: String,
    _authorization: AuthorizationStub,
    _regions: RegionsStub,
    _invoicing: Option<InvoicingStub>,
}

impl Owner {
    /// Invoicing answers that nothing is open.
    pub fn sign_in(ctx: &AppContext) -> Self {
        Self::start(ctx, Some(0))
    }

    /// Invoicing answers that `open` documents are open against every partner.
    pub fn with_open_documents(ctx: &AppContext, open: u32) -> Self {
        Self::start(ctx, Some(open))
    }

    /// Nothing listens where invoicing is configured.
    pub fn without_invoicing(ctx: &AppContext) -> Self {
        Self::start(ctx, None)
    }

    fn start(ctx: &AppContext, open: Option<u32>) -> Self {
        let (user, tenant) = (Uuid::now_v7(), Uuid::now_v7());
        let authorization = AuthorizationStub::start(&[(
            user,
            &[
                "zerpto.partner.customers.read",
                "zerpto.partner.customers.manage",
                "zerpto.partner.vendors.read",
                "zerpto.partner.vendors.manage",
                "zerpto.partner.categories.read",
                "zerpto.partner.categories.manage",
                "zerpto.partner.credit-limits.manage",
                "zerpto.partner.bank-accounts.manage",
            ],
        )]);
        Self {
            token: token_for(ctx, user, tenant),
            _authorization: authorization,
            _regions: RegionsStub::start(),
            _invoicing: open.map(InvoicingStub::start),
        }
    }
}
