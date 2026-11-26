/**
 * The documents other services hold with a partner, for the view page: read only, one page at a
 * time. The wire types are typed by hand from `contract.openapi/specs/services/{order,fulfillment,
 * invoicing,payment}.yaml` and hold only the fields the services send today (see `todo.md`).
 *
 * Every list is filtered by `customer_id` or `vendor_id`. A service that does not apply the filter
 * would answer with every partner's documents, so check its code before adding a list here.
 */
import type { ExtensionApiFetch } from "@zerpto/ui/extension";
import { today } from "@zerpto/ui/extension-kit";
import { progressShare } from "../lib/progress";
import { type ApiResult, type Listed, send } from "./result";
import type { Pagination, PartnerKind } from "./types";

export type DocumentTab =
  "order" | "delivery" | "purchaseOrder" | "goodsReceipt" | "invoice" | "bill" | "payment";

/** One row of any tab; what a kind of document does not have is `null`. */
export type DocumentRow = {
  id: string;
  /** Payments have no number. */
  number: string | null;
  date: string;
  /** The API's status, or `overdue`: an open invoice or bill past its due date. */
  status: string;
  /** The expected date of an order, the due date of an invoice or bill. */
  due: string | null;
  /** Share received (purchase order) or delivered (sales order), 0 to 1. */
  progress: number | null;
  currency: string | null;
  /** The total of an order, invoice or bill; the amount of a payment. */
  total: string | null;
  /** Still to be received or paid on a posted invoice or bill. */
  open: string | null;
  method: string | null;
  reference: string | null;
};

const EMPTY = {
  number: null,
  due: null,
  progress: null,
  currency: null,
  total: null,
  open: null,
  method: null,
  reference: null,
};

type OrderLine = {
  quantity: string;
  unit_price: string;
  delivered_quantity?: string;
  received_quantity?: string;
};

type Order = {
  id: string;
  number: string;
  status: string;
  order_date: string;
  delivery_date?: string | null;
  expected_date?: string | null;
  currency: string;
  total: string;
  lines: OrderLine[];
};

type Receipt = { id: string; number: string; status: string; received_date: string };

type Delivery = { id: string; number: string; status: string; delivery_date: string };

type Invoice = {
  id: string;
  number: string;
  status: string;
  invoice_date: string;
  due_date: string;
  currency: string;
  total: string;
  amount_due: string;
};

type Payment = {
  id: string;
  /** Customer payments have none: they are posted when recorded. */
  status?: string;
  payment_date: string;
  currency: string;
  amount: string;
  method?: string | null;
  reference?: string | null;
};

function orderRow(order: Order, expected: string | null | undefined, done: keyof OrderLine) {
  return {
    ...EMPTY,
    id: order.id,
    number: order.number,
    date: order.order_date,
    status: order.status,
    due: expected ?? null,
    progress: progressShare(
      order.lines.map((line) => ({
        quantity: line.quantity,
        unit_price: line.unit_price,
        done: line[done],
      })),
    ),
    currency: order.currency,
    total: order.total,
  };
}

function invoiceRow(invoice: Invoice): DocumentRow {
  const posted = invoice.status === "posted" || invoice.status === "partially_paid";
  const overdue = posted && invoice.due_date < today() && /[1-9]/.test(invoice.amount_due);
  return {
    ...EMPTY,
    id: invoice.id,
    number: invoice.number,
    date: invoice.invoice_date,
    status: overdue ? "overdue" : invoice.status,
    due: invoice.due_date,
    currency: invoice.currency,
    total: invoice.total,
    // A draft or void document owes nothing yet or any more.
    open: posted || invoice.status === "paid" ? invoice.amount_due : null,
  };
}

function paymentRow(payment: Payment): DocumentRow {
  return {
    ...EMPTY,
    id: payment.id,
    date: payment.payment_date,
    status: payment.status ?? "posted",
    currency: payment.currency,
    total: payment.amount,
    method: payment.method ?? null,
    reference: payment.reference ?? null,
  };
}

type Source = { path: string; sort: string; row: (raw: unknown) => DocumentRow };

/** `sort` is the newest document date first: a value the service accepts. */
function source<T>(path: string, sort: string, row: (raw: T) => DocumentRow): Source {
  return { path, sort, row: row as (raw: unknown) => DocumentRow };
}

const SOURCES: Record<PartnerKind, Partial<Record<DocumentTab, Source>>> = {
  customers: {
    order: source<Order>("/v1/sales/orders", "-order_date", (order) =>
      orderRow(order, order.delivery_date, "delivered_quantity"),
    ),
    // A fulfillment older than its `customer_id` filter ignores it and would list every customer's
    // deliveries: it must be deployed before this.
    delivery: source<Delivery>("/v1/sales/deliveries", "-delivery_date", (delivery) => ({
      ...EMPTY,
      id: delivery.id,
      number: delivery.number,
      date: delivery.delivery_date,
      status: delivery.status,
    })),
    invoice: source<Invoice>("/v1/ar/invoices", "-invoice_date", invoiceRow),
    payment: source<Payment>("/v1/ar/payments", "-payment_date", paymentRow),
  },
  vendors: {
    purchaseOrder: source<Order>("/v1/purchasing/orders", "-order_date", (order) =>
      orderRow(order, order.expected_date, "received_quantity"),
    ),
    goodsReceipt: source<Receipt>("/v1/purchasing/receipts", "-received_date", (receipt) => ({
      ...EMPTY,
      id: receipt.id,
      number: receipt.number,
      date: receipt.received_date,
      status: receipt.status,
    })),
    bill: source<Invoice>("/v1/ap/invoices", "-invoice_date", invoiceRow),
    payment: source<Payment>("/v1/ap/payments", "-payment_date", paymentRow),
  },
};

export type DocumentList = { rows: DocumentRow[]; total: number; totalPages: number };

/**
 * One page of a tab. Never throws: an answer that is not what the contract says is an error of that
 * tab, not of the page.
 */
export async function listDocuments(
  apiFetch: ExtensionApiFetch,
  kind: PartnerKind,
  tab: DocumentTab,
  partnerId: string,
  page: number,
  signal?: AbortSignal,
): Promise<ApiResult<DocumentList>> {
  const failed = { ok: false, code: "api_error", message: "" } as const;
  const from = SOURCES[kind][tab];
  if (!from) return failed;
  const query = new URLSearchParams({
    [kind === "vendors" ? "vendor_id" : "customer_id"]: partnerId,
    sort: from.sort,
    page: String(page),
    per_page: "25",
  });
  try {
    const result = await send<Listed<unknown, { pagination: Pagination }>>(
      apiFetch,
      `${from.path}?${query}`,
      { signal },
    );
    if (!result.ok) return result;
    const { data, meta } = result.data;
    return {
      ok: true,
      data: {
        rows: data.map(from.row),
        total: meta.pagination.total_items,
        totalPages: meta.pagination.total_pages,
      },
    };
  } catch {
    return failed;
  }
}
