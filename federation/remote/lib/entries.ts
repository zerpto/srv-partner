import type { PartnerContact, VendorBankAccount } from "../api/types";

const primaryFirst = <T extends { primary: boolean }>(a: T, b: T) =>
  Number(b.primary) - Number(a.primary);

/** The order of the API: the primary one first, then by name. */
export function sortContacts(contacts: PartnerContact[]) {
  return [...contacts].sort((a, b) => primaryFirst(a, b) || a.name.localeCompare(b.name));
}

/** The order of the API: the primary one first, then by bank name. */
export function sortBankAccounts(accounts: VendorBankAccount[]) {
  return [...accounts].sort((a, b) => primaryFirst(a, b) || a.bank_name.localeCompare(b.bank_name));
}
