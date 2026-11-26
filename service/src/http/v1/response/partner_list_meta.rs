use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::http::envelope::PagePagination;

use crate::models::business_partners::PartnerCounts;

/// `meta` of the customer and vendor lists (`PartnerListMeta` in the API contract).
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct PartnerListMeta {
    pub pagination: PagePagination,
    pub counts: StatusCounts,
}

/// The tenant's partners of this kind by status, whatever the filters of the list.
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct StatusCounts {
    pub all: u64,
    pub active: u64,
    pub archived: u64,
}

impl From<PartnerCounts> for StatusCounts {
    fn from(counts: PartnerCounts) -> Self {
        Self {
            all: counts.all(),
            active: counts.active,
            archived: counts.archived,
        }
    }
}
