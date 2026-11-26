import { ListBulletIcon, PlusIcon } from "@heroicons/react/20/solid";
import { BuildingStorefrontIcon } from "@heroicons/react/24/outline";
import {
  Alert,
  type Column,
  DataTable,
  EmptyState,
  Initials,
  PageContainer,
  PageHeader,
  Section,
  SegmentedControl,
  type SortItem,
  TextLink,
  useDebouncedValue,
} from "@zerpto/ui";
import { takeFlash, useUrlParam } from "@zerpto/ui/extension-kit";
import { useState } from "react";
import type { Partner, PartnerSort } from "../api/types";
import { useBaseCurrency } from "../api/use-form-lookups";
import { usePartnerCounts } from "../api/use-partner-counts";
import { usePartnerList } from "../api/use-partner-list";
import { useRowActions } from "../components/partners/row-actions";
import { StatusBadge } from "../components/partners/status-badge";
import { useHost } from "../host";
import { formatMoney } from "../lib/format";
import { useBreadcrumbs } from "../lib/use-breadcrumbs";
import { partnerAccess } from "../permissions";
import { paths } from "../router";

const FILTERS = ["all", "active", "archived"] as const;
const NONE = "—";

/** `/partner/vendors`: the vendors with search, the status filter and load more. */
export function VendorList() {
  const host = useHost();
  const { t: messages, permissions, locale } = host;
  const t = messages.vendors;
  const tp = messages.partner;
  const td = messages.detail;
  const tl = messages.vendorList;
  const tc = messages.common;
  const { manage } = partnerAccess(permissions, "vendors");
  const [filter, setFilter] = useUrlParam(host, "status", "all", FILTERS);
  const [search, setSearch] = useState("");
  const q = useDebouncedValue(search.trim());
  const [sort, setSort] = useState<SortItem[]>([]);
  // The notice left by the page that sent the user here (created).
  const [notice, setNotice] = useState<string | null>(takeFlash);
  const currency = useBaseCurrency();
  const counts = usePartnerCounts("vendors");
  const list = usePartnerList("vendors", {
    status: filter === "all" ? undefined : filter,
    q: q || undefined,
    sort: sort[0]
      ? (`${sort[0].direction === "desc" ? "-" : ""}${sort[0].id}` as PartnerSort)
      : undefined,
  });
  const rowActions = useRowActions("vendors", list.refetch);
  useBreadcrumbs([{ label: t.title }]);

  /** The API orders by one field: a newly clicked column replaces the current one. */
  function sortByOne(next: SortItem[]) {
    const clicked = next.find((item) => item.id !== sort[0]?.id) ?? next[0];
    setSort(clicked ? [clicked] : []);
  }
  const primary = (vendor: Partner) =>
    vendor.contacts.find((contact) => contact.primary) ?? vendor.contacts[0];
  const mono = (value: string) => <span className="font-mono text-xs">{value}</span>;

  // The id of a sortable column is the API's name for the field.
  const columns: Column<Partner>[] = [
    {
      id: "name",
      header: tp.name,
      frozen: true,
      sortable: true,
      cell: (vendor) => (
        <>
          <span className="flex items-center gap-2">
            {vendor.logo_url ? (
              <img
                src={vendor.logo_url}
                alt=""
                className="size-5 shrink-0 rounded object-contain"
              />
            ) : (
              <Initials name={vendor.name} tone="brand" className="size-5 text-[9px]" />
            )}
            <TextLink
              href={paths.partner("vendors", vendor.id)}
              className="block max-w-64 truncate font-medium text-zinc-900 dark:text-white"
            >
              {vendor.name}
            </TextLink>
          </span>
          <span className="mt-1 flex flex-col items-start gap-1 text-zinc-500 lg:hidden dark:text-zinc-400">
            <span>{[vendor.code, vendor.address?.district].filter(Boolean).join(" · ")}</span>
            {vendor.category_name && <span>{vendor.category_name}</span>}
            <StatusBadge status={vendor.status} />
          </span>
        </>
      ),
    },
    {
      id: "code",
      header: tp.code,
      sortable: true,
      hideBelow: "lg",
      cell: (vendor) => mono(vendor.code),
    },
    {
      id: "status",
      header: tc.status,
      hideBelow: "lg",
      cell: (vendor) => <StatusBadge status={vendor.status} />,
    },
    {
      id: "category",
      header: td.category,
      hideBelow: "lg",
      cell: (vendor) => vendor.category_name || NONE,
    },
    {
      id: "city",
      header: td.city,
      hideBelow: "lg",
      cell: (vendor) => vendor.address?.district || NONE,
    },
    {
      id: "contact",
      header: td.contact,
      hideBelow: "xl",
      cell: (vendor) => primary(vendor)?.name ?? NONE,
    },
    { id: "phone", header: tp.phone, hideBelow: "xl", cell: (vendor) => vendor.phone || NONE },
    { id: "email", header: tp.email, hideBelow: "xl", cell: (vendor) => vendor.email || NONE },
    {
      id: "taxId",
      header: tp.taxId,
      hideBelow: "xl",
      cell: (vendor) => (vendor.tax_id ? mono(vendor.tax_id) : NONE),
    },
    {
      id: "terms",
      header: tl.terms,
      align: "right",
      hideBelow: "xl",
      cell: (vendor) => tp.days(vendor.payment_terms_days),
    },
    {
      id: "limit",
      header: td.creditLimit,
      align: "right",
      hideBelow: "xl",
      cell: (vendor) =>
        vendor.credit_limit == null ? NONE : formatMoney(vendor.credit_limit, currency, locale),
    },
    rowActions.column,
  ];

  return (
    <PageContainer>
      <PageHeader
        icon={BuildingStorefrontIcon}
        title={t.title}
        actions={
          manage ? (
            <TextLink href={paths.create("vendors")} variant="primary">
              <PlusIcon aria-hidden="true" className="size-4" />
              {t.create}
            </TextLink>
          ) : undefined
        }
      />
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
          rowKey={(vendor) => vendor.id}
          empty={<EmptyState icon={ListBulletIcon} title={t.empty} />}
          filtered={q !== "" || filter !== "all"}
          isSearchable
          searchValue={search}
          onSearchChange={setSearch}
          searchPlaceholder={t.searchPlaceholder}
          searchLabel={tc.search}
          filters={
            <SegmentedControl
              label={tl.filter}
              size="sm"
              value={filter}
              onChange={setFilter}
              options={FILTERS.map((value) => {
                const label = { all: tc.all, active: tc.active, archived: tc.archived }[value];
                const count = counts[value];
                return { value, label: count === undefined ? label : `${label} · ${count}` };
              })}
            />
          }
          sort={sort}
          onSortChange={sortByOne}
        />
      </Section>
      {rowActions.dialog}
    </PageContainer>
  );
}
