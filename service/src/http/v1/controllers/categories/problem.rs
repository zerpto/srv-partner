use zerpto_core::http::problem::Problem;

use crate::models::partner_categories::CategoryError;

pub(super) fn category_problem(err: &CategoryError) -> Problem {
    match err {
        CategoryError::NameTaken => Problem::conflict(
            "category_name_taken",
            "Another category of this type already has this name.",
        )
        .field("name"),
        CategoryError::InUse => Problem::conflict(
            "category_in_use",
            "Customers or vendors still use this category, archived ones included.",
        ),
    }
}
