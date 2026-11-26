import { BuildingLibraryIcon } from "@heroicons/react/20/solid";
import { Badge, CopyButton, DocAside, DocAsideSection, FactRows } from "@zerpto/ui";
import { formatDate } from "@zerpto/ui/extension-kit";
import type { Partner, PartnerKind } from "../../api/types";
import { useUsers } from "../../api/use-form-lookups";
import { useHost } from "../../host";
import { addressLines } from "../../lib/address";
import { sortBankAccounts } from "../../lib/entries";
import { countryName, formatAmount } from "../../lib/format";

const NONE = "—";

/** Reference facts: who they are, the terms, where they are and where to pay them. */
export function PartnerAbout({ kind, partner }: { kind: PartnerKind; partner: Partner }) {
  const { t: messages, locale } = useHost();
  const t = messages.detail;
  const tp = messages.partner;
  const vendor = kind === "vendors";
  const { address, credit_limit: limit } = partner;
  const country = address?.country ? countryName(address.country, locale) : undefined;
  const lines = addressLines(address && { ...address, country });
  const accounts = sortBankAccounts(partner.bank_accounts ?? []);
  // Names come from IAM; without access to it the date stands alone.
  const users = useUsers(true).data;
  const salesperson =
    partner.salesperson_name ?? users?.find((user) => user.id === partner.salesperson_id)?.name;
  const dated = (at: string, by: string | null | undefined) => {
    const name = by ? users?.find((user) => user.id === by)?.name : undefined;
    return name ? `${formatDate(at, locale)} · ${t.by(name)}` : formatDate(at, locale);
  };

  const mono = (value: string | null | undefined) =>
    value ? <span className="font-mono">{value}</span> : NONE;
  // `"0.00"` (no credit) is not the same as null (no limit).
  const creditLimit =
    limit == null ? t.noLimit : /[1-9]/.test(limit) ? formatAmount(limit, locale) : t.noCredit;

  const company: [string, React.ReactNode][] = [
    [tp.code, mono(partner.code)],
    [t.category, partner.category_name || NONE],
    [tp.taxId, mono(partner.tax_id)],
    ...(vendor ? [[t.nib, mono(partner.nib)] as [string, React.ReactNode]] : []),
    ...(!vendor && partner.salesperson_id
      ? ([[messages.form.salesperson, salesperson ?? NONE]] as [string, React.ReactNode][])
      : []),
    [t.vat, partner.vat_registered ? t.vatRegistered : t.vatNotRegistered],
    [t.created, dated(partner.created_at, partner.created_by)],
    [t.updated, dated(partner.updated_at, partner.updated_by)],
  ];

  const terms: [string, React.ReactNode][] = [
    [t.paymentTerms, tp.days(partner.payment_terms_days)],
    ...(vendor
      ? ([
          [t.deliveryTerms, partner.delivery_terms || NONE],
          [t.leadTime, partner.lead_time_days == null ? NONE : tp.days(partner.lead_time_days)],
        ] as [string, React.ReactNode][])
      : []),
    [t.creditLimit, creditLimit],
  ];

  return (
    <DocAside title={messages[kind].about}>
      <DocAsideSection title={t.company}>
        <FactRows rows={company} />
      </DocAsideSection>

      <DocAsideSection title={tp.terms}>
        <FactRows rows={terms} />
        {limit != null && /[1-9]/.test(limit) && (
          <p className="mt-1.5 text-xs text-zinc-500 dark:text-zinc-400">{t.baseCurrency}</p>
        )}
      </DocAsideSection>

      <DocAsideSection
        title={tp.address}
        actions={lines.length > 0 && <CopyButton value={[partner.name, ...lines].join("\n")} />}
      >
        {lines.length > 0 ? (
          <address className="text-sm text-zinc-600 not-italic dark:text-zinc-300">
            {lines.map((line, index) => (
              <span key={index} className="block">
                {line}
              </span>
            ))}
          </address>
        ) : (
          <p className="text-sm text-zinc-500 dark:text-zinc-400">{t.noAddress}</p>
        )}
      </DocAsideSection>

      {vendor && (
        <DocAsideSection title={t.bankAccounts}>
          {accounts.length === 0 && (
            <p className="text-sm text-zinc-500 dark:text-zinc-400">{t.noBankAccounts}</p>
          )}
          <ul className="space-y-2.5">
            {accounts.map((account) => (
              <li key={account.id} className="flex items-start gap-2.5">
                <BuildingLibraryIcon
                  aria-hidden="true"
                  className="mt-0.5 size-4 shrink-0 text-zinc-400"
                />
                <div className="min-w-0 flex-1 text-sm">
                  <p className="flex flex-wrap items-center gap-2 font-medium text-zinc-900 dark:text-white">
                    {account.bank_name}
                    <span className="font-mono">{account.account_number}</span>
                    {account.primary && <Badge tone="brand">{t.primary}</Badge>}
                  </p>
                  <p className="text-xs text-zinc-500 dark:text-zinc-400">
                    {account.account_holder}
                  </p>
                </div>
                <CopyButton value={account.account_number} />
              </li>
            ))}
          </ul>
        </DocAsideSection>
      )}

      {partner.notes && (
        <DocAsideSection title={t.notes}>
          <p className="text-[13px] break-words whitespace-pre-line text-zinc-700 dark:text-zinc-300">
            {partner.notes}
          </p>
        </DocAsideSection>
      )}
    </DocAside>
  );
}
