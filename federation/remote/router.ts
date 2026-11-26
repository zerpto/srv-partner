import type { DocumentTab } from "./api/documents";
import { BASE_ROUTE } from "./extension";
import type { PartnerKind } from "./api/types";

export type Route =
  | { page: "list"; kind: PartnerKind }
  | { page: "create"; kind: PartnerKind }
  | { page: "view"; kind: PartnerKind; id: string }
  | { page: "edit"; kind: PartnerKind; id: string }
  | { page: "not-found" };

/** App paths of the extension's pages. Build every link with these. */
export const paths = {
  overview: BASE_ROUTE,
  list: (kind: PartnerKind) => `${BASE_ROUTE}/${kind}`,
  create: (kind: PartnerKind) => `${BASE_ROUTE}/${kind}/new`,
  partner: (kind: PartnerKind, id: string) => `${BASE_ROUTE}/${kind}/${encodeURIComponent(id)}`,
  edit: (kind: PartnerKind, id: string) => `${BASE_ROUTE}/${kind}/${encodeURIComponent(id)}/edit`,
};

/**
 * The order extension's new order with the partner already chosen (its
 * `federation/remote/router.ts`): a purchase order for a vendor, a sales order for a customer. Link
 * it only for a user who may create that order.
 */
export const newOrderPath = (kind: PartnerKind, partnerId: string) =>
  kind === "vendors"
    ? `/order/purchasing/new?vendor=${encodeURIComponent(partnerId)}`
    : `/order/sales/new?customer=${encodeURIComponent(partnerId)}`;

/**
 * A document's own page in the order, fulfillment, invoicing or payment extension (their
 * `federation/remote/router.ts`), by the id its API gives. Link it only for a user who may read it.
 */
export const documentPath = (kind: PartnerKind, tab: DocumentTab, documentId: string) => {
  const vendor = kind === "vendors";
  const pages: Record<DocumentTab, string> = {
    order: "/order/sales",
    delivery: "/fulfillment/deliveries",
    purchaseOrder: "/order/purchasing",
    goodsReceipt: "/fulfillment/receipts",
    invoice: "/invoicing/invoices",
    bill: "/invoicing/bills",
    payment: vendor ? "/payment/ap" : "/payment/ar",
  };
  return `${pages[tab]}/${encodeURIComponent(documentId)}`;
};

const KINDS: readonly string[] = ["customers", "vendors"];

/**
 * Which page the host's current pathname asks for. `/partner` itself opens the customers list, the
 * first menu entry.
 */
export function matchRoute(path: string): Route {
  const clean = path.replace(/\/+$/, "") || "/";
  if (clean === BASE_ROUTE) return { page: "list", kind: "customers" };
  if (!clean.startsWith(`${BASE_ROUTE}/`)) return { page: "not-found" };
  const [kind, id, action, ...rest] = clean.slice(BASE_ROUTE.length + 1).split("/");
  if (!KINDS.includes(kind) || rest.length > 0) return { page: "not-found" };
  const partnerKind = kind as PartnerKind;
  if (id === undefined) return { page: "list", kind: partnerKind };
  if (id === "new") {
    return action === undefined ? { page: "create", kind: partnerKind } : { page: "not-found" };
  }
  if (action === undefined) return { page: "view", kind: partnerKind, id: decodeURIComponent(id) };
  if (action === "edit") return { page: "edit", kind: partnerKind, id: decodeURIComponent(id) };
  return { page: "not-found" };
}
