//! The invoicing service's open-documents check (`zerpto.invoicing.v1`), asked
//! before a customer or vendor is archived.
//!
//! Status: **Stub**.
//!
//! Invoicing does not serve `OpenDocuments` yet, so it is configured by `INVOICING_GRPC_URL`: when
//! set the check is made and fails closed; when empty it is skipped with a warning (see the
//! README).

mod count_open;
mod count_open_at;
mod unavailable;

pub use count_open::count_open;
pub use count_open_at::count_open_at;
