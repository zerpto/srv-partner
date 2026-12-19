# Partners frontend

The pluggable frontend of the partner service: a first-party extension for the web app
(`web.app`) to load at run time. The theme and components come from [`@zerpto/ui`](../../web.ui).
The backend is in [`../service`](../service).

It has the customer and vendor screens, in English and Bahasa Indonesia:

| Path                                               | Screen                                                                                                   |
| -------------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| `/partner/customers`                               | List: search, All/Active/Archived and category filters, sorting by name, code or created date, load more |
| `/partner/customers/new`                           | Create form, with the contacts (and bank accounts) sent in the same call                                 |
| `/partner/customers/:id`                           | View page: contacts, documents and the record's facts, with Edit and archive/restore for `manage`        |
| `/partner/customers/:id/edit`                      | Edit form (needs `manage`): company, address, contacts, terms and notes; archive and restore in its menu |
| `/partner/vendors` (+ `/new`, `/:id`, `/:id/edit`) | The same for vendors, with purchasing details and bank accounts                                          |

`/partner` opens the customers list. The vendor list has its own design: initials beside the name,
All/Active/Archived with counts, no category filter and no created date. Archiving asks for
confirmation and, when the service refuses with `409` (open invoices or bills), shows the reason in
the dialog. The view page is read-only apart from that.

Its **Documents** card (`components/partners/documents-card.tsx`) reads other services, read only
and one page of the open tab at a time: sales orders, deliveries, invoices and customer payments of a customer;
purchase orders, goods receipts, bills and payments of a vendor. The open tab is kept in `?tab=`. A
tab needs that extension's read permission (`order`, `fulfillment`, `invoicing` or `payment`), and
the card is hidden when none is left. Rows open the document's page in that extension. The calls
are in `api/documents.ts`; add a list there only after checking the service applies the partner
filter. What the card leaves out is in `../todo.md`.

**Deploy order:** the fulfillment service with the `customer_id` filter on `GET /v1/sales/deliveries`
must be running before this frontend. An older one ignores the parameter and the Deliveries tab
would list every customer's deliveries.

Create sends the contacts and vendor bank accounts in the `POST`. Edit sends only the changed
fields with `PATCH`, then removes, adds and changes the rows of the two tables through their nested
endpoints; when some calls fail the form says what saved and what did not, and saving again retries
only the rest. Setting a credit limit needs `partner.credit-limits.manage`, bank accounts need
`partner.bank-accounts.manage`, categories need `partner.categories.read`. A new record is offered
the next `CUS-0001` / `VND-0001` code.

Phone numbers are typed with the shared `PhoneField` (country code picker, number): the main phone in the company
card, and a compact one per contact row. The countries come from reference-data (`calling_code`), Indonesia first, and
the default country of an empty phone is Indonesia. The form sends E.164 (`+` and the digits, `lib/phone.ts`) or `null`.
A saved number is split by its longest calling code; one that cannot be matched (an old local number) is shown as saved
and is not checked or sent unless it is edited. If the countries cannot be read, the number can still be typed but
the form asks for a country code and sends nothing without one.

The forms and the vendor list also read other services, through the host's `apiFetch`: regions
(reference-data), users and the base currency (IAM) and accounts (accounting). A list that cannot be
read never blocks saving or changes a saved value. See "Service dependencies" in
[the service README](../service/README.md). The manifest declares the `partner.*` permissions and
two menu entries: **Customers** in the Sales group and **Vendors** in the Purchases group. The
screens hide controls by permission; the service enforces access.

The view page links into the order extension: **New purchase order** on a vendor
(`/order/purchasing/new?vendor=<id>`) and **New sales order** on a customer (`/order/sales/new?customer=<id>`),
shown only with `zerpto.order.purchasing.manage` or `zerpto.order.sales.manage`, and not on an archived record.

The new-record form opens with a very large name field, then the cards and a sticky Save/Cancel bar.
Logo (`PUT .../logo`) and vendor files (`.../attachments`, on the shelf of `@zerpto/ui/attachments`, which needs
`react-pdf` and `pdfjs-dist`) are uploaded after the record is saved. List rows have a "…" menu (view, edit,
archive, restore).

Not built, because no API serves it: the withholding tax rate, customer files, and what a partner is owed or
overdue. What the design shows and the API lacks is either left out or drawn disabled with a "Soon" badge
(`remote/components/soon.tsx`: `SoonButton`, `SoonFigure`, `SoonCard`). `../todo.md` lists every one and what
unblocks it.

The API client in `remote/api/` is typed by hand from `contract.openapi/specs/services/partner.yaml`
because `@zerpto/sdk` is not regenerated for partner. Replace `api/types.ts` and `api/client.ts`
with the SDK once it is. The view page is built on the document kit of `@zerpto/ui`. Archive and
restore use the host's toast, or an alert where it has none.

**`web.app` shows it only after the extension is registered and enabled.** See
[How the web app finds it](#how-the-web-app-finds-it).

One **Next.js 16** app serves everything on **one port, 3005**:

| URL                                         | What                                                |
| ------------------------------------------- | --------------------------------------------------- |
| <http://localhost:3005/>                    | Index page listing these URLs                       |
| <http://localhost:4005/manifest.yaml>       | The extension's manifest                            |
| <http://localhost:3005/mf/mf-manifest.json> | Module Federation manifest, the manifest's `remote` |
| `http://localhost:3005/mf/static/...`       | Remote entry, chunks and stylesheets                |

Next.js cannot expose Module Federation modules itself, so the federated UI in `remote/` is built
by **Rsbuild** (Module Federation 2.0) into `public/mf/`, which Next.js serves as static files. That
output is generated and gitignored.

The contract between host and extension (props, shared libraries, CSS scoping) is defined in
`web.ui`: read [its README](../../web.ui/README.md) and `src/extension.ts`. It is not repeated here.

## Set up and run

Needs Node 22.12 or later and pnpm. `@zerpto/ui` is either the local folder
(`"link:../../web.ui"`, local development) or GitHub (`"git+https://github.com/zerpto/web-ui.git#semver:~0.1.0"`,
release). Switching means editing that line in `package.json` and running `pnpm install`. The git form needs access to
the private repository (a git credential or token that can read it); the Docker build gets it with the
`GIT_AUTH_TOKEN` secret, like `zerpto-core`. The tag must contain the document kit and the shared components
the screens use.

```bash
pnpm install
pnpm dev                      # for web.app, http://localhost:3005
pnpm dev:standalone           # alone, with a mock host, same address
pnpm build && pnpm start      # production
```

| Command                                       | What                                                               |
| --------------------------------------------- | ------------------------------------------------------------------ |
| `pnpm dev`                                    | Builds the remote, rebuilds it on change, and runs `next dev`      |
| `pnpm build`                                  | `public/mf/` (Rsbuild), then `next build`                          |
| `pnpm start`                                  | `next start` on what `pnpm build` made                             |
| `pnpm dev:standalone`                         | Rsbuild dev server with the mock host                              |
| `pnpm build:standalone`, `preview:standalone` | The mock host as a static site in `dist-standalone/`, and serve it |
| `pnpm typecheck`, `pnpm format:check`         | Checks                                                             |

- The remote is **always a production build**, so a `next dev` and a production web app can both
  load it. There is no hot reload inside the web app: after a change under `remote/`, reload the
  page. Use the standalone run for hot reload.
- The servers use the same port, so run one at a time. `pnpm dev` and `pnpm build` also write the
  same folders; run `pnpm build` again before `pnpm start`.
- Rsbuild prints a Module Federation warning that CORS options are not set. With `pnpm dev`, CORS
  is set in `proxy.ts`, not by an Rsbuild server.

### Standalone mock host

`remote/standalone/` stands in for the web app, with switches for language and dark mode. It passes
every permission (and the order, fulfillment, invoicing and payment keys of the Documents card and
"New order", whose pages it does not have), and its platform API answers with one customer, one
vendor, their categories and documents, one user and two accounts, takes the writes, and gives `404`
to the rest, regions included, so address levels are typed (`mock-api.ts`). It runs on Rsbuild
alone, without Next.js. It is never part of the build for the host, and `dist-standalone/`
must never be deployed for the web app.

## Settings

The port is `port` in [`extension.json`](extension.json). Override it with the `PORT` environment
variable (`PORT=3105 pnpm dev`), not in `.env`. The rest is in [`.env.example`](.env.example),
read when the server starts (no rebuild needed):

| Variable        | Default                   | What                                                                              |
| --------------- | ------------------------- | --------------------------------------------------------------------------------- |
| `EXTENSION_URL` | `http://localhost:<port>` | Public address of this app. The backend reads it too, for the manifest's `remote` |
| `WEB_APP_URL`   | `http://localhost:3000`   | The one origin allowed (CORS) to load the remote                                  |

## How the web app finds it

`partner` is a first-party extension that is **not core** (`CORE_KEYS` in
`srv.iam/service/src/extensions/manifest_check.rs`): it is registered and approved once for the
platform, and each company can then enable or disable it. While it is disabled, its menu entry is
gone and IAM grants none of its permissions.

```bash
IAM=http://localhost:4001

# 1. Register (platform operator). Note `data.id` in the answer.
curl -X POST "$IAM/v1/iam/extensions" \
  -H "X-Platform-Key: $PLATFORM_API_KEY" -H "Content-Type: application/json" \
  -d '{"manifest_url":"http://localhost:4005/manifest.yaml"}'

# 2. Approve (platform operator).
curl -X POST "$IAM/v1/iam/extensions/$ID/approve" -H "X-Platform-Key: $PLATFORM_API_KEY"

# 3. Enable for a workspace: a user with `iam.extensions.manage`
#    (or use Settings, Extensions in the web app).
curl -X POST "$IAM/v1/iam/extensions/$ID/enable" -H "Authorization: Bearer $ACCESS_TOKEN"
```

IAM's `EXTENSION_ALLOWED_HOSTS` must list the manifest's host when it is plain HTTP. IAM does not
check `X-Platform-Key` on these operator routes at present (a TODO in its controller). Companies
created after the approval start with the extension enabled; existing ones enable it in step 3.
Roles other than owners need the permissions granted. After changing `manifest.yaml`,
`extension.json`, the version or `EXTENSION_URL`, refresh and approve again. The `key` cannot
change.

## Layout

```
extension.json              key (also written in manifest.yaml), route, port
app/page.tsx                index page
proxy.ts                    CORS for /mf/*
lib/config.ts               public URL and web app origin
rsbuild.config.ts           builds remote/ into public/mf/, or the standalone mock host
scripts/run.mjs             runs the processes of pnpm dev and pnpm start
remote/Routes.tsx           the exposed module: page switch
remote/router.ts            app paths and path matching
remote/messages.ts          every text, en and id
remote/permissions.ts       the permission keys of the manifest
remote/pages/               one file per page (list, view, form, not found)
remote/components/          address fields, view page parts, partner form, archive dialog
remote/api/                 hand-written client, types and hooks (to be replaced by the SDK)
remote/lib/                 form values and validation, address and format helpers, breadcrumbs
remote/hosted.ts            entry of the build for the host
remote/standalone/          mock host (never part of the hosted build)
```

## Writing pages

- `Routes` receives the whole pathname in `path`. Add a page in `router.ts` and `Routes.tsx`.
- Navigate with the `Link` and `navigate` props, never `window.location`.
- Do not add a `UiProvider` or `ExtensionScope` outside `remote/standalone/`: the host provides both.
- Call the platform API with the `apiFetch` prop only. Do not set `Authorization`. Show failures
  with `QueryError`. A new endpoint also needs a canned answer in `remote/standalone/mock-api.ts`.
- Permissions only hide controls; the service enforces access.
- Every text goes in `messages.ts` in both languages.
- The host's React and `@zerpto/ui` are used at run time, whatever versions are installed here.
- A portal you render yourself needs `useExtensionScope()`; see the `web.ui` README for this and the
  other CSS rules.

## Deploy

Run `pnpm build`, then `pnpm start` with `EXTENSION_URL=https://<public address>` and
`WEB_APP_URL=<web app origin>`. Don't let a proxy or CDN cache `mf-manifest.json` and
`manifest.yaml` for long; the files under `mf/static/` carry content hashes.
