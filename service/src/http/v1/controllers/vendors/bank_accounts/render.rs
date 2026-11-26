use axum::http::StatusCode;
use loco_rs::prelude::*;
use zerpto_core::{helpers::json, http::envelope::EmptyMeta};

use crate::{
    http::v1::response::bank_account::VendorBankAccount, models::partner_bank_accounts::Model,
};

pub(super) fn render(status: StatusCode, account: &Model) -> Response {
    json(
        status,
        VendorBankAccount::from(account),
        EmptyMeta::default(),
    )
}
