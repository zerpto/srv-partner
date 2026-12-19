import type { ExtensionApiFetch } from "@zerpto/ui/extension";
import type {
  Account,
  Partner,
  PartnerCategory,
  PartnerContactInput,
  PartnerInput,
  PartnerKind,
  PartnerStatus,
  Region,
  User,
  VendorAttachment,
  VendorBankAccountInput,
  VendorFileKind,
} from "../api/types";

const json = (body: unknown, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { "Content-Type": "application/json" } });

const pagination = {
  page: 1,
  per_page: 25,
  total_items: 1,
  total_pages: 1,
  self: "",
  first: "",
  prev: null,
  next: null,
  last: "",
};

/** The countries the phone picker offers (the platform sends them with `calling_code`). */
const countries: Region[] = [
  ["ID", "Indonesia", "62"],
  ["SG", "Singapore", "65"],
  ["MY", "Malaysia", "60"],
  ["US", "United States", "1"],
].map(([code, name, calling], index) => ({
  id: `reg-0192f3a0-0000-7000-8000-00000000000${index}`,
  parent: null,
  depth: 0,
  level_label: "Country",
  code,
  name,
  postal_code: null,
  has_children: false,
  required_depth: null,
  calling_code: calling,
}));

const customer: Partner = {
  id: "cus-0191a8c2-7b3e-7c1d-9a52-4f6e8d2b1c07",
  code: "CUS-001",
  name: "PT Maju Jaya",
  email: "finance@majujaya.example",
  phone: "+62211234567",
  tax_id: "012345678901234",
  address: {
    line1: "Jl. Kebon Sirih No. 10",
    country: "ID",
    province: "DKI Jakarta",
    district: "Kota Administrasi Jakarta Pusat",
    sub_district: "Menteng",
    postal_code: "10310",
  },
  payment_terms_days: 30,
  category_id: "pct-0192f3b0-2a4e-7c61-9d83-5b1e7f0a3c24",
  category_name: "Retail",
  website: "majujaya.example",
  vat_registered: true,
  logo_url: null,
  notes: "Deliver to the back gate before 15:00.",
  credit_limit: "250000000.00",
  contacts: [
    {
      id: "ctc-0192f3bb-1a2c-7d4e-8f61-9b3c5d7e0a21",
      name: "Rina Wulandari",
      role: "finance",
      email: "rina@majujaya.example",
      phone: "+622157901240",
      primary: true,
    },
  ],
  salesperson_id: null,
  status: "active",
  created_by: "usr-0192f3d1-1111-7c1d-9a52-4f6e8d2b1c01",
  updated_by: "usr-0192f3d1-1111-7c1d-9a52-4f6e8d2b1c01",
  created_at: "2026-01-05T08:00:00Z",
  updated_at: "2026-01-05T08:00:00Z",
};

const vendor: Partner = {
  ...customer,
  id: "vnd-0191a8c2-7b3e-7c1d-9a52-4f6e8d2b1c08",
  code: "VND-001",
  name: "CV Sumber Makmur",
  category_id: "pct-0192f3b0-6d19-7a35-8c42-1f9b3e7d5a68",
  category_name: "Raw materials",
  nib: "9120001234567",
  delivery_terms: "DAP Cikarang",
  lead_time_days: 7,
  bank_accounts: [
    {
      id: "vba-0192f3c6-4c5e-7f69-b1a3-7d9f2a4c6e58",
      bank_name: "BCA",
      account_number: "555-0123-456",
      account_holder: "CV Sumber Makmur",
      primary: true,
    },
  ],
};

const categories: PartnerCategory[] = [
  { id: customer.category_id!, type: "customer", name: "Retail" },
  { id: vendor.category_id!, type: "vendor", name: "Raw materials" },
];

type Entry = { id: string; primary: boolean };

/** `entries` after adding or changing one; a new primary takes the flag from the others. */
function upsert<T extends Entry>(entries: T[], entry: T): T[] {
  const others = entries
    .filter((other) => other.id !== entry.id)
    .map((other) => (entry.primary ? { ...other, primary: false } : other));
  return [...others, entry];
}

/** The nested POST, PATCH and DELETE of contacts and bank accounts. */
function writeEntry<T extends Entry>(
  entries: T[],
  method: string,
  entryId: string | undefined,
  body: unknown,
): { entries: T[]; response: Response } {
  const existing = entries.find((entry) => entry.id === entryId);
  if (method !== "POST" && !existing) {
    return { entries, response: json({ error: { message: "Not found" } }, 404) };
  }
  if (method === "DELETE") {
    return {
      entries: entries.filter((entry) => entry !== existing),
      response: new Response(null, { status: 204 }),
    };
  }
  const entry = {
    ...existing,
    ...(body as Partial<T>),
    id: existing?.id ?? crypto.randomUUID(),
  } as T;
  return {
    entries: upsert(entries, entry),
    response: json({ data: entry, meta: {} }, method === "POST" ? 201 : 200),
  };
}

const users: User[] = [
  {
    id: "usr-0192f3d1-1111-7c1d-9a52-4f6e8d2b1c01",
    email: "dewi@zerpto.example",
    name: "Dewi Lestari",
    status: "active",
  },
];

const accounts: Record<string, Account[]> = {
  expense: [
    {
      id: "acc-0192f3d2-2222-7c1d-9a52-4f6e8d2b1c02",
      code: "6-1000",
      name: "Purchases",
      is_postable: true,
      status: "active",
    },
  ],
  liability: [
    {
      id: "acc-0192f3d2-3333-7c1d-9a52-4f6e8d2b1c03",
      code: "2-1000",
      name: "Accounts payable",
      is_postable: true,
      status: "active",
    },
  ],
};

/** The vendor's files; an upload adds to them until the page is reloaded. */
const attachments: Record<string, VendorAttachment[]> = {};

const records: Record<PartnerKind, Partner[]> = { customers: [customer], vendors: [vendor] };

/** The record a `POST` makes of its body. */
function created(kind: PartnerKind, body: PartnerInput): Partner {
  const now = new Date().toISOString();
  const withIds = (entries: (PartnerContactInput | VendorBankAccountInput)[] = []) =>
    entries.map((entry) => ({ ...entry, id: crypto.randomUUID() }));
  return {
    ...body,
    id: `${kind === "vendors" ? "vnd" : "cus"}-${crypto.randomUUID()}`,
    payment_terms_days: body.payment_terms_days ?? 30,
    vat_registered: body.vat_registered ?? true,
    category_name: categories.find((category) => category.id === body.category_id)?.name,
    contacts: withIds(body.contacts) as Partner["contacts"],
    bank_accounts:
      kind === "vendors" ? (withIds(body.bank_accounts) as Partner["bank_accounts"]) : undefined,
    status: "active",
    created_at: now,
    updated_at: now,
  };
}

/** The other services' documents of the two records, as their list endpoints answer them. */
const orderLine = { quantity: "100.00", unit_price: "52000.00" };

const documents: Record<string, Record<string, unknown>[]> = {
  "/v1/sales/orders": [
    {
      id: "so-0192f4a1-3c5d-7e62-8b94-2d7a5f1c9e30",
      number: "SO-2026-0012",
      customer_id: customer.id,
      status: "partially_delivered",
      order_date: "2026-11-02",
      delivery_date: "2026-11-16",
      currency: "IDR",
      total: "5200000.00",
      lines: [{ ...orderLine, delivered_quantity: "60.00" }],
    },
  ],
  "/v1/sales/deliveries": [
    {
      id: "dn-0192f4c3-7a1e-7d52-9b84-3c6e1f8a2d95",
      number: "DN-2026-0021",
      customer_id: customer.id,
      status: "posted",
      delivery_date: "2026-11-04",
    },
  ],
  "/v1/ar/invoices": [
    {
      id: "inv-0192f4b2-4d6e-7f73-9c05-3e8b6a2d0f41",
      number: "INV-2026-0031",
      customer_id: customer.id,
      status: "partially_paid",
      invoice_date: "2026-11-05",
      due_date: "2026-12-05",
      currency: "IDR",
      total: "3120000.00",
      amount_due: "1120000.00",
    },
  ],
  "/v1/ar/payments": [
    {
      id: "rcp-0192f4c3-5e7f-7a84-8d16-4f9c7b3e1a52",
      customer_id: customer.id,
      payment_date: "2026-11-20",
      currency: "IDR",
      amount: "2000000.00",
      method: "bank_transfer",
      reference: "TRX-88213",
    },
  ],
  "/v1/purchasing/orders": [
    {
      id: "po-0192f3d2-9c4e-7a63-b1d8-4e2f6a0c7d19",
      number: "PO-2026-0007",
      vendor_id: vendor.id,
      status: "received",
      order_date: "2026-10-28",
      expected_date: "2026-11-10",
      currency: "IDR",
      total: "5200000.00",
      lines: [{ ...orderLine, received_quantity: "100.00" }],
    },
  ],
  "/v1/purchasing/receipts": [
    {
      id: "gr-0192f3d8-6b2e-7a41-9c05-7e3d1f8a2b64",
      number: "GR-2026-0009",
      vendor_id: vendor.id,
      status: "posted",
      received_date: "2026-11-09",
    },
  ],
  "/v1/ap/invoices": [
    {
      id: "bil-0192f3e9-7c3f-7b52-8d16-8f4e2a9b3c75",
      number: "BILL-2026-0015",
      vendor_id: vendor.id,
      status: "posted",
      invoice_date: "2026-11-10",
      due_date: "2026-12-10",
      currency: "IDR",
      total: "5200000.00",
      amount_due: "5200000.00",
    },
  ],
  "/v1/ap/payments": [
    {
      id: "apy-0192f3fa-8d40-7c63-9e27-9a5f3b0c4d86",
      vendor_id: vendor.id,
      status: "draft",
      payment_date: "2026-12-01",
      currency: "IDR",
      amount: "5200000.00",
      method: null,
      reference: null,
    },
  ],
};

/**
 * Stands in for the platform API with a little canned data: one customer, one vendor, their
 * categories, one user and two accounts, their documents in other services, logos and vendor files. Writes change them until the page is reloaded; countries (no
 * regions below them: those answer `404`, so the address levels are typed).
 */
export const mockApiFetch: ExtensionApiFetch = async (path, init) => {
  const method = init?.method ?? "GET";
  const { pathname, searchParams } = new URL(path, "http://mock");
  const form = init?.body instanceof FormData ? init.body : undefined;
  const body: unknown = typeof init?.body === "string" ? JSON.parse(init.body) : undefined;
  if (method === "GET" && documents[pathname]) {
    const data = documents[pathname].filter(
      (row) =>
        row.customer_id === searchParams.get("customer_id") ||
        row.vendor_id === searchParams.get("vendor_id"),
    );
    return json({ data, meta: { pagination: { ...pagination, total_items: data.length } } });
  }
  if (method === "GET" && pathname === "/v1/partner/categories") {
    const type = searchParams.get("type");
    const data = categories.filter((category) => category.type === type);
    return json({ data, meta: { pagination } });
  }
  if (
    method === "GET" &&
    pathname === "/v1/ref/regions" &&
    !searchParams.get("parent_id") &&
    !searchParams.get("q")
  ) {
    return json({ data: countries, meta: { pagination } });
  }
  if (method === "GET" && pathname === "/v1/iam/users") {
    return json({ data: users, meta: { pagination } });
  }
  if (method === "GET" && pathname === "/v1/iam/tenant") {
    return json({ data: { base_currency: "IDR" }, meta: {} });
  }
  if (method === "GET" && pathname === "/v1/accounting/accounts") {
    const data = accounts[searchParams.get("type") ?? ""] ?? [];
    return json({ data, meta: { pagination } });
  }
  const files = /^\/v1\/partner\/vendors\/([^/]+)\/attachments(?:\/([^/]+))?$/.exec(pathname);
  if (files) {
    const [, vendorId, attachmentId] = files;
    const list = (attachments[vendorId] ??= []);
    if (method === "PATCH") {
      const file = list.find((other) => other.id === attachmentId);
      if (!file) return json({ error: { message: "Not found" } }, 404);
      file.kind = (body as { kind: VendorFileKind }).kind;
      return json({ data: file, meta: {} });
    }
    if (method === "DELETE") {
      attachments[vendorId] = list.filter((file) => file.id !== attachmentId);
      return new Response(null, { status: 204 });
    }
    if (method === "POST" && form) {
      const kind = String(form.get("kind")) as VendorFileKind;
      for (const file of form.getAll("files") as File[]) {
        list.unshift({
          id: `vnda-${crypto.randomUUID()}`,
          kind,
          filename: file.name,
          content_type: file.type,
          size: file.size,
          download_url: URL.createObjectURL(file),
          created_at: new Date().toISOString(),
        });
      }
      return json({ data: list, meta: { pagination } }, 201);
    }
    return json({ data: list, meta: { pagination } });
  }
  const logo = /^\/v1\/partner\/(customers|vendors)\/([^/]+)\/logo$/.exec(pathname);
  if (logo) {
    const one = records[logo[1] as PartnerKind].find((record) => record.id === logo[2]);
    if (!one) return json({ error: { message: "Not found" } }, 404);
    if (method === "PUT" && form) {
      one.logo_url = URL.createObjectURL(form.get("file") as File);
      return json({ data: one, meta: {} });
    }
    one.logo_url = null;
    return new Response(null, { status: 204 });
  }
  const nested =
    /^\/v1\/partner\/(customers|vendors)\/([^/]+)\/(contacts|bank-accounts)(?:\/([^/]+))?$/.exec(
      pathname,
    );
  if (nested) {
    const [, kind, id, list, entryId] = nested;
    const one = records[kind as PartnerKind].find((record) => record.id === id);
    if (!one) return json({ error: { message: "Not found" } }, 404);
    if (list === "contacts") {
      const written = writeEntry(one.contacts, method, entryId, body);
      one.contacts = written.entries;
      return written.response;
    }
    const written = writeEntry(one.bank_accounts ?? [], method, entryId, body);
    one.bank_accounts = written.entries;
    return written.response;
  }
  const lookup = /^\/v1\/partner\/(customers|vendors)\/lookup$/.exec(pathname);
  if (lookup && method === "GET") {
    const digits = (text: string | null | undefined) => (text ?? "").replace(/\D/g, "");
    const others = records[lookup[1] as PartnerKind].filter(
      (record) => record.id !== searchParams.get("exclude_id"),
    );
    const taxId = digits(searchParams.get("tax_id"));
    const code = searchParams.get("code");
    const hit = (record?: Partner) =>
      record
        ? { id: record.id, code: record.code, name: record.name, status: record.status }
        : null;
    return json({
      data: {
        tax_id: hit(taxId ? others.find((record) => digits(record.tax_id) === taxId) : undefined),
        code: hit(code ? others.find((record) => record.code === code) : undefined),
      },
      meta: {},
    });
  }
  const match = /^\/v1\/partner\/(customers|vendors)(?:\/([^/]+))?(\/restore)?$/.exec(pathname);
  if (match) {
    const [, resource, id, restore] = match;
    const kind = resource as PartnerKind;
    if (!id) {
      if (method === "POST") {
        const record = created(kind, body as PartnerInput);
        records[kind].push(record);
        return json({ data: record, meta: {} }, 201);
      }
      const status = searchParams.get("status");
      const q = searchParams.get("q")?.toLowerCase() ?? "";
      const data = records[kind].filter(
        (record) =>
          (!status || record.status === status) &&
          [record.code, record.name, record.email, record.tax_id].some((text) =>
            text?.toLowerCase().includes(q),
          ),
      );
      const count = (wanted?: PartnerStatus) =>
        records[kind].filter((record) => !wanted || record.status === wanted).length;
      const counts = { all: count(), active: count("active"), archived: count("archived") };
      return json({
        data,
        meta: { pagination: { ...pagination, total_items: data.length }, counts },
      });
    }
    const one = records[kind].find((record) => record.id === id);
    if (!one) return json({ error: { message: "Not found" } }, 404);
    const setStatus = (status: PartnerStatus) => {
      one.status = status;
    };
    if (method === "GET" && !restore) return json({ data: one, meta: {} });
    if (method === "PATCH" && !restore) {
      Object.assign(one, body);
      return json({ data: one, meta: {} });
    }
    if (method === "DELETE" && !restore) {
      setStatus("archived");
      return new Response(null, { status: 204 });
    }
    if (method === "POST" && restore) {
      setStatus("active");
      return json({ data: one, meta: {} });
    }
  }
  return json({ error: { message: "Not mocked" } }, 404);
};
