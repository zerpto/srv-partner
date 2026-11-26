import { PlusIcon } from "@heroicons/react/20/solid";
import { BuildingStorefrontIcon, UserGroupIcon } from "@heroicons/react/24/outline";
import {
  Alert,
  type Column,
  DataTable,
  EmptyState,
  PageContainer,
  PageHeader,
  QueryError,
  Section,
  SegmentedControl,
  SelectField,
  type SortItem,
  TextLink,
  useDebouncedValue,
} from "@zerpto/ui";
import { formatDate, takeFlash, useUrlParam, useUrlText } from "@zerpto/ui/extension-kit";
import { useState } from "react";
import type { Partner, PartnerKind, PartnerSort } from "../api/types";
import { useCategories } from "../api/use-categories";
import { usePartnerCounts } from "../api/use-partner-counts";
import { usePartnerList } from "../api/use-partner-list";
import { useRowActions } from "../components/partners/row-actions";
import { StatusBadge } from "../components/partners/status-badge";
import { useHost } from "../host";
import { formatAmount } from "../lib/format";
import { canReadCategories, partnerAccess } from "../permissions";
import { paths } from "../router";
import { VendorList } from "./vendor-list-page";

const STATUSES = ["all", "active", "archived"] as const;
const NONE = "—";

/** `/partner/customers` or `/partner/vendors`: the list with search, filters, sorting and paging. */
export function PartnersPage({ kind }: { kind: PartnerKind }) {
  const { permissions } = useHost();
  if (!partnerAccess(permissions, kind).read) {
    return <QueryError error={{ status: 403 }} onRetry={() => {}} />;
  }
  // The vendor list has its own design.
  return kind === "vendors" ? <VendorList /> : <PartnerList key={kind} kind={kind} />;
}

function PartnerList({ kind }: { kind: PartnerKind }) {
  const host = useHost();
  const { t: messages, permissions, locale } = host;
  const t = messages[kind];
  const tp = messages.partner;
  const td = messages.detail;
  const tc = messages.common;
  const { manage } = partnerAccess(permissions, kind);
  const [status, setStatus] = useUrlParam(host, "status", "all", STATUSES);
  const categorised = canReadCategories(permissions);
  const [categoryParam, setCategory] = useUrlText(host, "category_id");
  // Without the permission there is no filter to clear, so a linked one is ignored.
  const categoryId = categorised ? categoryParam : "";
  const categories = useCategories(kind, categorised);
  const [search, setSearch] = useState("");
  const q = useDebouncedValue(search.trim());
  const [sort, setSort] = useState<SortItem[]>([]);
  // The notice left by the page that sent the user here (created).
  const [notice, setNotice] = useState<string | null>(takeFlash);
  const counts = usePartnerCounts(kind);
  const list = usePartnerList(kind, {
    status: status === "all" ? undefined : status,
    q: q || undefined,
    categoryId: categoryId || undefined,
    sort: sort[0]
      ? (`${sort[0].direction === "desc" ? "-" : ""}${sort[0].id}` as PartnerSort)
      : undefined,
  });

  /** The API orders by one field: a newly clicked column replaces the current one. */
  function sortByOne(next: SortItem[]) {
    const clicked = next.find((item) => item.id !== sort[0]?.id) ?? next[0];
    setSort(clicked ? [clicked] : []);
  }
  const rowActions = useRowActions(kind, list.refetch);
  const primary = (partner: Partner) =>
    partner.contacts.find((contact) => contact.primary) ?? partner.contacts[0];
  const mono = (value: string) => <span className="font-mono text-xs">{value}</span>;

  // The id of a sortable column is the API's name for the field.
  const columns: Column<Partner>[] = [
    {
      id: "name",
      header: tp.name,
      frozen: true,
      sortable: true,
      cell: (partner) => (
        <>
          <TextLink
            href={paths.partner(kind, partner.id)}
            className="block max-w-64 truncate font-medium text-zinc-900 dark:text-white"
          >
            {partner.name}
          </TextLink>
          <span className="mt-1 flex flex-col items-start gap-1 text-zinc-500 lg:hidden dark:text-zinc-400">
            <span>{[partner.code, partner.address?.district].filter(Boolean).join(" · ")}</span>
            <StatusBadge status={partner.status} />
          </span>
        </>
      ),
    },
    {
      id: "code",
      header: tp.code,
      sortable: true,
      hideBelow: "lg",
      cell: (partner) => mono(partner.code),
    },
    {
      id: "status",
      header: tc.status,
      hideBelow: "lg",
      cell: (partner) => <StatusBadge status={partner.status} />,
    },
    {
      id: "category",
      header: td.category,
      hideBelow: "lg",
      cell: (partner) => partner.category_name || NONE,
    },
    {
      id: "city",
      header: td.city,
      hideBelow: "lg",
      cell: (partner) => partner.address?.district || NONE,
    },
    {
      id: "contact",
      header: td.contact,
      hideBelow: "xl",
      cell: (partner) => primary(partner)?.name ?? NONE,
    },
    { id: "phone", header: tp.phone, hideBelow: "xl", cell: (partner) => partner.phone || NONE },
    { id: "email", header: tp.email, hideBelow: "xl", cell: (partner) => partner.email || NONE },
    {
      id: "taxId",
      header: tp.taxId,
      hideBelow: "xl",
      cell: (partner) => (partner.tax_id ? mono(partner.tax_id) : NONE),
    },
    {
      id: "vat",
      header: td.pkp,
      hideBelow: "xl",
      cell: (partner) => (partner.vat_registered ? tc.yes : tc.no),
    },
    {
      id: "terms",
      header: td.paymentTerms,
      align: "right",
      hideBelow: "md",
      cell: (partner) => tp.days(partner.payment_terms_days),
    },
    {
      id: "limit",
      header: td.creditLimit,
      align: "right",
      hideBelow: "xl",
      cell: (partner) =>
        partner.credit_limit == null ? NONE : formatAmount(partner.credit_limit, locale),
    },
    {
      id: "created_at",
      header: td.created,
      sortable: true,
      hideBelow: "xl",
      cell: (partner) => formatDate(partner.created_at, locale),
    },
    rowActions.column,
  ];

  const Icon = kind === "customers" ? UserGroupIcon : BuildingStorefrontIcon;
  const createButton = manage ? (
    <TextLink href={paths.create(kind)} variant="primary">
      <PlusIcon aria-hidden="true" className="size-4" />
      {t.create}
    </TextLink>
  ) : undefined;

  return (
    <PageContainer>
      <PageHeader icon={Icon} title={t.title} actions={createButton} />
      {notice && (
        <Alert tone="info" className="mb-3">
          <span className="flex items-center justify-between gap-3">
            {notice}
            <button
              type="button"
              onClick={() => setNotice(null)}
              className="text-xs underline underline-offset-2"
            >
              {tc.dismiss}
            </button>
          </span>
        </Alert>
      )}
      <Section>
        <DataTable
          list={list}
          columns={columns}
          rowKey={(partner) => partner.id}
          filtered={status !== "all" || q !== "" || categoryId !== ""}
          isSearchable
          searchValue={search}
          onSearchChange={setSearch}
          searchPlaceholder={t.searchPlaceholder}
          searchLabel={tc.search}
          filters={
            <>
              <SegmentedControl
                label={tc.status}
                size="sm"
                value={status}
                onChange={setStatus}
                options={STATUSES.map((value) => {
                  const label = { all: tc.all, active: tc.active, archived: tc.archived }[value];
                  const count = counts[value];
                  return { value, label: count === undefined ? label : `${label} · ${count}` };
                })}
              />
              {categorised && (
                <div className="w-52">
                  <SelectField
                    size="sm"
                    label={td.category}
                    value={categoryId}
                    onChange={setCategory}
                    options={[
                      { value: "", label: td.allCategories },
                      ...(categories.data ?? []).map((category) => ({
                        value: category.id,
                        label: category.name,
                      })),
                    ]}
                  />
                </div>
              )}
            </>
          }
          sort={sort}
          onSortChange={sortByOne}
          empty={
            <EmptyState
              icon={Icon}
              title={t.empty}
              description={t.emptyBody}
              action={createButton}
            />
          }
        />
      </Section>
      {rowActions.dialog}
    </PageContainer>
  );
}
