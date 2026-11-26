use axum::http::StatusCode;
use loco_rs::prelude::*;
use zerpto_core::{helpers::json, http::envelope::EmptyMeta};

use crate::{http::v1::response::category::PartnerCategory, models::partner_categories::Model};

pub(super) fn render(status: StatusCode, category: &Model) -> Response {
    json(
        status,
        PartnerCategory::from(category),
        EmptyMeta::default(),
    )
}
