/**
 * The wire shapes of `contract.openapi/specs/services/partner.yaml` (snake_case, as the API sends
 * them). Written by hand because `@zerpto/sdk` is not regenerated for partner yet: replace this
 * file and `client.ts` with the SDK's `CustomersApi`, `VendorsApi` and `RegionsApi` once it is.
 */

/** The two resources, as in the path: `/v1/partner/{kind}`. */
export type PartnerKind = "customers" | "vendors";

export type PartnerStatus = "active" | "archived";

/** `Address` of the spec. */
export type Address = {
  region_id?: string | null;
  line1?: string;
  line2?: string | null;
  country?: string | null;
  province?: string | null;
  district?: string | null;
  sub_district?: string | null;
  village?: string | null;
  postal_code?: string | null;
};

export type ContactRole =
  "purchasing" | "sales" | "finance" | "warehouse" | "delivery" | "management" | "other";

/** `PartnerContact`: a person to reach at the partner. */
export type PartnerContact = {
  id: string;
  name: string;
  role: ContactRole;
  email?: string | null;
  phone?: string | null;
  primary: boolean;
};

/** `VendorBankAccount`. */
export type VendorBankAccount = {
  id: string;
  bank_name: string;
  account_number: string;
  account_holder: string;
  primary: boolean;
};

/** `PartnerContactInput`; `PartnerContactUpdate` is any part of it. `null` clears email or phone. */
export type PartnerContactInput = {
  name: string;
  role: ContactRole;
  email: string | null;
  phone: string | null;
  primary: boolean;
};

/** `VendorBankAccountInput`; `VendorBankAccountUpdate` is any part of it. */
export type VendorBankAccountInput = Omit<VendorBankAccount, "id">;

/** `BusinessPartner`: the fields customers and vendors share. */
type BusinessPartner = {
  id: string;
  code: string;
  name: string;
  email?: string | null;
  phone?: string | null;
  /** NPWP. */
  tax_id?: string | null;
  /** Left out until an address has been set. */
  address?: Address;
  payment_terms_days: number;
  category_id?: string | null;
  category_name?: string | null;
  website?: string | null;
  vat_registered: boolean;
  /** Short-lived link; null without a logo or while the file service is down. */
  logo_url?: string | null;
  notes?: string | null;
  /** Decimal string in the base currency. Null is no limit, `"0.00"` no credit. */
  credit_limit?: string | null;
  contacts: PartnerContact[];
  status: PartnerStatus;
  created_at: string;
  updated_at: string;
  /** `usr-` id of the user who created it; null for an API key or an old record. No name comes with it. */
  created_by?: string | null;
  /** `usr-` id of the user who last changed it; null as above. */
  updated_by?: string | null;
};

/** What only a `Customer` has. */
type CustomerFields = {
  /** `usr-` id of IAM. */
  salesperson_id?: string | null;
  /**
   * Not served yet (IAM has no call that names a user for the partner service): the screens use
   * it when it comes, and otherwise look the name up in IAM's user list.
   */
  salesperson_name?: string | null;
};

/** What only a `Vendor` has. */
type VendorFields = {
  nib?: string | null;
  delivery_terms?: string | null;
  lead_time_days?: number | null;
  /** `tax-` and `acc-` ids of other services; no names come with them. */
  withholding_tax_rate_id?: string | null;
  default_expense_account_id?: string | null;
  default_payable_account_id?: string | null;
  bank_accounts?: VendorBankAccount[];
};

/** A customer (`cus-` id) or a vendor (`vnd-` id). */
export type Partner = BusinessPartner & CustomerFields & VendorFields;

/** `PartnerCategory`. */
export type PartnerCategory = {
  id: string;
  type: "customer" | "vendor";
  name: string;
};

/**
 * `CustomerInput` / `VendorInput`. The server ignores what the other kind has. `credit_limit`
 * needs `credit-limits.manage`, `bank_accounts` needs `bank-accounts.manage`.
 */
export type PartnerInput = {
  code: string;
  name: string;
  email?: string | null;
  phone?: string | null;
  tax_id?: string | null;
  address?: Address;
  payment_terms_days?: number;
  category_id?: string | null;
  website?: string | null;
  vat_registered?: boolean;
  notes?: string | null;
  credit_limit?: string | null;
  salesperson_id?: string | null;
  nib?: string | null;
  delivery_terms?: string | null;
  lead_time_days?: number | null;
  default_expense_account_id?: string | null;
  default_payable_account_id?: string | null;
  contacts?: PartnerContactInput[];
  bank_accounts?: VendorBankAccountInput[];
};

/**
 * `CustomerUpdate` / `VendorUpdate`: only what is sent changes; `null` clears an optional field.
 * Contacts and bank accounts have their own calls.
 */
export type PartnerUpdate = Partial<Omit<PartnerInput, "contacts" | "bank_accounts">>;

/** The kinds of file a vendor keeps (`VendorAttachment.kind`). */
export type VendorFileKind =
  "tax_registration" | "business_license" | "bank_letter" | "contract" | "price_list" | "other";

/** `VendorAttachment`: a document kept on a vendor. */
export type VendorAttachment = {
  /** `vnda-` id. */
  id: string;
  kind: VendorFileKind;
  filename: string;
  content_type: string;
  /** Bytes. */
  size: number;
  /** Short-lived link; null while the file service is down. */
  download_url: string | null;
  created_by?: string | null;
  created_at: string;
};

/** The parts of IAM's `User` the salesperson picker shows. */
export type User = {
  id: string;
  email: string;
  /** Null while the user is `invited`. */
  name: string | null;
  status: "invited" | "active" | "deactivated";
};

/** The parts of accounting's `Account` the account pickers use. */
export type Account = {
  id: string;
  code: string;
  name: string;
  is_postable: boolean;
  status: string;
};

/** `PageListMeta.pagination`. */
export type Pagination = {
  page: number;
  per_page: number;
  total_items: number;
  total_pages: number;
  self: string;
  first: string;
  prev: string | null;
  next: string | null;
  last: string;
};

/** `PartnerListMeta.counts`: the tenant's records by status, whatever the filters of the list. */
export type StatusCounts = { all: number; active: number; archived: number };

/** `PartnerListMeta`: the `meta` of the customer and vendor lists. */
export type PartnerListMeta = { pagination: Pagination; counts: StatusCounts };

/** `PartnerLookupHit`: the record that already uses a tax ID or a code. */
export type PartnerLookupHit = {
  id: string;
  code: string;
  name: string;
  status: PartnerStatus;
};

/** `PartnerLookup`: each field is null when the value was not asked or nobody uses it. */
export type PartnerLookup = {
  tax_id: PartnerLookupHit | null;
  code: PartnerLookupHit | null;
};

/** `Region` of the reference-data spec (`GET /v1/ref/regions`). */
export type Region = {
  id: string;
  parent?: Region | null;
  depth: number;
  level_label: string;
  code: string;
  name: string;
  postal_code: string | null;
  has_children: boolean;
  required_depth: number | null;
  /** Calling code, digits only (`"62"`). Set only on countries. */
  calling_code?: string | null;
};

/** The orders the list offers; `-` in front is descending. */
export type PartnerSort = `${"" | "-"}${"code" | "name" | "created_at"}`;

export type ListParams = {
  status?: PartnerStatus;
  q?: string;
  categoryId?: string;
  sort?: PartnerSort;
  page: number;
  perPage: number;
};
