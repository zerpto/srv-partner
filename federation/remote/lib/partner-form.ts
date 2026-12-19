import type { PhoneCountry } from "@zerpto/ui";
import type {
  ContactRole,
  Partner,
  PartnerContact,
  PartnerContactInput,
  PartnerInput,
  PartnerKind,
  PartnerUpdate,
  VendorBankAccount,
  VendorBankAccountInput,
} from "../api/types";
import type { Messages } from "../messages";
import {
  addressFromApi,
  addressToBody,
  type AddressValue,
  emptyAddress,
  isAddressStarted,
  sameAddress,
} from "./address";
import { sortBankAccounts, sortContacts } from "./entries";
import { phoneError, phoneParts, type PhoneValue, phoneToApi, samePhone } from "./phone";

/** A row of the contacts table. `id` is null until the API has it. */
export type ContactRow = PhoneValue & {
  /** Stable key of the row on this page. */
  uid: string;
  id: string | null;
  name: string;
  role: ContactRole;
  email: string;
  primary: boolean;
};

/** A row of the bank accounts table. */
export type BankRow = {
  uid: string;
  id: string | null;
  bank: string;
  number: string;
  holder: string;
  primary: boolean;
};

/** The fields of the customer and vendor form, as typed. Each kind uses its own part. */
export type PartyValues = PhoneValue & {
  code: string;
  name: string;
  categoryId: string;
  email: string;
  website: string;
  taxId: string;
  vatRegistered: boolean;
  address: AddressValue;
  contacts: ContactRow[];
  paymentTermsDays: number;
  /** Empty means no limit; "0" means no credit. */
  creditLimit: string;
  notes: string;
  salespersonId: string;
  nib: string;
  deliveryTerms: string;
  leadTimeDays: string;
  expenseAccountId: string;
  payableAccountId: string;
  bankAccounts: BankRow[];
};

/** A problem per field: a field name, or `contacts.{uid}.{field}`, `address.{field}`. */
export type PartyErrors = Record<string, string>;

/** The roles a new contact is offered, the first one preselected. */
export const CONTACT_ROLES: Record<PartnerKind, ContactRole[]> = {
  customers: ["purchasing", "finance", "warehouse"],
  vendors: ["sales", "finance", "delivery"],
};

export const blankParty = (): PartyValues => ({
  code: "",
  name: "",
  categoryId: "",
  email: "",
  phone: "",
  phoneCountry: "",
  website: "",
  taxId: "",
  vatRegistered: true,
  address: emptyAddress,
  contacts: [],
  paymentTermsDays: 30,
  creditLimit: "",
  notes: "",
  salespersonId: "",
  nib: "",
  deliveryTerms: "",
  leadTimeDays: "",
  expenseAccountId: "",
  payableAccountId: "",
  bankAccounts: [],
});

export const contactRow = (contact: PartnerContact): ContactRow => ({
  uid: contact.id,
  id: contact.id,
  name: contact.name,
  role: contact.role,
  email: contact.email ?? "",
  phone: contact.phone ?? "",
  phoneCountry: "",
  primary: contact.primary,
});

export const bankRow = (account: VendorBankAccount): BankRow => ({
  uid: account.id,
  id: account.id,
  bank: account.bank_name,
  number: account.account_number,
  holder: account.account_holder,
  primary: account.primary,
});

export function partnerToValues(partner: Partner): PartyValues {
  return {
    code: partner.code,
    name: partner.name,
    categoryId: partner.category_id ?? "",
    email: partner.email ?? "",
    phone: partner.phone ?? "",
    // Not split here: the countries may not be loaded yet. `phoneParts` splits it when shown.
    phoneCountry: "",
    website: partner.website ?? "",
    taxId: partner.tax_id ?? "",
    vatRegistered: partner.vat_registered,
    address: addressFromApi(partner.address),
    contacts: sortContacts(partner.contacts).map(contactRow),
    paymentTermsDays: partner.payment_terms_days,
    // As the API sends it ("250000000.00"): the money field shows it, and an untouched one is not a change.
    creditLimit: partner.credit_limit ?? "",
    notes: partner.notes ?? "",
    salespersonId: partner.salesperson_id ?? "",
    nib: partner.nib ?? "",
    deliveryTerms: partner.delivery_terms ?? "",
    leadTimeDays: partner.lead_time_days == null ? "" : String(partner.lead_time_days),
    expenseAccountId: partner.default_expense_account_id ?? "",
    payableAccountId: partner.default_payable_account_id ?? "",
    bankAccounts: sortBankAccounts(partner.bank_accounts ?? []).map(bankRow),
  };
}

export const digitsOf = (value: string) => value.replace(/\D/g, "");

const EMAIL = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
const WEBSITE = /^(https?:\/\/)?[\w-]+(\.[\w-]+)+(\/\S*)?$/;

/**
 * What is wrong with `values`, in the user's language. Empty when they can be sent. `saved` is the
 * record being edited: an address that was not touched is not checked. Bank accounts the user
 * cannot change are not checked either: they are not sent.
 */
export function validateParty(
  kind: PartnerKind,
  values: PartyValues,
  t: Messages["validation"],
  {
    saved,
    bankAccounts,
    countries,
  }: { saved?: PartyValues; bankAccounts: boolean; countries: PhoneCountry[] },
): PartyErrors {
  const errors: PartyErrors = {};
  const check = (key: string, value: string, pattern: RegExp, message: string) => {
    if (value.trim() && !pattern.test(value.trim())) errors[key] = message;
  };
  if (!values.code.trim()) errors.code = t.codeRequired;
  if (!values.name.trim()) errors.name = t.nameRequired;
  check("email", values.email, EMAIL, t.emailInvalid);
  // A number nobody changed is old data and is not checked: it is not sent either.
  if (!saved || !samePhone(values, saved)) {
    const { country, number } = phoneParts(values, countries);
    const problem = phoneError(country, number, countries, t);
    if (problem) errors.phone = problem;
  }
  check("website", values.website, WEBSITE, t.websiteInvalid);
  if (values.taxId.trim() && ![15, 16].includes(digitsOf(values.taxId).length)) {
    errors.taxId = t.taxIdInvalid;
  }
  check("creditLimit", values.creditLimit, /^\d+(\.\d{1,2})?$/, t.amountInvalid);

  for (const row of values.contacts) {
    const key = `contacts.${row.uid}`;
    if (!row.name.trim()) errors[`${key}.name`] = t.nameRequired;
    check(`${key}.email`, row.email, EMAIL, t.emailInvalid);
    const before = saved?.contacts.find((other) => other.uid === row.uid);
    if (!before || !samePhone(row, before)) {
      const { country, number } = phoneParts(row, countries);
      const problem = phoneError(country, number, countries, t);
      if (problem) errors[`${key}.phone`] = problem;
    }
  }

  if (kind === "vendors") {
    check("nib", values.nib, /^\d{13}$/, t.nibInvalid);
    check("leadTimeDays", values.leadTimeDays, /^\d{1,3}$/, t.leadTimeInvalid);
    for (const row of bankAccounts ? values.bankAccounts : []) {
      const key = `bankAccounts.${row.uid}`;
      if (!row.bank.trim()) errors[`${key}.bank`] = t.required;
      if (!/^[0-9][0-9 -]{3,}$/.test(row.number.trim())) errors[`${key}.number`] = t.required;
      if (!row.holder.trim()) errors[`${key}.holder`] = t.required;
    }
  }

  const address = values.address;
  const touched = !saved || !sameAddress(address, saved.address);
  if (touched && isAddressStarted(address)) {
    if (!address.country.trim()) errors["address.country"] = t.addressCountryRequired;
    if (address.incompleteLevel) {
      errors[`address.${address.incompleteLevel}`] = t.addressPickLevel;
    }
  }
  return errors;
}

export const contactInput = (row: ContactRow, countries: PhoneCountry[]): PartnerContactInput => ({
  name: row.name.trim(),
  role: row.role,
  email: row.email.trim() || null,
  phone: phoneToApi(row, countries),
  primary: row.primary,
});

export const bankInput = (row: BankRow): VendorBankAccountInput => ({
  bank_name: row.bank.trim(),
  account_number: row.number.trim(),
  account_holder: row.holder.trim(),
  primary: row.primary,
});

/** The fields of a record as the API takes them, empty ones as `null`. Contacts not included. */
function recordFields(
  kind: PartnerKind,
  values: PartyValues,
  countries: PhoneCountry[],
): PartnerUpdate {
  const text = (value: string) => value.trim() || null;
  const shared: PartnerUpdate = {
    code: values.code.trim(),
    name: values.name.trim(),
    category_id: values.categoryId || null,
    email: text(values.email),
    phone: phoneToApi(values, countries),
    website: text(values.website),
    tax_id: text(values.taxId),
    vat_registered: values.vatRegistered,
    payment_terms_days: values.paymentTermsDays,
    credit_limit: text(values.creditLimit),
    notes: text(values.notes),
  };
  if (kind === "customers") return { ...shared, salesperson_id: values.salespersonId || null };
  const leadTime = values.leadTimeDays.trim();
  return {
    ...shared,
    nib: text(values.nib),
    delivery_terms: text(values.deliveryTerms),
    lead_time_days: leadTime ? Number(leadTime) : null,
    default_expense_account_id: values.expenseAccountId || null,
    default_payable_account_id: values.payableAccountId || null,
  };
}

/**
 * The body of a create. Empty optional fields are left out. The credit limit and the bank accounts
 * are sent only by who may set them.
 */
export function createBody(
  kind: PartnerKind,
  values: PartyValues,
  may: { creditLimit: boolean; bankAccounts: boolean },
  countries: PhoneCountry[],
): PartnerInput {
  const fields = Object.fromEntries(
    Object.entries(recordFields(kind, values, countries)).filter(([, value]) => value !== null),
  ) as PartnerInput;
  if (!may.creditLimit) delete fields.credit_limit;
  return {
    ...fields,
    address: addressToBody(values.address),
    ...(values.contacts.length
      ? { contacts: values.contacts.map((row) => contactInput(row, countries)) }
      : {}),
    ...(kind === "vendors" && may.bankAccounts && values.bankAccounts.length
      ? { bank_accounts: values.bankAccounts.map(bankInput) }
      : {}),
  };
}

/**
 * Only what the user changed (`PATCH`). Emptying an optional field sends `null`, which clears it
 * (the API tells "left out" from "null").
 */
export function updateBody(
  kind: PartnerKind,
  values: PartyValues,
  saved: PartyValues,
  may: { creditLimit: boolean },
  countries: PhoneCountry[],
): PartnerUpdate {
  const before = recordFields(kind, saved, countries);
  const update = Object.fromEntries(
    Object.entries(recordFields(kind, values, countries)).filter(
      ([key, value]) => key !== "phone" && value !== before[key as keyof PartnerUpdate],
    ),
  ) as PartnerUpdate;
  // An old number nobody touched is not sent, so the API never sees its old format.
  if (!samePhone(values, saved)) update.phone = phoneToApi(values, countries);
  if (!may.creditLimit) delete update.credit_limit;
  if (!sameAddress(values.address, saved.address)) {
    const address = addressToBody(values.address);
    if (address) update.address = address;
  }
  return update;
}

const FIELDS: Record<string, string> = {
  code: "code",
  name: "name",
  category_id: "categoryId",
  email: "email",
  phone: "phone",
  website: "website",
  tax_id: "taxId",
  payment_terms_days: "paymentTermsDays",
  credit_limit: "creditLimit",
  notes: "notes",
  salesperson_id: "salespersonId",
  nib: "nib",
  delivery_terms: "deliveryTerms",
  lead_time_days: "leadTimeDays",
  default_expense_account_id: "expenseAccountId",
  default_payable_account_id: "payableAccountId",
  "address.country": "address.country",
  "address.province": "address.province",
  "address.district": "address.district",
  "address.sub_district": "address.subDistrict",
  "address.village": "address.village",
  "address.postal_code": "address.postalCode",
  "address.line1": "address.line1",
  "address.line2": "address.line2",
  // A region problem shows under the country, the one picker that is always there.
  "address.region_id": "address.country",
};

export const CONTACT_FIELDS: Record<string, string> = {
  name: "name",
  role: "role",
  email: "email",
  phone: "phone",
};

export const BANK_FIELDS: Record<string, string> = {
  bank_name: "bank",
  account_number: "number",
  account_holder: "holder",
};

/**
 * The form key a 422's request field belongs on (`contacts[0].email` is a row of the table), or
 * undefined when the form has no place for it.
 */
export function errorKeyOf(field: string | null, values: PartyValues): string | undefined {
  if (!field) return undefined;
  const nested = /^(contacts|bank_accounts)(?:\[(\d+)\]|\.(\d+))\.(\w+)$/.exec(field);
  if (!nested) return FIELDS[field];
  const [, list, bracketed, dotted, name] = nested;
  const index = Number(bracketed ?? dotted);
  const contacts = list === "contacts";
  const row = contacts ? values.contacts[index] : values.bankAccounts[index];
  const key = (contacts ? CONTACT_FIELDS : BANK_FIELDS)[name];
  return row && key ? `${contacts ? "contacts" : "bankAccounts"}.${row.uid}.${key}` : undefined;
}
