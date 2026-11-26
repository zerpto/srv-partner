import { ListBulletIcon } from "@heroicons/react/20/solid";
import {
  Badge,
  type Column,
  DataTable,
  DocCard,
  EmptyState,
  ProgressBar,
  SegmentedControl,
  TextLink,
} from "@zerpto/ui";
import { formatDate, useUrlParam } from "@zerpto/ui/extension-kit";
import type { DocumentRow, DocumentTab } from "../../api/documents";
import type { PartnerKind } from "../../api/types";
import { useDocuments } from "../../api/use-documents";
import { useHost } from "../../host";
import { formatMoney } from "../../lib/format";
import { documentTabs } from "../../permissions";
import { documentPath } from "../../router";

const NONE = "—";
/** The gutters of a table inside a card, and no sidebar to freeze a column against. */
const TABLE_BODY =
  "overflow-clip rounded-b-xl [--gutter:1.25rem] [--row-start:1.25rem] [--shell-rail:0px]";

const TONES: Record<string, "neutral" | "brand" | "success" | "warning"> = {
  draft: "neutral",
  pending_approval: "warning",
  approved: "success",
  confirmed: "success",
  partially_received: "brand",
  partially_delivered: "brand",
  received: "success",
  delivered: "success",
  invoiced: "success",
  closed: "neutral",
  posted: "brand",
  partially_paid: "warning",
  paid: "success",
  overdue: "warning",
  cancelled: "neutral",
  void: "neutral",
};

/**
 * Every document other services hold with this partner, one stage at a time, the open stage kept
 * in `?tab=` so a link or a reload opens it again. A stage the user may not read is left out, and
 * the card with it when none is left.
 */
export function DocumentsCard({ kind, partnerId }: { kind: PartnerKind; partnerId: string }) {
  const { permissions } = useHost();
  const tabs = documentTabs(permissions, kind);
  return tabs.length > 0 && <Documents kind={kind} partnerId={partnerId} tabs={tabs} />;
}

function Documents({
  kind,
  partnerId,
  tabs,
}: {
  kind: PartnerKind;
  partnerId: string;
  tabs: DocumentTab[];
}) {
  const host = useHost();
  const { locale } = host;
  const t = host.t.documents;
  const vendor = kind === "vendors";
  const [tab, setTab] = useUrlParam(host, "tab", tabs[0], tabs);
  const list = useDocuments(kind, tab, partnerId);

  const statuses: Record<string, string> = t.statuses;
  const methods: Record<string, string> = t.methods;
  const day = (value: string | null) => (value ? formatDate(value, locale) : NONE);
  const money = (value: string | null, row: DocumentRow) =>
    value === null ? NONE : formatMoney(value, row.currency ?? undefined, locale);
  const amount = (value: string | null, row: DocumentRow, danger = false) => (
    <span
      className={
        danger
          ? "text-danger-700 dark:text-danger-400 font-medium"
          : "font-medium text-zinc-900 dark:text-white"
      }
    >
      {money(value, row)}
    </span>
  );
  const badge = (row: DocumentRow) => (
    <Badge tone={TONES[row.status] ?? "neutral"} dot>
      {statuses[row.status] ?? row.status}
    </Badge>
  );
  const progress = (value: number | null, label: string) =>
    value === null ? (
      NONE
    ) : (
      <span className="flex items-center gap-2">
        <ProgressBar value={value} label={label} className="w-16" />
        <span className="text-xs text-zinc-500 tabular-nums">{Math.floor(value * 100)}%</span>
      </span>
    );

  // Payments have no number: their date leads the row and opens them.
  const numbered = tab !== "payment";
  const first: Column<DocumentRow> = {
    id: "number",
    header: numbered ? t.cols.number : t.cols.date,
    frozen: true,
    cell: (row) => (
      <>
        <TextLink
          href={documentPath(kind, tab, row.id)}
          className="font-mono font-medium text-zinc-900 dark:text-white"
        >
          {numbered ? (row.number ?? NONE) : day(row.date)}
        </TextLink>
        {/* Below lg the date and status columns are hidden: they move under the number. */}
        <span className="mt-0.5 flex items-center gap-2 text-xs text-zinc-500 lg:hidden dark:text-zinc-400">
          {numbered && day(row.date)}
          {badge(row)}
        </span>
      </>
    ),
  };
  const date: Column<DocumentRow> = {
    id: "date",
    header: t.cols.date,
    hideBelow: "lg",
    cell: (row) => day(row.date),
  };
  const status: Column<DocumentRow> = {
    id: "status",
    header: t.cols.status,
    hideBelow: "lg",
    cell: badge,
  };
  const total: Column<DocumentRow> = {
    id: "total",
    header: t.cols.total,
    align: "right",
    cell: (row) => amount(row.total, row),
  };
  const due: Column<DocumentRow> = {
    id: "due",
    header: t.cols.due,
    hideBelow: "md",
    cell: (row) => day(row.due),
  };
  const open: Column<DocumentRow> = {
    id: "open",
    header: vendor ? t.cols.toPay : t.cols.toReceive,
    align: "right",
    cell: (row) => amount(row.open, row, row.status === "overdue"),
  };
  const method: Column<DocumentRow> = {
    id: "method",
    header: t.cols.method,
    hideBelow: vendor ? "xl" : "lg",
    cell: (row) => (row.method ? (methods[row.method] ?? row.method) : NONE),
  };

  const extra: Record<DocumentTab, Column<DocumentRow>[]> = {
    order: [
      {
        id: "expected",
        header: t.cols.expectedDelivery,
        hideBelow: "xl",
        cell: (row) => day(row.due),
      },
      {
        id: "delivered",
        header: t.cols.delivered,
        hideBelow: "md",
        cell: (row) => progress(row.progress, t.cols.delivered),
      },
      total,
    ],
    purchaseOrder: [
      {
        id: "expected",
        header: t.cols.expectedArrival,
        hideBelow: "xl",
        cell: (row) => day(row.due),
      },
      {
        id: "received",
        header: t.cols.received,
        hideBelow: "md",
        cell: (row) => progress(row.progress, t.cols.received),
      },
      total,
    ],
    delivery: [],
    goodsReceipt: [],
    invoice: [due, { ...total, hideBelow: "sm", cell: (row) => money(row.total, row) }, open],
    bill: [due, { ...total, hideBelow: "sm", cell: (row) => money(row.total, row) }, open],
    payment: [
      method,
      ...(vendor
        ? []
        : [
            {
              id: "reference",
              header: t.cols.reference,
              hideBelow: "xl" as const,
              cell: (row: DocumentRow) => row.reference || NONE,
            },
          ]),
      { ...total, header: vendor ? t.cols.amountPaid : t.cols.amountReceived },
    ],
  };

  const label = (stage: DocumentTab) =>
    stage === "payment" && !vendor ? t.tabs.customerPayment : t.tabs[stage];

  return (
    <DocCard
      title={t.title}
      subtitle={vendor ? t.vendorsNote : t.customersNote}
      bodyClassName={TABLE_BODY}
    >
      <DataTable
        list={list}
        columns={[first, ...(numbered ? [date] : []), status, ...extra[tab]]}
        rowKey={(row) => row.id}
        empty={<EmptyState icon={ListBulletIcon} title={t.empty} />}
        filters={
          <SegmentedControl
            label={t.title}
            size="sm"
            value={tab}
            onChange={setTab}
            options={tabs.map((stage) => ({
              value: stage,
              label: label(stage),
              // Only the open tab is fetched, so only its count is known.
              badge: stage === tab && list.total !== undefined ? String(list.total) : undefined,
            }))}
          />
        }
      />
    </DocCard>
  );
}
