import type { ExtensionApiFetch } from "@zerpto/ui/extension";
import { type ApiResult, type Listed, send } from "./result";
import type {
  Account,
  ListParams,
  Pagination,
  Partner,
  PartnerCategory,
  PartnerContact,
  PartnerContactInput,
  PartnerInput,
  PartnerListMeta,
  PartnerLookup,
  PartnerKind,
  PartnerUpdate,
  Region,
  User,
  VendorAttachment,
  VendorBankAccount,
  VendorBankAccountInput,
  VendorFileKind,
} from "./types";

/** `/v1/partner/customers` or `/v1/partner/vendors`. */
export function partnersPath(kind: PartnerKind) {
  return `/v1/partner/${kind}`;
}

const JSON_HEADERS = { "Content-Type": "application/json" };

/** The nested calls of one partner's contacts or bank accounts. Each saves at once. */
export type EntryApi<Entry, Input> = {
  /** POST. A retry with the same key returns the first result. */
  create(body: Input, idempotencyKey: string): Promise<ApiResult<Entry>>;
  /** PATCH: only what is sent changes. */
  update(id: string, body: Partial<Input>): Promise<ApiResult<Entry>>;
  /** DELETE (204). */
  remove(id: string): Promise<ApiResult>;
};

function entryApi<Entry, Input>(apiFetch: ExtensionApiFetch, path: string): EntryApi<Entry, Input> {
  const one = (id: string) => `${path}/${encodeURIComponent(id)}`;
  async function write(
    url: string,
    method: string,
    body: unknown,
    headers: Record<string, string> = {},
  ): Promise<ApiResult<Entry>> {
    const result = await send<{ data: Entry }>(apiFetch, url, {
      method,
      headers: { ...JSON_HEADERS, ...headers },
      body: JSON.stringify(body),
    });
    return result.ok ? { ok: true, data: result.data.data } : result;
  }
  return {
    create: (body, idempotencyKey) =>
      write(path, "POST", body, { "Idempotency-Key": idempotencyKey }),
    update: (id, body) => write(one(id), "PATCH", body),
    remove: (id) => send(apiFetch, one(id), { method: "DELETE" }),
  };
}

/**
 * The calls of the partner screens, over the host's `apiFetch` (which adds and renews the access
 * token: this code never sees it). Typed by hand from the spec; to be replaced by `@zerpto/sdk`.
 */
export function createClient(apiFetch: ExtensionApiFetch) {
  /** Every page of a page-numbered list. */
  async function allPages<T>(
    path: string,
    params: Record<string, string>,
    signal?: AbortSignal,
  ): Promise<ApiResult<T[]>> {
    const items: T[] = [];
    for (let page = 1; ; page += 1) {
      const query = new URLSearchParams({ ...params, page: String(page), per_page: "100" });
      const result = await send<Listed<T, { pagination: Pagination }>>(
        apiFetch,
        `${path}?${query}`,
        { signal },
      );
      if (!result.ok) return result;
      items.push(...result.data.data);
      if (page >= result.data.meta.pagination.total_pages) return { ok: true, data: items };
    }
  }

  return {
    /** GET /v1/partner/{kind}: one page. */
    list(
      kind: PartnerKind,
      { status, q, categoryId, sort, page, perPage }: ListParams,
      signal?: AbortSignal,
    ): Promise<ApiResult<Listed<Partner, PartnerListMeta>>> {
      const query = new URLSearchParams({ page: String(page), per_page: String(perPage) });
      if (status) query.set("status", status);
      if (q) query.set("q", q);
      if (categoryId) query.set("category_id", categoryId);
      if (sort) query.set("sort", sort);
      return send(apiFetch, `${partnersPath(kind)}?${query}`, { signal });
    },

    /**
     * GET /v1/partner/{kind}/lookup: who already uses a tax ID or a code (archived ones too).
     * `excludeId` leaves out the record being edited.
     */
    async lookup(
      kind: PartnerKind,
      { taxId, code, excludeId }: { taxId?: string; code?: string; excludeId?: string },
      signal?: AbortSignal,
    ): Promise<ApiResult<PartnerLookup>> {
      const query = new URLSearchParams();
      if (taxId) query.set("tax_id", taxId);
      if (code) query.set("code", code);
      if (excludeId) query.set("exclude_id", excludeId);
      const result = await send<{ data: PartnerLookup }>(
        apiFetch,
        `${partnersPath(kind)}/lookup?${query}`,
        { signal },
      );
      return result.ok ? { ok: true, data: result.data.data } : result;
    },

    /** GET /v1/partner/{kind}/{id}, with the `{ data, meta }` unwrapped. */
    async get(kind: PartnerKind, id: string, signal?: AbortSignal): Promise<ApiResult<Partner>> {
      const result = await send<{ data: Partner }>(
        apiFetch,
        `${partnersPath(kind)}/${encodeURIComponent(id)}`,
        { signal },
      );
      return result.ok ? { ok: true, data: result.data.data } : result;
    },

    /** POST /v1/partner/{kind}. A retry with the same key returns the first result. */
    async create(
      kind: PartnerKind,
      body: PartnerInput,
      idempotencyKey: string,
    ): Promise<ApiResult<Partner>> {
      const result = await send<{ data: Partner }>(apiFetch, partnersPath(kind), {
        method: "POST",
        headers: { ...JSON_HEADERS, "Idempotency-Key": idempotencyKey },
        body: JSON.stringify(body),
      });
      return result.ok ? { ok: true, data: result.data.data } : result;
    },

    /** PATCH /v1/partner/{kind}/{id}. */
    async update(kind: PartnerKind, id: string, body: PartnerUpdate): Promise<ApiResult<Partner>> {
      const result = await send<{ data: Partner }>(
        apiFetch,
        `${partnersPath(kind)}/${encodeURIComponent(id)}`,
        { method: "PATCH", headers: JSON_HEADERS, body: JSON.stringify(body) },
      );
      return result.ok ? { ok: true, data: result.data.data } : result;
    },

    /** DELETE /v1/partner/{kind}/{id}: archives (204). */
    archive(kind: PartnerKind, id: string): Promise<ApiResult> {
      return send(apiFetch, `${partnersPath(kind)}/${encodeURIComponent(id)}`, {
        method: "DELETE",
      });
    },

    /** POST /v1/partner/{kind}/{id}/restore: brings an archived one back. */
    async restore(kind: PartnerKind, id: string): Promise<ApiResult<Partner>> {
      const result = await send<{ data: Partner }>(
        apiFetch,
        `${partnersPath(kind)}/${encodeURIComponent(id)}/restore`,
        { method: "POST" },
      );
      return result.ok ? { ok: true, data: result.data.data } : result;
    },

    /** /v1/partner/{kind}/{id}/contacts */
    contacts: (kind: PartnerKind, id: string) =>
      entryApi<PartnerContact, PartnerContactInput>(
        apiFetch,
        `${partnersPath(kind)}/${encodeURIComponent(id)}/contacts`,
      ),

    /** /v1/partner/vendors/{id}/bank-accounts */
    bankAccounts: (vendorId: string) =>
      entryApi<VendorBankAccount, VendorBankAccountInput>(
        apiFetch,
        `${partnersPath("vendors")}/${encodeURIComponent(vendorId)}/bank-accounts`,
      ),

    /** PUT /v1/partner/{kind}/{id}/logo: one PNG, JPEG or WebP of at most 2 MB (multipart). */
    async setLogo(kind: PartnerKind, id: string, file: File): Promise<ApiResult<Partner>> {
      const form = new FormData();
      form.append("file", file);
      // No `Content-Type`: the browser adds the multipart boundary.
      const result = await send<{ data: Partner }>(
        apiFetch,
        `${partnersPath(kind)}/${encodeURIComponent(id)}/logo`,
        { method: "PUT", body: form },
      );
      return result.ok ? { ok: true, data: result.data.data } : result;
    },

    /** DELETE /v1/partner/{kind}/{id}/logo (204). */
    removeLogo(kind: PartnerKind, id: string): Promise<ApiResult> {
      return send(apiFetch, `${partnersPath(kind)}/${encodeURIComponent(id)}/logo`, {
        method: "DELETE",
      });
    },

    /** GET /v1/partner/vendors/{id}/attachments: every file, newest first. */
    listAttachments(
      vendorId: string,
      signal?: AbortSignal,
    ): Promise<ApiResult<VendorAttachment[]>> {
      return allPages<VendorAttachment>(
        `${partnersPath("vendors")}/${encodeURIComponent(vendorId)}/attachments`,
        {},
        signal,
      );
    },

    /**
     * POST /v1/partner/vendors/{id}/attachments: up to 10 files of one kind (multipart). A retry
     * with the same key returns the first result.
     */
    async uploadAttachments(
      vendorId: string,
      kind: VendorFileKind,
      files: File[],
      idempotencyKey: string,
    ): Promise<ApiResult<VendorAttachment[]>> {
      const form = new FormData();
      form.append("kind", kind);
      for (const file of files) form.append("files", file);
      const result = await send<{ data: VendorAttachment[] }>(
        apiFetch,
        `${partnersPath("vendors")}/${encodeURIComponent(vendorId)}/attachments`,
        { method: "POST", headers: { "Idempotency-Key": idempotencyKey }, body: form },
      );
      return result.ok ? { ok: true, data: result.data.data } : result;
    },

    /** PATCH /v1/partner/vendors/{id}/attachments/{attachment_id}: files a saved file under another kind. */
    async updateAttachment(
      vendorId: string,
      attachmentId: string,
      kind: VendorFileKind,
    ): Promise<ApiResult<VendorAttachment>> {
      const result = await send<{ data: VendorAttachment }>(
        apiFetch,
        `${partnersPath("vendors")}/${encodeURIComponent(vendorId)}/attachments/${encodeURIComponent(attachmentId)}`,
        { method: "PATCH", headers: JSON_HEADERS, body: JSON.stringify({ kind }) },
      );
      return result.ok ? { ok: true, data: result.data.data } : result;
    },

    /** DELETE /v1/partner/vendors/{id}/attachments/{attachment_id} (204). */
    removeAttachment(vendorId: string, attachmentId: string): Promise<ApiResult> {
      return send(
        apiFetch,
        `${partnersPath("vendors")}/${encodeURIComponent(vendorId)}/attachments/${encodeURIComponent(attachmentId)}`,
        { method: "DELETE" },
      );
    },

    /** GET /v1/partner/categories: every page of one type, ordered by name. */
    categories(
      type: PartnerCategory["type"],
      signal?: AbortSignal,
    ): Promise<ApiResult<PartnerCategory[]>> {
      return allPages<PartnerCategory>("/v1/partner/categories", { type }, signal);
    },

    /** GET /v1/iam/users (IAM): the people of the company, for the salesperson picker. */
    users(signal?: AbortSignal): Promise<ApiResult<User[]>> {
      return allPages<User>("/v1/iam/users", {}, signal);
    },

    /** GET /v1/accounting/accounts (accounting): the accounts of one type, by code. */
    accounts(type: "expense" | "liability", signal?: AbortSignal): Promise<ApiResult<Account[]>> {
      return allPages<Account>("/v1/accounting/accounts", { type, sort: "code" }, signal);
    },

    /** GET /v1/iam/tenant (IAM): the company's base currency. */
    async baseCurrency(signal?: AbortSignal): Promise<ApiResult<string>> {
      const result = await send<{ data: { base_currency: string } }>(apiFetch, "/v1/iam/tenant", {
        signal,
      });
      return result.ok ? { ok: true, data: result.data.data.base_currency } : result;
    },

    /** GET /v1/ref/regions (reference-data): the regions under `parentId`, or the countries. */
    async regions(
      params: { parentId?: string; q?: string },
      signal?: AbortSignal,
    ): Promise<ApiResult<Region[]>> {
      const query = new URLSearchParams({ per_page: "100" });
      if (params.parentId) query.set("parent_id", params.parentId);
      if (params.q) query.set("q", params.q);
      const result = await send<{ data: Region[] }>(apiFetch, `/v1/ref/regions?${query}`, {
        signal,
      });
      return result.ok ? { ok: true, data: result.data.data } : result;
    },

    /** GET /v1/ref/regions (reference-data): every country, all pages (the phone picker). */
    countries(signal?: AbortSignal): Promise<ApiResult<Region[]>> {
      return allPages<Region>("/v1/ref/regions", {}, signal);
    },

    /** GET /v1/ref/regions/{id} with its parents, to restore a saved address. */
    async region(id: string, signal?: AbortSignal): Promise<ApiResult<Region>> {
      const query = new URLSearchParams({ include: "parent.parent.parent.parent" });
      const result = await send<{ data: Region }>(
        apiFetch,
        `/v1/ref/regions/${encodeURIComponent(id)}?${query}`,
        { signal },
      );
      return result.ok ? { ok: true, data: result.data.data } : result;
    },
  };
}

export type Client = ReturnType<typeof createClient>;
