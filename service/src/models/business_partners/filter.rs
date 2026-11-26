use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::PartnerStatus;

/// What to leave out of a list.
#[derive(Debug, Default)]
pub struct Filter {
    pub status: Option<PartnerStatus>,
    /// Matches part of the code, name, email, tax ID, city or a contact's name,
    /// ignoring case.
    pub q: Option<String>,
    pub created_after: Option<DateTime<Utc>>,
    pub created_before: Option<DateTime<Utc>>,
    pub category_id: Option<Uuid>,
    pub salesperson_id: Option<Uuid>,
}
