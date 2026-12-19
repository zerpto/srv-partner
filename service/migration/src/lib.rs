#![allow(elided_lifetimes_in_paths)]
#![allow(clippy::wildcard_imports)]
pub use sea_orm_migration::prelude::*;

mod m20261206_000001_business_partners;
mod m20261211_000001_partner_details;
mod m20261212_000001_partner_actors;
mod m20261219_000001_partner_seeds;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            // Core migrations first (the transactional outbox).
            Box::new(zerpto_core::events::outbox::Migration),
            Box::new(m20261206_000001_business_partners::Migration),
            Box::new(m20261211_000001_partner_details::Migration),
            Box::new(m20261212_000001_partner_actors::Migration),
            Box::new(m20261219_000001_partner_seeds::Migration),
            // inject-above (do not remove this comment)
        ]
    }
}
