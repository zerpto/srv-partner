use axum::http::StatusCode;
use loco_rs::prelude::*;
use zerpto_core::{helpers::json, http::envelope::EmptyMeta};

use crate::{http::v1::response::contact::PartnerContact, models::partner_contacts::Model};

pub(super) fn render(status: StatusCode, contact: &Model) -> Response {
    json(status, PartnerContact::from(contact), EmptyMeta::default())
}
