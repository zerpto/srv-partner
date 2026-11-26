import type { DocumentTab } from "./api/documents";
import type { PartnerKind } from "./api/types";
import { EXTENSION_KEY } from "./extension";

/** The permissions `manifest.yaml` declares. */
export const permissionKeys = [
  "customers.read",
  "customers.manage",
  "vendors.read",
  "vendors.manage",
  "categories.read",
  "categories.manage",
  "credit-limits.manage",
  "bank-accounts.manage",
].map((permission) => `zerpto.${EXTENSION_KEY}.${permission}`);

/**
 * What the user may do with customers or vendors, from the `permissions` the host passes. For
 * showing and hiding controls only; the API enforces access. `.manage` also reads.
 */
export function partnerAccess(permissions: readonly string[], kind: "customers" | "vendors") {
  const manage = permissions.includes(`zerpto.${EXTENSION_KEY}.${kind}.manage`);
  return {
    manage,
    read: manage || permissions.includes(`zerpto.${EXTENSION_KEY}.${kind}.read`),
  };
}

/**
 * Whether the user may create an order with the partner, in the order extension: a purchase order
 * with a vendor, a sales order with a customer. A company without that extension has no such keys.
 */
export function canCreateOrder(permissions: readonly string[], kind: "customers" | "vendors") {
  const resource = kind === "vendors" ? "purchasing" : "sales";
  return permissions.includes(`zerpto.order.${resource}.manage`);
}

/** Whether the user may list partner categories (the category filter of the lists). */
export function canReadCategories(permissions: readonly string[]) {
  return ["read", "manage"].some((action) =>
    permissions.includes(`zerpto.${EXTENSION_KEY}.categories.${action}`),
  );
}

/** Whether the user may add, change and remove a vendor's bank accounts. */
export function canManageBankAccounts(permissions: readonly string[]) {
  return permissions.includes(`zerpto.${EXTENSION_KEY}.bank-accounts.manage`);
}

/** Whether the user may set or change a credit limit. */
export function canManageCreditLimit(permissions: readonly string[]) {
  return permissions.includes(`zerpto.${EXTENSION_KEY}.credit-limits.manage`);
}

/** Per tab of the Documents card, the `{extension}.{resource}` whose read permission it needs. */
const DOCUMENT_ACCESS: Record<PartnerKind, [DocumentTab, string][]> = {
  customers: [
    ["order", "order.sales"],
    ["delivery", "fulfillment.sales"],
    ["invoice", "invoicing.ar"],
    ["payment", "payment.ar"],
  ],
  vendors: [
    ["purchaseOrder", "order.purchasing"],
    ["goodsReceipt", "fulfillment.purchasing"],
    ["bill", "invoicing.ap"],
    ["payment", "payment.ap"],
  ],
};

/**
 * The tabs of the Documents card the user may read (`.manage` also reads). A company without one of
 * those extensions has no such keys, so its tab is left out.
 */
export function documentTabs(permissions: readonly string[], kind: PartnerKind): DocumentTab[] {
  return DOCUMENT_ACCESS[kind]
    .filter(([, resource]) =>
      ["read", "manage"].some((level) => permissions.includes(`zerpto.${resource}.${level}`)),
    )
    .map(([tab]) => tab);
}
