use axum::middleware::from_fn;
use loco_rs::prelude::*;
use zerpto_core::http::problem::with_request_id;

use super::controllers::{categories, customers, vendors};

/// Every `/v1` route group of this service.
///
/// Mounted in `App::routes` with `AppRoutes::add_routes`. A group has one
/// prefix, so each controller gets its own `Routes`, with the request-id layer
/// so errors quote it.
///
/// Health checks are not here: Loco's `/_health`, `/_ping` and `/_readiness`
/// are mounted by `AppRoutes::with_default_routes()`.
#[must_use]
pub fn routes() -> Vec<Routes> {
    vec![
        Routes::new()
            .prefix("/v1/partner/customers")
            .add("/", get(customers::list::list))
            .add("/", post(customers::create::create))
            .add("/lookup", get(customers::lookup::lookup))
            .add("/{id}", get(customers::show::show))
            .add("/{id}", patch(customers::update::update))
            .add("/{id}", delete(customers::archive::archive))
            .add("/{id}/restore", post(customers::restore::restore))
            .add("/{id}/contacts", get(customers::contacts::list::list))
            .add("/{id}/contacts", post(customers::contacts::create::create))
            .add(
                "/{id}/contacts/{contact_id}",
                patch(customers::contacts::update::update),
            )
            .add(
                "/{id}/contacts/{contact_id}",
                delete(customers::contacts::delete::delete),
            )
            .layer(from_fn(with_request_id)),
        Routes::new()
            .prefix("/v1/partner/vendors")
            .add("/", get(vendors::list::list))
            .add("/", post(vendors::create::create))
            .add("/lookup", get(vendors::lookup::lookup))
            .add("/{id}", get(vendors::show::show))
            .add("/{id}", patch(vendors::update::update))
            .add("/{id}", delete(vendors::archive::archive))
            .add("/{id}/restore", post(vendors::restore::restore))
            .add("/{id}/contacts", get(vendors::contacts::list::list))
            .add("/{id}/contacts", post(vendors::contacts::create::create))
            .add(
                "/{id}/contacts/{contact_id}",
                patch(vendors::contacts::update::update),
            )
            .add(
                "/{id}/contacts/{contact_id}",
                delete(vendors::contacts::delete::delete),
            )
            .add(
                "/{id}/bank-accounts",
                get(vendors::bank_accounts::list::list),
            )
            .add(
                "/{id}/bank-accounts",
                post(vendors::bank_accounts::create::create),
            )
            .add(
                "/{id}/bank-accounts/{bank_account_id}",
                patch(vendors::bank_accounts::update::update),
            )
            .add(
                "/{id}/bank-accounts/{bank_account_id}",
                delete(vendors::bank_accounts::delete::delete),
            )
            .layer(from_fn(with_request_id)),
        Routes::new()
            .prefix("/v1/partner/categories")
            .add("/", get(categories::list::list))
            .add("/", post(categories::create::create))
            .add("/{id}", get(categories::show::show))
            .add("/{id}", patch(categories::update::update))
            .add("/{id}", delete(categories::delete::delete))
            .layer(from_fn(with_request_id)),
    ]
}
