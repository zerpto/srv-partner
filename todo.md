# Partner: what the design has and the contracts do not serve yet

This file records the gap between the **design** and what the **contracts** give the screens in `federation/`.

- Design: `web.app/src/components/dummy/`, routes `/dummy/partner/`.
- Contracts: `contract.openapi/specs/services/partner.yaml`, `contract.proto`, `contract.event`.

Nothing in the gap is faked. Each item below is marked **done**, **skipped** (decided no), **described only**, or
**blocked** (built as far as it can be). What is not built is either skipped, or shown disabled with a "Soon" badge (see
[Soon in the UI](#soon-in-the-ui)).

"Owner" is who has to act.

## Contents

1. [API](#api): 8 items (A1 to A8)
2. [gRPC](#grpc): 2 items
3. [Events](#events): 2 items
4. [Soon in the UI](#soon-in-the-ui): what is shown disabled, what is skipped, ideas for `@zerpto/ui`
5. [Needs from other services](#needs-from-other-services)
6. [Open questions](#open-questions): 6 decisions to make

---

## API

| #   | Endpoint affected                                                          | Status |
| --- | -------------------------------------------------------------------------- | ------ |
| A1  | `PATCH /v1/partner/vendors/{id}/attachments/{attachment_id}`               | Spec and federation done; service blocked (no attachments yet) |
| A2  | `GET/POST/DELETE /v1/partner/customers/{id}/attachments`                   | Skipped (decided no) |
| A3  | `GET /v1/partner/customers`, `GET /v1/partner/vendors` (`meta.counts`)      | Done |
| A4  | `GET /v1/partner/customers`, `GET /v1/partner/customers/{id}` (`salesperson_name`) | Not built: IAM has no suitable call (described below) |
| A5  | `GET /v1/partner/vendors`, `GET /v1/partner/vendors/{id}` (`*_name`)       | Described only |
| A6  | `POST/PATCH /v1/partner/vendors` (`VendorInput`) + a tax-rate list         | Described only |
| A7  | `GET /v1/partner/{customers,vendors}/lookup`                               | Done |
| A8  | `created_by`, `updated_by` on customer and vendor                           | Done |

### A1. Re-file an uploaded vendor file: spec and federation done, service blocked

- **Done:** `PATCH /v1/partner/vendors/{id}/attachments/{attachment_id}` with `{ kind }` is in
  `contract.openapi/specs/services/partner.yaml` (`updateVendorAttachment`, `VendorAttachmentUpdate`). The vendor form
  lets a saved file's category be changed: the change is sent by the next save (`client.updateAttachment`,
  `components/partners/vendor-files.tsx`).
- **Blocked:** the service has no attachments at all yet (no table, no `GET`/`POST`/`DELETE`, no relay file storage
  client: see "Logos and vendor attachments" in `service/README.md`). The `PATCH` is built together with them, not alone.
  Then it checks the vendor is active (`vendor_archived`), the attachment exists (`attachment_not_found`), and may
  publish `vendor.attachment_updated` (new, additive: ask first).
- **Owner:** partner service (attachments), relay (file storage in `contract.proto`).

### A2. Customer files: skipped (decided no)

Customers keep no files; no endpoint is built and none is in the spec. The dummy customer page has none either.
Reopen only if sales asks (open question 1).

### A3. Counts per status in one call: done

- `meta.counts` `{ all, active, archived }` on `GET /v1/partner/customers` and `GET /v1/partner/vendors` (spec:
  `PartnerListMeta`; service: `Model::count_by_status`, `response/partner_list_meta.rs`).
- The counts are the tenant's totals of that kind and ignore `status`, `q` and the other filters, so the filter tabs
  keep their numbers while a search is typed.
- Federation: `usePartnerCounts` makes one list call and reads `meta.counts` (it made three `per_page=1` calls).

### A4. Salesperson name on a customer: not built, IAM has no suitable call

- **Wanted:** `salesperson_name` beside `salesperson_id` on `Customer` (list and one), as `category_name` is.
- **Why not built:** the IAM protos in `contract.proto` (`zerpto.iam.v1`: `Authorization`, `Approvals`, `Seats`,
  `PhoneVerifications`, `Tenants`) have no call that names a user. Partner must not copy users or read IAM's REST.
- **What IAM would need to add** (additive, in `contract.proto/proto/zerpto/iam/v1/users.proto`, served by `srv.iam`):
  `Users.BatchGetUsers(tenant_id, user_ids[]) -> users[{ user_id, name, email, status }], not_found_ids[]`, plain UUIDs,
  at most 100 ids per call, scoped by tenant. Partner would then call it once per page (list) or once (one record),
  fail soft (leave the name `null` when IAM cannot answer), and add the call to `service/README.md`
  `Service dependencies`. The same call would name `created_by` and `updated_by` (A8).
- **Today:** the federation view page shows `salesperson_name` when the response has it, and otherwise the name from
  IAM's user list (`GET /v1/iam/users`, needs `iam.users.read`), without it a dash.
- **Owner:** IAM + `contract.proto`, then partner service.

### A5. Names of the vendor's withholding tax rate and default accounts: described only

- **Endpoint:** `GET /v1/partner/vendors` and `GET /v1/partner/vendors/{id}`. **Enhance**: add the three `*_name` fields to
  the `Vendor` response.
- **Fields:** `withholding_tax_rate_name`, `default_expense_account_name`, `default_payable_account_name`.
- **Why:** the dummy vendor "About" panel shows "PPh 23 · 2%" and "5100 · Raw materials". The API returns ids of other
  services.
- **Needs:** accounting's gRPC to name accounts by id (a batch call) and tax's to name rates by id. Nothing is built in
  partner.
- **Owner:** partner service + the services that own them.

### A6. Withholding tax rate on the vendor form: described only

- **Endpoint:** `POST /v1/partner/vendors` and `PATCH /v1/partner/vendors/{id}`. **Enhance**: accept
  `withholding_tax_rate_id` in `VendorInput`. The tax-rate list for the picker is **New** (tax service).
- **Today:** `withholding_tax_rate_id` exists in the contract (read), but there is no tax-rate list for the picker (a tax
  service endpoint). Skipped in the form. Nothing is built in partner.
- **Owner:** whoever owns tax rates (accounting) publishes a list. Partner then accepts it in `VendorInput`.

### A7. Duplicate checks as a call: done

- `GET /v1/partner/customers/lookup` and `GET /v1/partner/vendors/lookup` with `tax_id`, `code` and `exclude_id`
  (spec: `lookupCustomer`, `lookupVendor`, `PartnerLookup`). Each value asked is answered with the owner's `id`, `code`,
  `name` and `status`, or `null`; archived records count. The NPWP matches ignoring dots, dashes and spaces; the code
  matches exactly. Permission: the matching `.read` (`.manage` also reads). `400` when neither value is sent.
- A repeated NPWP is still allowed on save (the call only warns); a taken code still fails with `409 code_taken`.
- Federation: the NPWP warning (`useTaxIdOwner`) and a new code warning (`useCodeOwner`) use it instead of a list search.

### A8. Last updated by / created by: done

- `created_by` and `updated_by` (`usr-` ids, `null` for an API key or an old record) on customer and vendor. The service
  reads the acting user from the token (`CurrentSession::user_id`), stores both in `business_partners` (migration
  `m20261212_000001_partner_actors`), and sets `updated_by` on every change: fields, contacts, bank accounts, archive,
  restore.
- Federation: the view page shows "date · by name" for Created and Last updated when the name can be read from IAM's
  user list; otherwise the date alone. Real names without that permission need the IAM call in A4.

---

## gRPC

### G1. Vendor credit limit on the wire: done

`contract.proto` `Vendor.credit_limit = 12` (`optional string`, decimal string, absent when none; additive) is added
and the service fills it (`src/grpc/vendors/describe.rs`). **Tag to cut:** the next `contract.proto` tag after v0.1.3
(see its `CHANGELOG.md`); services that read it bump to it. `Customer`/`Vendor` still carry no logo, category, VAT
status or contacts.

### G2. Partner reading balances (only if the design changes)

**Balances** (outstanding, overdue, open orders) would come from invoicing and order, if the service ever embeds them in
its own list instead of the UI calling those services. Not needed while the UI calls them. See
[Needs from other services](#needs-from-other-services).

---

## Events

### E1. Contact and bank account changes: done

New events (additive, `contract.event/events/partner/`): `contact.changed` (`zerpto.partner.contact.changed`, a contact
of a customer or vendor) and `bank_account.changed` (`zerpto.partner.bank_account.changed`, a vendor's bank account).
Payload: ids, `change` (`added`, `updated`, `removed`) and `actor_id`; never names or account numbers. The service
publishes them through the outbox, in the transaction of the change, when contacts and bank accounts are created (also
with the partner), changed or removed. The partner's own `*.updated` with `changed_fields` of `contacts` or
`bank_accounts` is still sent. "Credit limit changed" is in `*.updated` (`changes`).

### E2. Audit service

The audit service is "planned" (no consumer yet, see `contract.event/README.md`). The activity card needs it. See
[Needs from other services](#needs-from-other-services).

---

## Soon in the UI

### How it is shown

A small "Soon" badge (`Segera`) from `federation/remote/components/soon.tsx`:

- `SoonButton`: a disabled secondary button with a tooltip.
- `SoonFigure`: a header figure with "—".
- `SoonCard`: a card with heading, badge and a one-line note.

Texts are in `messages.ts` under `soon`. Shown on the customer and vendor view pages (`/partner/customers/:id`,
`/partner/vendors/:id`).

### What is shown as "Soon"

**1. "Statement" button** (view page tools)

- Why not live: the download is invoicing's `GET /v1/reports/customer-statement` and `vendor-statement`.
- Unblocked by: invoicing serving the statement and confirming the file format. Reading another service is allowed
  (open question 2).

**2. Outstanding, Overdue, Open orders figures** (view header)

- Why not live: balances are invoicing's, open orders are order's.
- Unblocked by: the same as item 1, plus [Needs from other services](#needs-from-other-services).

**3. Items sold / Items bought card** (view main column)

- Why not live: needs order lines grouped by item for one partner.
- Unblocked by: a report in order or invoicing: `GET /v1/sales/customer-items?customer_id=` and the vendor twin.

### Documents card: done, and what it leaves out

The view pages show the other services' documents, read only (open question 2): sales orders, deliveries, invoices and
customer payments; purchase orders, receipts, bills and payments. Only the open tab is fetched, 25 rows a page, newest document
date first. Each item below was checked against the service code, which serves less than its contract.

| Left out | Why | Unblocked by (owner) |
| --- | --- | --- |
| Deliveries: **Order**, **Warehouse** | The list returns `sales_order_id` and `warehouse_id` only (no `include`) | fulfillment |
| Deliveries: **Courier**, **Tracking** | Not returned | fulfillment |
| Search box | No list applies `q` (order, fulfillment, invoicing, payment) | each service |
| Count badge on the tabs not open | Only the open tab is fetched; its count is `meta.pagination.total_items` | a counts call per partner |
| Sales orders: **Customer PO** | `customer_reference` is not returned | order |
| Sales orders: **Invoiced** bar | `invoiced_quantity` is always `0` (invoicing events not consumed) | order |
| Purchase orders: **Open** (still to pay) | `payment_summary` is not returned | order |
| Receipts: **Orders**, **Warehouse** | The list ignores `include`, so there are ids only, no order number or warehouse name | fulfillment |
| Receipts: **Value** | Lines carry no `unit_price` / `line_value` | fulfillment |
| Invoices: **Delivery**; bills: **Receipts** | Ids only, no document numbers | invoicing |
| Payments: **Number** (the date leads the row and opens it) | Payments are not numbered | payment |
| Payments: **Invoices** / **Bills** | Allocations carry `invoice_id` only, no `invoice_number` | payment |

**Deploy order:** the Deliveries tab needs the fulfillment service that applies `customer_id` (stored column, not yet
deployed). Deploy it, with its migration, **before** partner: an older one ignores the parameter and would list every
customer's deliveries. Then run its `deliveries:backfill_customer_id` task, or older deliveries are not found.

Also:

- Customer payments have no `status` in the response; they are posted when recorded, so they show as "Posted".
- "Overdue" on an invoice or bill is worked out from the response: posted or partly paid, past `due_date`, with an
  amount due. `amount_due` moves only as far as invoicing has consumed payment's events.
- The host's `navigate` has no "don't scroll" option, so switching tabs may move the page (the design keeps it still).
- `manifest.yaml` is unchanged: `requires.services` is not used for these reads, so partner stays enabled without
  order, fulfillment, invoicing or payment (their tabs are then hidden).

### What is skipped (not shown, because leaving it out does not confuse)

- **List filter tab "Overdue"** and the list columns **Outstanding**, **Overdue** (vendors and customers), **Open
  orders**, **Last order**, **Ordered** (customers), **Since** (customer; `created_at` is shown as "Created"). Same data
  as above. Also `@zerpto/ui` `SegmentedControl` has no disabled option, so a "Soon" tab can't be drawn (see
  candidates).
- **Credit used** bar, "credit used" line and the overdue alert on the view page (needs the outstanding balance).
- **Days to pay** and **Spend this year** figures (payment and order history).
- **Activity card** (edits, files, orders sent, bills overdue): needs the audit service (E2). The partner events it needs now exist (E1).
- **Vendor `withholding` field** of the dummy form: no tax-rate list (A6).
- **Customer file attachments**: decided no (A2); the dummy customer pages have none either.

### Not a gap

- **Customer category list** is read from `GET /v1/partner/categories`, not the dummy's fixed names.
- **Archive vs delete:** the contract only archives (`DELETE` = archive, `restore` brings back), exactly the dummy's
  archive and restore. Nothing deletes a record for good.

### Candidates for `@zerpto/ui`

Not edited here. Report to the web.ui owner.

1. A shared **`SoonBadge`** / disabled-with-badge button, so every extension marks an unavailable feature the same way.
2. `SegmentedControl` option **`disabled`** (a tab shown but not selectable).
3. ~~`useEditableAttachments`: a read-only category for saved files~~ not needed any more: a saved file's category can be changed (A1).
4. The **sticky Save/Cancel bar** of the new-record form (the dummy builds it by hand in `party-form-parts.tsx`).
5. `LogoPicker` and `RegionAddressFields` of the dummy are not in `@zerpto/ui`; the federation has its own
   (`logo-picker.tsx`, `address-fields.tsx`). Worth moving if the other services need a logo.

---

## Needs from other services

Describe only; none of this is applied here.

- **invoicing:** per-partner balances.
  - `GET /v1/reports/customer-summaries` and `vendor-summaries` already exist in its contract (outstanding, overdue,
    credit used).
  - The UI needs them callable from the partner extension, for a page of ids (`customer_ids`) and for one.
  - Also `customer-statement` / `vendor-statement` as a download, and "days to pay".
- **order:**
  - `GET /v1/sales/customer-summaries` and `GET /v1/purchasing/vendor-summaries` (open orders, amount left to deliver or
    receive, last order date, ordered this year).
  - Items bought and sold per partner.
- **order, fulfillment, invoicing, payment:** what the Documents card leaves out (see
  [Documents card](#documents-card-done-and-what-it-leaves-out)); first of all fulfillment's `customer_id` filter on
  deliveries deployed before partner.
- **audit:** `GET /v1/audit/activities?subject_id=cus-…|vnd-…` returning the edits, with who and what changed, for the
  Activity card. It needs the partner events above.
- **accounting / tax:** a list of withholding tax rates (A6) and the names of accounts by id (A5).
- **iam:** `Users.BatchGetUsers` in `contract.proto` (A4 and the names of A8), as described in A4.
- **reference-data:** nothing missing. Regions load from `GET /v1/ref/regions` as in `web.app`.

---

## Open questions

Each has a recommendation.

1. **Do customers keep files** (tax registration, contract)? Decided: no (A2), until sales asks. Vendors do.
2. **May an extension call another service's REST API through `apiFetch`** (for documents, balances, statements)?
   Decided: yes, read only, behind that service's own permissions. The other service is not listed in the manifest
   `requires.services`, so it stays optional.
3. **Is the "Overdue" list filter wanted on the partner list at all,** or only on invoicing's aging reports?
   Recommended: keep it on the partner list once invoicing provides a per-partner overdue amount in one call (it
   filters by it).
4. **Customer logo and vendor logo formats.** The contract allows PNG, JPEG and WebP up to 2 MB; the dummy's hint says
   "PNG, JPG or SVG". The form follows the contract.
   Recommended: keep PNG/JPEG/WebP (SVG is a script risk).
5. **Uploads for a new record.** A new record's picked logo and files upload after the record is created. When an upload
   fails the user lands on the record's edit page with a message and adds the file again.
   Recommended: keep (a retry queue is not worth it).
6. **Hide or "Soon" for the Activity card.** Skipped for now.
   Recommended: show a `SoonCard` once the audit service is on the roadmap.
