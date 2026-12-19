# Zerpto partner service

The partner microservice of Zerpto. It owns business partners, the customers you
sell to and the vendors you buy from (contact details, NPWP, address, payment
terms, archiving). Rust on [Loco](https://loco.rs), with everything shared across
services in the `zerpto-core` crate (`../../srv.core`). This is `service/`, the backend; the
federated frontend is in [`../federation`](../federation/README.md). Agents and contributors:
read [AGENTS.md](AGENTS.md) first.

## REST contract

The API this service implements is specified in
[`contract.openapi/specs/services/partner.yaml`](../../contract.openapi/specs/services/partner.yaml).
The spec is the source of truth: change it first, then the code. Implemented, except
logos and vendor attachments (see below):

| Method and path | Handler | Permission (any of) |
| --- | --- | --- |
| `GET /v1/partner/customers` | `controllers/customers/list.rs` | `customers.read`, `customers.manage` |
| `POST /v1/partner/customers` | `.../create.rs` (`Idempotency-Key`) | `customers.manage` |
| `GET /v1/partner/customers/lookup` | `.../lookup.rs` (who uses a `tax_id` or `code`) | `customers.read`, `customers.manage` |
| `GET /v1/partner/customers/{id}` | `.../show.rs` | `customers.read`, `customers.manage` |
| `PATCH /v1/partner/customers/{id}` | `.../update.rs` | `customers.manage` |
| `DELETE /v1/partner/customers/{id}` | `.../archive.rs` (`204`) | `customers.manage` |
| `POST /v1/partner/customers/{id}/restore` | `.../restore.rs` | `customers.manage` |
| `GET /v1/partner/customers/{id}/contacts` | `.../contacts/list.rs` | `customers.read`, `customers.manage` |
| `POST .../contacts` (`Idempotency-Key`), `PATCH`, `DELETE .../contacts/{contact_id}` | `.../contacts/` | `customers.manage` |
| all of the above under `/v1/partner/vendors` | `controllers/vendors/` | `vendors.read`, `vendors.manage` |
| `GET /v1/partner/vendors/{id}/bank-accounts` | `controllers/vendors/bank_accounts/list.rs` | `vendors.read`, `vendors.manage` |
| `POST .../bank-accounts` (`Idempotency-Key`), `PATCH`, `DELETE .../bank-accounts/{bank_account_id}` | `.../bank_accounts/` | `bank-accounts.manage` |
| `GET /v1/partner/categories`, `GET .../{id}` | `controllers/categories/list.rs`, `show.rs` | `categories.read`, `categories.manage` |
| `POST /v1/partner/categories` (`Idempotency-Key`), `PATCH`, `DELETE .../{id}` | `.../create.rs`, `update.rs`, `delete.rs` | `categories.manage` |

Permission keys are `zerpto.partner.<resource>.<action>`, asked of IAM on every request (fail closed). Setting or
changing `credit_limit` also needs `credit-limits.manage` (`403`, and nothing changes), and creating a vendor
with a non-empty `bank_accounts` also needs `bank-accounts.manage`. Ids are `cus-<uuid>`, `vnd-<uuid>`, `pct-<uuid>`
(category), `ctc-<uuid>` (contact) and `vba-<uuid>` (bank account) on HTTP and plain UUIDs everywhere else. The ids
of other services' records (`salesperson_id` `usr-`, `withholding_tax_rate_id` `tax-`, the default accounts `acc-`)
are stored as plain UUIDs and not checked against their owners. Customers and vendors share most fields and rules, so one table (`business_partners`, with a `kind` column, as in the monolith: a code is unique per tenant and
kind) and one set of handlers (`controllers/partners/`) serve both; each resource only says what differs
(`Resource`). `status` cannot be changed by `PATCH`; `DELETE` archives, archiving an archived partner is a no-op,
archived partners stay readable and listed, and `restore` makes one active again (`409` when it is not archived).
Contacts (at most 50 per partner) and a vendor's bank accounts (at most 20) are child rows: given on create, then
changed only through their own endpoints, never by the partner's `PATCH`. Each list has at most one primary entry,
listed first, then by name or bank name; making another primary takes that from the old one. Account details are never
put in events or logs. A category is for customers or for vendors, its name is unique per tenant and type (ignoring
case), and it cannot be deleted while any partner, archived ones included, is in it. `q` searches code, name, email,
tax ID, city (the address `district`) and contact names. The list `meta` also has `counts` (`all`, `active`, `archived` of the tenant and kind, ignoring the filters). `created_by` and `updated_by` are the `usr-` ids of the signed-in user who created and last changed the record (fields, contacts, bank accounts, archive, restore); `null` for an API key. Contact and bank account changes also publish `contact.changed` and `bank_account.changed` (ids only).

Not built:

- **Logos and vendor attachments.** `logo_url` is always `null` and those endpoints are not routed, so `PATCH /v1/partner/vendors/{id}/attachments/{attachment_id}` (re-file a saved file; in the spec) is not built either: it needs the attachments table and the relay file storage first.

## Extension manifest

`partner` is a first-party extension of IAM, not a core one. Its manifest, [`../manifest.yaml`](../manifest.yaml), is the
only copy: it declares the `partner.*` permissions (`customers.read|manage`, `vendors.read|manage`,
`categories.read|manage`, `credit-limits.manage`, `bank-accounts.manage`) and two menu
entries. This service serves it at `http://localhost:4005/manifest.yaml` (`src/http/manifest.rs`, which compiles the
file in and fills `remote` from `EXTENSION_URL`). Registering it in IAM is described in
[`../federation/README.md`](../federation/README.md#how-the-web-app-finds-it).

## Ports

| What | Port | Setting |
|---|---|---|
| HTTP (REST `/v1`, health probes) | `4005` | `PORT` |
| gRPC (service to service) | `5005` | `GRPC_PORT` |
| Federated frontend (see `../federation`) | `3005` | `PORT` there |

Every Zerpto service has its own pair, so all of them run side by side: Kong
gateway `4000`, then HTTP `400N` and gRPC `500N` for service number N (see the
table in the monorepo README). Peer services are reached through the
`*_GRPC_URL` variables, which default to the peer's gRPC port.

## Run it

Postgres and Redis must be running (and NATS when events are on), with the database of `DATABASE_URL` created
(`docker-compose.yaml` at the monorepo level starts them).

```sh
cargo loco start --server-and-worker       # HTTP on :4005, gRPC on :5005
curl localhost:4005/_health                # {"ok":true}
```

Health probes are Loco's built-ins: `/_ping` and `/_health` (the process is up) and
`/_readiness` (also pings Postgres, Redis and the cache; `503` when one is down).
They use Loco's plain `{"ok": bool}` body, not the `/v1` envelope.

Needs `protoc` (`brew install protobuf`). Config is in `config/*.yaml` and every
value comes from an env var, so nothing is hard-coded per machine. Put local values
in a `.env` file (copy `.env.example`); it is read at startup and real environment
variables win over it.

| Variable | Used for |
|---|---|
| `DATABASE_URL` | This service's own Postgres database |
| `JWT_SECRET` | Token check; identical in every service |
| `REDIS_URL` | Queue jobs and (production) the idempotency cache |
| `IAM_GRPC_URL` | Permission checks against the IAM service |
| `REFERENCE_DATA_GRPC_URL` | Address checks (`Regions/ResolveAddress`); required in production |
| `INVOICING_GRPC_URL` | Open invoices/bills check before archiving. **Empty (default): the check is skipped with a warning**, because invoicing does not serve `OpenDocuments` yet. Set: the check is made and an unreachable invoicing refuses the archive (`503`) |
| `EVENTS_ENABLED`, `NATS_URL` | Event streaming (off by default in development) |
| `SENTRY_DSN` | Error reporting (off when empty) |
| `WEB_APP_URL` | CORS origin of the web app |

## Service dependencies

The gRPC contracts live in `contract.proto` (crate `zerpto-proto`, a local `path` dependency on
`../../contract.proto/crate` while the contracts are unstable, so check it out beside this repository; features
`partner`, `invoicing`, `reference-data`. `zerpto-core` still brings its own copy from git for IAM); peers are reached through the `*_GRPC_URL` variables (see the Ports table for their defaults). Keep
both tables current when a call is added or removed.

Status: **Wired** means this side makes or serves the call for real, **Stub** means a placeholder stands in, **Not
built** means this service has no code for it yet (a contract may already exist, as noted).

### Services that depend on this service

Who calls or listens to this service, and what they need from it. Rows with a _TBD_ communication come from what the
REST specs of those services require; no contract names them as callers.

| Service | Communication | What it needs | Status now |
| --- | --- | --- | --- |
| Order | gRPC `zerpto.partner.v1` `Vendors/GetVendor` (and `BatchGetVendors`) | `POST /v1/purchasing/orders`, and `PATCH` when `vendor_id` is sent: the vendor exists in the tenant and is not archived (`unknown_vendor`, `vendor_archived`) | Wired here (`src/grpc/vendors/`). Order's side is wired and now gets answers |
| Order | gRPC `zerpto.partner.v1` `Customers/GetCustomer` (and `BatchGetCustomers`) | `POST /v1/sales/orders`, and `PATCH` when `customer_id` is sent: the customer exists in the tenant and is not archived (`unknown_customer`, `customer_archived`) | Wired here (`src/grpc/customers/`). Order's side is wired and now gets answers |
| Invoicing | gRPC `zerpto.partner.v1` `Customers/GetCustomer` | `POST /v1/ar/invoices`, `PATCH /v1/ar/invoices/{id}` (with `customer_id`) and `POST /v1/sales/orders/{id}/invoice`: the customer exists and is not archived (`unknown_customer`, `customer_archived`) and `customer.payment_terms_days` for the default `due_date`. An answer without `customer` (other than not found) becomes `503` there | Wired here (`src/grpc/customers/`: `customer` set for active and archived). Invoicing's side is wired |
| Invoicing | gRPC `zerpto.partner.v1` `Vendors/GetVendor` | `POST /v1/ap/invoices`, `PATCH /v1/ap/invoices/{id}` (with `vendor_id`): the vendor exists (`unknown_vendor`; an archived one is accepted there) and `vendor.payment_terms_days` | Wired here (`src/grpc/vendors/`). Invoicing's side is wired |
| Payment | gRPC `zerpto.partner.v1` `Customers/GetCustomer`, `Vendors/GetVendor` | `POST /v1/ar/payments`; `POST`/`PATCH`/confirm of `/v1/ap/payments`: the customer or vendor exists and is active (`unknown_customer`, `unknown_vendor`) | Wired here. Payment's side is wired |
| Fulfillment | gRPC `zerpto.partner.v1` `Vendors/GetVendor` (fulfillment's `PARTNER_GRPC_URL`, `src/grpc/peers/vendor.rs` there) | `POST /v1/purchasing/receipts` and `PATCH /v1/purchasing/receipts/{id}`: the vendor exists in the tenant (`NOT_FOUND` becomes `unknown_vendor`; an archived vendor is accepted there today). `GET /v1/purchasing/receipts/{id}?include=vendor`: the embedded `vendor` (id, code, name, email, phone, `tax_id`, address with `region_id`, `payment_terms_days`, status, timestamps). A gRPC error status, `UNSPECIFIED`, or an active/archived answer without `vendor` becomes `503 partner_unavailable` there | Wired here (`src/grpc/vendors/`: `vendor` set for active and archived, status never `UNSPECIFIED`). Fulfillment's side is wired |
| Fulfillment (federated screens) | REST through the host: `GET /v1/partner/vendors?status=active&per_page=100&sort=name`, `GET /v1/partner/vendors/{id}`, `GET /v1/partner/customers/{id}` | Vendor picker on the receipt form; vendor and customer names and details on receipts and deliveries | Served here (Wired on this side); the caller needs `vendors.read` / `customers.read`. Fulfillment's screens are wired (standalone mock until `web.app` loads the extension) |
| IAM | HTTP `GET /manifest.yaml` (`src/http/manifest.rs`) | Reads the extension manifest (permissions, menu, remote address) when `partner` is registered | Served here (Wired on this side); nothing registers `partner` in IAM yet |
| Any caller of `Vendors/GetVendor` or `BatchGetVendors` | gRPC `zerpto.partner.v1` `Vendor.credit_limit` (field 12, additive) | Show or check a vendor's credit limit (decimal string, absent when none) | Wired here (`src/grpc/vendors/describe.rs`). Needs the `contract.proto` tag that carries field 12 (next tag after v0.1.3) |
| Quotation | gRPC `zerpto.partner.v1` `Vendors/GetVendor`, `Customers/GetCustomer` | Vendor checks on requests for quotation (`unknown_vendor`, `vendor_archived`) and customer checks on quotations (`unknown_customer`, `customer_archived`) | Served here (Wired on this side); whether quotation calls it yet is not known |
| Accounting | gRPC `zerpto.partner.v1` `BatchGetVendors`, `BatchGetCustomers` | Vendor checks on expenses and customer checks on incomes (`unknown_vendor`, `unknown_customer`) | Served here (Wired on this side); whether accounting calls it yet is not known |
| Tax | gRPC `zerpto.partner.v1` `BatchGetCustomers`, `BatchGetVendors` | Customers' tax IDs for the Coretax export (`missing_customer_tax_id`); customer name and NPWP on tax invoices (`customer_name`, `customer_tax_id`); vendor name and NPWP on the PPh 23 withholding report (`vendor_name`, `vendor_tax_id`) | Served here (Wired on this side); whether tax calls it yet is not known |
| Any consumer of partner events | events `zerpto.partner.customer.created\|updated\|archived\|restored`, `zerpto.partner.vendor.created\|updated\|archived\|restored`, `zerpto.partner.contact.changed` and `zerpto.partner.bank_account.changed` on stream `PARTNER` | Keep a local reference or react to changes (`contract.event/events/partner/`); payload: plain UUIDs, `code`, `name`, `status`, `payment_terms_days`, `tax_id`, `changed_fields` on `updated`, `actor_id` on `restored`; `contact.changed` and `bank_account.changed` carry ids, `change` (`added\|updated\|removed`) and `actor_id`, never names or account numbers | Published here through the outbox, in the transaction of the change (Wired); off until `EVENTS_ENABLED=true`. No subscriber is known yet |

### Services this service depends on

What this service needs from other services.

| Affected endpoint | Service needed | Communication | Reason | Status now |
| --- | --- | --- | --- | --- |
| Every `/v1/partner/...` endpoint | IAM | gRPC `zerpto.iam.v1` `Authorization/Authorize` (through `zerpto-core`, `IAM_GRPC_URL`) | Permission checks (`customers.read`, `customers.manage`, `vendors.read`, `vendors.manage`, `categories.read`, `categories.manage`, `credit-limits.manage`, `bank-accounts.manage`), fail closed (`503 iam_unavailable`) | Wired here (every handler calls it). `srv.iam` does not serve it yet, so until it does every call answers `503` |
| `POST /v1/partner/customers`, `POST /v1/partner/vendors`; both `PATCH`es when `address` is sent | Reference-data | gRPC `zerpto.referencedata.v1` `Regions/ResolveAddress` (`src/grpc/regions/`, `REFERENCE_DATA_GRPC_URL`) | Check the address `region_id` (`unknown_region`, `region_required`, `region_too_shallow`, `country_required`) and fill in the region fields. Fails closed (`503 reference_data_unavailable`) | Wired here. `srv.reference-data` registers the server |
| `DELETE /v1/partner/customers/{id}` | Invoicing | gRPC `zerpto.invoicing.v1` `OpenDocuments/CountOpenInvoices` (`src/grpc/open_documents/`, `INVOICING_GRPC_URL`) | Refuse to archive a customer with unpaid or draft invoices (`customer_has_open_invoices`, `409`) | **Stub**: the client is written and tested against a stand-in, but invoicing does not serve it yet. With `INVOICING_GRPC_URL` empty the check is skipped (warning logged) and the customer is archived; once set, an unreachable invoicing refuses the archive (`503 invoicing_unavailable`) |
| `DELETE /v1/partner/vendors/{id}` | Invoicing | gRPC `zerpto.invoicing.v1` `OpenDocuments/CountOpenBills` (same module and variable) | Refuse to archive a vendor with unpaid or draft bills (`vendor_has_open_bills`, `409`) | **Stub**, as above |
| Create and edit forms (`../federation`) | Reference-data | REST through the host: `GET /v1/ref/regions`, `GET /v1/ref/regions/{id}` | Address pickers (country down to village), restoring a saved address, and the country list with `calling_code` for the phone picker (needs reference-data's `calling_code` on `Region`) | Wired (federated screens). If the list cannot be read, the address levels are typed and the phone picker is off |
| Customer edit and create forms, view pages (`../federation`) | IAM | REST through the host: `GET /v1/iam/users` (needs `iam.users.read`) | Salesperson picker; the names of the salesperson, `created_by` and `updated_by` on the view page (this service returns `usr-` ids only: IAM has no gRPC call that names a user for it) | Wired (federated screens). Without access the field is disabled and the saved id is kept, and the view page shows dates and `—` without names |
| Create and edit forms, vendor list (`../federation`) | IAM | REST through the host: `GET /v1/iam/tenant` | Base currency of the credit limit | Wired (federated screens). Without an answer amounts show without a currency |
| Vendor create and edit forms (`../federation`) | Accounting | REST through the host: `GET /v1/accounting/accounts?type=expense\|liability` (needs `accounting.accounts.read`) | Expense and payable account pickers (`default_expense_account_id`, `default_payable_account_id`) | Wired (federated screens). Without access the fields are disabled and the saved ids are kept |
| Customer and vendor view pages (`../federation`), Documents card | Order | REST through the host, read only: `GET /v1/sales/orders?customer_id=` (needs `order.sales.read`), `GET /v1/purchasing/orders?vendor_id=` (needs `order.purchasing.read`) | The sales or purchase orders of the partner, with how much is delivered or received | Wired (federated screens). Fetched only when the tab is open; without the permission the tab is hidden, a failing call shows an error in the tab only |
| Vendor view page (`../federation`), Documents card | Fulfillment | REST through the host, read only: `GET /v1/purchasing/receipts?vendor_id=` (needs `fulfillment.purchasing.read`) | The goods receipts of the vendor | Wired (federated screens), as above |
| Customer view page (`../federation`), Documents card | Fulfillment | REST through the host, read only: `GET /v1/sales/deliveries?customer_id=` (needs `fulfillment.sales.read`) | The deliveries to the customer | Wired (federated screens), as above. **Deploy the fulfillment with the `customer_id` filter first** (and run its `deliveries:backfill_customer_id` task): an older one ignores the parameter and would list every customer's deliveries |
| Customer and vendor view pages (`../federation`), Documents card | Invoicing | REST through the host, read only: `GET /v1/ar/invoices?customer_id=` (needs `invoicing.ar.read`), `GET /v1/ap/invoices?vendor_id=` (needs `invoicing.ap.read`) | The invoices or bills of the partner and what is still to be paid | Wired (federated screens), as above |
| Customer and vendor view pages (`../federation`), Documents card | Payment | REST through the host, read only: `GET /v1/ar/payments?customer_id=` (needs `payment.ar.read`), `GET /v1/ap/payments?vendor_id=` (needs `payment.ap.read`) | The payments from the customer or to the vendor | Wired (federated screens), as above |
| Enabling the extension for a tenant (default categories) | IAM | Event `zerpto.iam.extension.enabled` on stream `IAM`, durable `partner-extension-enabled` (`src/events/`, through `zerpto-core`'s consumer; `EVENTS_ENABLED`, `NATS_URL`) | Seed the default partner categories when `data.extension_key` is `@zerpto/partner` (any cause: `enabled`, `dependency`, `tenant_created`) | Wired here; off until `EVENTS_ENABLED=true`. Needs IAM to publish the event (the schema is in `contract.event`) and `partner` to be registered there. Tenants that used partner before: run `categories:seed` by hand |
| `withholding_tax_rate_id` on vendors | Tax | Not agreed here | Withholding tax rate picker | **Not built**: the screens leave the field out, and a saved id is not changed |
| All writes | NATS (via `zerpto-core`) | Outbox and relay (`EVENTS_ENABLED`, `NATS_URL`) | Publish `customer.*` and `vendor.*` events on stream `PARTNER` | Wired; off by default in development |
| `logo_url` on partners, and the logo and vendor attachment endpoints (including `PATCH .../attachments/{attachment_id}`, which re-files a saved file, in `contract.openapi` but not built) | Relay (file service) | Not agreed in `contract.proto` here | Store and link the files | **Not built**: `logo_url` is `null` and the endpoints do not exist |

#### What srv.invoicing must do for the archive check

Serve `zerpto.invoicing.v1.OpenDocuments` (`contract.proto`, `proto/zerpto/invoicing/v1/open_documents.proto`) on its
gRPC port and register it in its `grpc/server.rs`:

- `CountOpenInvoices(tenant_id, customer_id)`: the number of the tenant's AR invoices of that customer that are in
  draft, or issued and not fully paid. Void and fully paid invoices do not count. A customer with no invoices, or an
  unknown one, answers `0`.
- `CountOpenBills(tenant_id, vendor_id)`: the same for AP bills of that vendor.
- Plain UUIDs only (no `cus-`/`vnd-` prefix), scoped by `tenant_id`; answered from live data; a gRPC error status only
  for an infrastructure failure (partner fails closed on it).

Then set `INVOICING_GRPC_URL` to invoicing's gRPC address in every environment, and update this
section from Stub to Wired. Until then partner archives without the check.

## Layout

```
migration/src/m20261206_000001_business_partners.rs   the table (hand-written, see below)
migration/src/m20261211_000001_partner_details.rs      categories, contacts, bank accounts and the later columns
src/models/_entities/                                  the SeaORM entities
src/models/business_partners/                          one file per type or method: queries, create, apply, archive, restore
src/models/partner_categories/                         the categories
src/models/partner_contacts/                           a partner's contacts
src/models/partner_bank_accounts/                      a vendor's bank accounts
src/models/address/                                    the stored address and reference-data's answer
src/events/                                            partner events: data, publish (outbox), subjects
src/data/                                              the default category names
src/tasks/                                             `categories:seed`
src/grpc/{customers,vendors}/                          the servers (GetX and BatchGetX)
src/grpc/regions/, src/grpc/open_documents/            the clients (reference-data, invoicing)
src/http/v1/{controllers,requests,response}/           the REST layer; controllers/partners/ is shared by both kinds
```

The migrations and entities were written by hand (no generator can run in the agent's environment). To check them
against what the generators write, run `cargo loco db migrate` and then `cargo loco db entities`, and diff
`src/models/_entities/`. Regenerating overwrites `_entities/` only.

## Events published

Through the outbox, in the same transaction as the change, on stream `PARTNER` (`zerpto.partner.>`). The payloads are
the schemas in `contract.event/events/partner/`; ids are plain UUIDs and `tax_id` is always present (null when none).

| Subject | When | Notes |
| --- | --- | --- |
| `zerpto.partner.customer.created`, `zerpto.partner.vendor.created` | A partner is created | |
| `zerpto.partner.customer.updated`, `zerpto.partner.vendor.updated` | A `PATCH` or a contact or bank account write changed something | `changed_fields` lists the API names of what changed (`code`, `name`, `address`, `category_id`, `credit_limit` and so on). Also sent when a contact or bank account is added, changed or removed (`contacts`, `bank_accounts`, never their values). Nothing is sent when no value changed. **Never sent for archiving or restoring**. The optional `changes` and `actor_id` are not sent yet |
| `zerpto.partner.customer.archived`, `zerpto.partner.vendor.archived` | A partner goes from active to archived | Only on a real transition: archiving an archived partner sends nothing |
| `zerpto.partner.customer.restored`, `zerpto.partner.vendor.restored` | A partner goes from archived to active | `actor_id` is the user, `null` when no user did it |

`EVENTS_ENABLED` stays config-driven (`false` in development, `true` in production); the relay in `zerpto-core`
publishes the outbox rows.

## Events consumed

| Subject | Durable | What it does |
| --- | --- | --- |
| `zerpto.iam.extension.enabled` (stream `IAM`) | `partner-extension-enabled` | When `data.extension_key` is `@zerpto/partner` (the registry key: owner `zerpto`, `key: partner` in `manifest.yaml`), seeds the default partner categories for the envelope's `tenant_id`. Other keys, other event types and unknown fields are ignored; every cause (`enabled`, `dependency`, `tenant_created`) seeds |

The seed names are **fixed English text**, never translated or localized:

- customer: Retail, Wholesale/Distributor, Corporate, Government, Individual
- vendor: Goods for resale, Raw materials, Packaging, Logistics, Office & supplies, Utilities, Professional services,
  Equipment & maintenance

Delivery is at-least-once, so the seed is safe to repeat: the marker table `partner_seeds` (unique on `tenant_id` and
`name = 'categories'`) is written in the same transaction as the categories. If the marker exists nothing happens, so a
category the tenant deleted or renamed is never brought back. A category the tenant already has (same kind and name,
ignoring case) is skipped and the rest is added.

IAM sends nothing for tenants that were using partner already. Seed them by hand (needs only the database):

```sh
cargo loco task categories:seed tenant_id:<uuid>   # one tenant
cargo loco task categories:seed all:true           # every tenant with a business partner or a category
```

It uses the same marker, so running it again is harmless, and it logs how many tenants it seeded and skipped.

## Phone numbers

A phone number (customer, vendor and contact) is E.164: `+`, the country calling code and the digits, no spaces, 8 to
15 digits in all (`^\+[1-9][0-9]{7,14}$`). The rule is one function, `models::phone_number::is_e164`, used by
`check_phone` (create and contact bodies) and `check_nullable_phone` (PATCH bodies). A bad value is refused with `422`
`invalid_phone` on `field: phone`; it is never fixed silently. A blank value is stored as none.

A `PATCH` that does not send `phone` is not validated for it, so a number saved before the rule keeps its old format.
Old numbers stay as saved until their record is edited (the federated form splits the value and sends E.164 on save).
There is no task that rewrites them.

## gRPC served

`zerpto.partner.v1` on port `5005`, registered in `src/grpc/server.rs`:

- `Customers/GetCustomer`: the status (`ACTIVE`, `ARCHIVED`, `NOT_FOUND`) from live data, scoped by `tenant_id`, and, for
  active and archived customers, `customer` (code, name, contacts, NPWP, address, payment terms, status, timestamps and
  `credit_limit`, a two-decimal string, absent for no limit).
- `Customers/BatchGetCustomers`, `Vendors/BatchGetVendors`: at most 100 ids (more is `INVALID_ARGUMENT`), duplicates
  answered once, archived included, ids of the other kind, of another tenant or malformed in `not_found_ids`.
- `Vendors/GetVendor`: the status and, for active and archived vendors, `vendor` (code, name, contacts, NPWP,
  `zerpto.common.v1.Address`, payment terms, status, timestamps).

An unknown or archived partner is a status in the response. gRPC error codes are for infrastructure failures only,
because callers fail closed on them.

## Tests

Written next to the code under `tests/`; the user runs them (`cargo test`, Postgres needed). The HTTP tests start
stand-ins for IAM (`18804`), reference-data (`18805`) and invoicing (`18806`) in `tests/requests/support`, the ports
`config/test.yaml` points at.

| Where | What |
| --- | --- |
| `tests/models/business_partners/` | code unique per tenant and kind, tenant and kind isolation, batch lookup, archive and restore transitions, the events recorded in the outbox (created, updated with `changed_fields`, child changes without account details, archived, restored with `actor_id`, never updated for archiving) |
| `tests/requests/partners/` | every endpoint for both kinds: create and get, defaults, validation (NPWP, email, terms, address), idempotency, list (filters, search, sort, paging), `PATCH` (partial, `null` clears, address replaced, status ignored), archive (no-op twice, blocked by open documents `409`, fails closed `503`), restore, categories (CRUD, kind match, in use), credit limit permission, contacts and bank accounts (add, change, remove, primary, order, limits, permission, idempotency), the vendor and customer fields, permissions and tenant isolation, kinds do not mix, `401` without a token |
| `tests/events/` | the `extension.enabled` handler: seeds once for every cause, a second delivery does nothing, other extension keys and event types are ignored, a same-name category is skipped, a deleted seeded category is not recreated, the subscription's stream, subject and durable |
| `tests/grpc/{customers,vendors}/` | `Get*` statuses, batch (details, archived, not found, wrong kind, dedupe, limit of 100) |
| `tests/config/` | `config/production.yaml` is complete |

## The HTTP layer

Every endpoint lives under `src/http/<version>/` in three folders, and the
pieces they use come from `zerpto_core::http`:

```
src/http/v1/
  requests/     what the client sends, with validate()
  response/     what the service returns (DTOs)
  controllers/  handlers: parse, call a model method, render
  routing.rs    which handler answers which path
```

How an endpoint is built, for example `POST /v1/partner/customers`. The example
is trimmed to `code` and `name`; the real code is in `controllers/partners/`, and the
full request and response are `CustomerInput` and `BusinessPartner` in the REST
contract.

**1. Response** (`response/customers.rs`). DTOs derive `TS` for TypeScript
bindings, and ids leave the service in their prefixed form.

```rust
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::http::ids::ApiIds;

use crate::models::customers;

#[derive(Debug, Serialize, Deserialize, TS)]
pub struct Customer {
    pub id: String,
    pub code: String,
    pub name: String,
}

impl From<&customers::Model> for Customer {
    fn from(customer: &customers::Model) -> Self {
        Self {
            id: ApiIds::new(customers::PREFIX).encode(&customer.id),
            code: customer.code.clone(),
            name: customer.name.clone(),
        }
    }
}
```

**2. Request** (`requests/customers.rs`). Rules go on the fields with the
`validator` crate, and `ValidatedJson` checks them before the handler runs.
Shared rules (`name`, `code`, `amount`, `tax_id`, `date`) are in
`zerpto_core::validation::rules`; a rule that spans fields is one struct-level
`schema` rule (for example `rules::date_range`). `into_domain()` then trims and
parses the checked body into the value the model takes.

```rust
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;

#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct CreateCustomerRequest {
    #[validate(custom(function = "zerpto_core::validation::rules::code"))]
    pub code: String,
    #[validate(custom(function = "zerpto_core::validation::rules::name"))]
    pub name: String,
}

impl CreateCustomerRequest {
    /// The trimmed `(code, name)`.
    #[must_use]
    pub fn into_domain(self) -> (String, String) {
        (self.code.trim().to_string(), self.name.trim().to_string())
    }
}
```

A failed rule never reaches the handler. The client gets a `422` with every
problem listed (see "What the client sees"). Rules that need the database, such
as uniqueness, belong on the model and return a `409`.

**3. Controller** (`controllers/customers.rs`). Keep it thin: check who is calling,
take the checked body, call the model, render with `json(status, data, meta)`.

```rust
use axum::{extract::State, http::StatusCode};
use loco_rs::prelude::*;
use zerpto_core::{
    helpers::json,
    http::{envelope::EmptyMeta, ids::ApiIds, problem::ApiResult, session::CurrentSession},
    validation::ValidatedJson,
};

use crate::{
    http::v1::{requests::customers::CreateCustomerRequest, response::customers::Customer},
    models::customers,
};

#[debug_handler]
pub async fn create(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    ValidatedJson(body): ValidatedJson<CreateCustomerRequest>,
) -> ApiResult {
    // Asks the IAM service, every time; 403 if not allowed.
    session.require_any(&ctx, &["customers.manage"]).await?;
    let tenant_id = ApiIds::new("ten").require(session.require_tenant()?)?;

    let customer = customers::Model::create(&ctx.db, tenant_id, body.into_domain()).await?;
    Ok(json(StatusCode::CREATED, Customer::from(&customer), EmptyMeta::default()))
}
```

**4. Route** (`routing.rs`). A route group has one prefix, so add one `Routes`
per controller to the returned list. Keep the `with_request_id` layer so errors
quote the request id.

```rust
Routes::new()
    .prefix("/v1/partner/customers")
    .add("/", post(customers::create))
    .layer(from_fn(with_request_id)),
```

Declare each new file in its folder's `mod.rs`; a handler that is not routed
returns 404.

### What the client sees

Success is always `{ "data": ..., "meta": {...} }`. Errors are always
`{ "error": { "message", "request_id" } }`, plus `details` (a list of
`{field, message}`) on a failed validation (`422`); there is no `code` or
`field`, so clients go by the HTTP status. Build errors with `Problem::bad_request`, `unauthorized`, `forbidden`,
`not_found`, `conflict` or `unprocessable`. Any other error (a database failure,
for instance) becomes a generic `500 internal_error`, is logged and goes to
Sentry with the request id.

### Lists and paging

```rust
Query(paging): Query<Paging>,     // ?page=2&per_page=25 (default 25, max 100)
uri: Uri,
// ...
let page = customers::Model::list(&ctx.db, tenant_id, &paging.resolve()?).await?;
Ok(json(
    StatusCode::OK,
    page.page.iter().map(Customer::from).collect::<Vec<_>>(),
    PageListMeta { pagination: PagePagination::new(&page.meta, &uri) },
))
```

For long or fast-changing lists use `CursorPaging` (`?limit=&cursor=`) and
`CursorListMeta` instead. `meta.pagination` carries `self`, `first`, `prev`,
`next` and `last` links.

### Ids

Inside the service, an id is a plain UUIDv7. Over HTTP it is prefixed:
`cus-0191a3c2-...` for a customer, `vnd-...` for a vendor. Encode with `ApiIds::new(PREFIX).encode(&id)`, decode with
`ApiIds::new(PREFIX).require(text)?` (a wrong prefix or a malformed id is a `404`).
This service defines its own prefixes (`zerpto-core` registers none); a prefix is
unique across all services.

### Other helpers

- **Create endpoints that must not run twice:** `idempotency::IdempotencyKey`
  (`from_headers`, `recall`, `remember`) (the `Idempotency-Key` header, kept 24 hours).
- **PATCH bodies:** `Nullable<T>` tells a missing field from `null` from a value.
- **Query-string dates and timestamps:** `filters::QueryParam::new(value, name, code).timestamp()` / `.date()`.
- **Money and quantity:** strings, never floats; see `helpers::{format_amount,
  format_price, format_quantity, parse_amount}`.

### Testing an endpoint

Request tests boot the app against the test Postgres (`config/test.yaml`, which
recreates the database on each run). See `tests/requests/health.rs`, which checks the built-in probes:

```rust
request::<App, _, _>(|request, _ctx| async move {
    let response = request.get("/_health").await;
    assert_eq!(response.status_code(), 200);
}).await;
```

Endpoints that need a signed-in caller need a token signed with the test
`JWT_SECRET`, and a stand-in for the IAM service, since permission checks
call it over gRPC.

## More

- [AGENTS.md](AGENTS.md): architecture, rules and every building block (events,
  queue jobs, scheduler, relay, Sentry).
- [Loco documentation](https://loco.rs/docs/)
