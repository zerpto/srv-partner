//! Stand-ins for the outside world, on the ports `config/test.yaml` points at:
//! IAM's `Authorization` (18804), reference-data's `Regions` (18805) and
//! invoicing's `OpenDocuments` (18806), signed tokens for a caller, and how a
//! test calls the API.

mod authorization;
mod call;
mod invoicing;
mod regions;
mod token;

pub use authorization::AuthorizationStub;
pub use call::call;
pub use invoicing::InvoicingStub;
pub use regions::{RegionsStub, DISTRICT, PROVINCE};
pub use token::{token_for, token_without_tenant};
