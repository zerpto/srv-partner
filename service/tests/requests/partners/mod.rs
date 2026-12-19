//! `/v1/partner/customers` and `/v1/partner/vendors`, one test per file. Both
//! kinds have the same rules, so each test runs against both.

mod add;
mod archive;
mod archive_blocked;
mod archive_fails_closed;
mod bank_accounts;
mod call;
mod categories;
mod category_rules;
mod contacts;
mod create_and_get;
mod credit_limit;
mod defaults;
mod details;
mod idempotency;
mod kinds;
mod kinds_are_separate;
mod list;
mod lookup_and_counts;
mod needs_a_token;
mod owner;
mod permissions;
mod phone;
mod restore;
mod update;
mod validation;
