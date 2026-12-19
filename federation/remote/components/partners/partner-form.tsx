import { CheckIcon } from "@heroicons/react/20/solid";
import {
  Alert,
  Badge,
  Button,
  DocBody,
  DocFigure,
  HeroNameField,
  PageContainer,
  TextField,
} from "@zerpto/ui";
import { setFlash } from "@zerpto/ui/extension-kit";
import { useEffect, useRef, useState } from "react";
import type { Partner, PartnerKind } from "../../api/types";
import { useCategories } from "../../api/use-categories";
import { useCountries } from "../../api/use-countries";
import { useClient } from "../../api/use-client";
import { useErrorMessage } from "../../api/use-error-message";
import {
  useBaseCurrency,
  useCodeOwner,
  useNextCode,
  useTaxIdOwner,
} from "../../api/use-form-lookups";
import { useHost } from "../../host";
import type { AddressValue } from "../../lib/address";
import { formatMoney } from "../../lib/format";
import { newIdempotencyKey, shouldRotateIdempotencyKey } from "../../lib/forms";
import {
  blankParty,
  createBody,
  errorKeyOf,
  type PartyErrors,
  type PartyValues,
  partnerToValues,
  updateBody,
  validateParty,
} from "../../lib/partner-form";
import { type RowFailure, syncBankAccounts, syncContacts } from "../../lib/partner-save";
import { useBreadcrumbs } from "../../lib/use-breadcrumbs";
import { canManageBankAccounts, canManageCreditLimit, canReadCategories } from "../../permissions";
import { paths } from "../../router";
import { TermsPanel } from "./form-aside";
import { AddressCard, BankCard, CompanyCard, ContactsCard } from "./form-cards";
import { LogoPicker } from "./logo-picker";
import { useRecordMenu } from "./record-menu";
import { useVendorFilesForm } from "./vendor-files";

/** What an edit that went through only partly leaves to say. */
type SaveReport = { saved: string[]; problems: string[] };

/**
 * Create (no `partner`) or edit a customer or vendor. A create is one call with the contacts and
 * bank accounts in it. An edit changes the record first, then each changed row of the two tables
 * by its own call.
 */
export function PartnerForm({ kind, partner }: { kind: PartnerKind; partner?: Partner }) {
  const { t: messages, locale, permissions, navigate, notify } = useHost();
  const t = messages[kind];
  const tp = messages.partner;
  const tf = messages.form;
  const td = messages.detail;
  const tc = messages.common;
  const client = useClient();
  // One list for the main phone and every contact row.
  const { countries } = useCountries();
  const errorMessage = useErrorMessage();
  const may = {
    creditLimit: canManageCreditLimit(permissions),
    bankAccounts: canManageBankAccounts(permissions),
  };
  const isNew = !partner;

  const [record, setRecord] = useState(partner);
  /** What the server holds, to send only what changed. */
  const [saved, setSaved] = useState(() => (partner ? partnerToValues(partner) : blankParty()));
  const [values, setValues] = useState(saved);
  const [submitted, setSubmitted] = useState(false);
  const [serverErrors, setServerErrors] = useState<PartyErrors>({});
  const [formError, setFormError] = useState<string | null>(null);
  const [report, setReport] = useState<SaveReport | null>(null);
  const [key, setKey] = useState(newIdempotencyKey);
  const rowKeys = useRef(new Map<string, string>());
  const [submitting, setSubmitting] = useState(false);
  const form = useRef<HTMLFormElement>(null);
  /** The logo picked here, held until Save; or the saved one taken off. */
  const [logo, setLogo] = useState<{ file: File | null; preview: string; removed: boolean }>({
    file: null,
    preview: "",
    removed: false,
  });
  const logoUrl = logo.file ? logo.preview : logo.removed ? "" : (record?.logo_url ?? "");
  const files = useVendorFilesForm({
    vendorId: record?.id,
    archived: record?.status === "archived",
    enabled: kind === "vendors",
  });

  const validate = () =>
    validateParty(kind, values, messages.validation, {
      saved: isNew ? undefined : saved,
      bankAccounts: may.bankAccounts,
      countries,
    });
  const errors: PartyErrors = { ...(submitted ? validate() : {}), ...serverErrors };

  const currency = useBaseCurrency();
  const taxIdOwner = useTaxIdOwner(kind, values.taxId, record?.id);
  const codeOwner = useCodeOwner(kind, values.code, record?.id, record?.code);
  const categorised = canReadCategories(permissions);
  const categories = useCategories(kind, categorised);
  const categoryUnavailable = !categorised || categories.isError;
  const categoryOptions = (categories.data ?? []).map((category) => ({
    value: category.id,
    label: category.name,
  }));
  if (record?.category_id && !categoryOptions.some((o) => o.value === record.category_id)) {
    categoryOptions.push({ value: record.category_id, label: record.category_name ?? "" });
  }

  // Offered once, and only into a code nobody has typed.
  const nextCode = useNextCode(kind, isNew);
  useEffect(() => {
    if (nextCode) setValues((current) => (current.code ? current : { ...current, code: nextCode }));
  }, [nextCode]);

  function set(patch: Partial<PartyValues>) {
    setValues((current) => ({ ...current, ...patch }));
    setServerErrors((current) => {
      const left = Object.entries(current).filter(([field]) => {
        const [head] = field.split(".");
        return !(head in patch);
      });
      return left.length === Object.keys(current).length ? current : Object.fromEntries(left);
    });
  }
  const setAddress = (address: AddressValue) => set({ address });

  const back = () => navigate(partner ? paths.partner(kind, partner.id) : paths.list(kind));

  /** A toast where the host has one. */
  const tell = (message: string, tone: "success" | "error" = "success") => notify?.(message, tone);

  /**
   * The logo and (vendors) the files, each by its own call after the record is saved. `record` is
   * what the logo call answers with, when it did.
   */
  async function syncMedia(id: string, current?: Partner) {
    const parts: string[] = [];
    const problems: string[] = [];
    let latest: Partner | undefined;
    if (logo.file) {
      const result = await client.setLogo(kind, id, logo.file);
      if (result.ok) {
        latest = result.data;
        parts.push(tf.files.logoPart);
        URL.revokeObjectURL(logo.preview);
        setLogo({ file: null, preview: "", removed: false });
      } else {
        problems.push(`${tf.logo.notSaved} ${errorMessage(result)}`);
      }
    } else if (logo.removed && current?.logo_url) {
      const result = await client.removeLogo(kind, id);
      if (result.ok) {
        parts.push(tf.files.logoPart);
        latest = { ...current, logo_url: null };
        setLogo({ file: null, preview: "", removed: false });
      } else {
        problems.push(`${tf.logo.notRemoved} ${errorMessage(result)}`);
      }
    }
    if (kind === "vendors") {
      const synced = await files.sync(id);
      if (synced.done > 0) parts.push(tf.files.changes(synced.done));
      problems.push(...synced.problems);
    }
    return { parts, problems, record: latest };
  }

  async function create() {
    const result = await client.create(kind, createBody(kind, values, may, countries), key);
    if (!result.ok) {
      if (shouldRotateIdempotencyKey(result)) setKey(newIdempotencyKey());
      if (result.status === 409) {
        setServerErrors({ code: messages.errors.codeTaken });
        return;
      }
      const placed: PartyErrors = {};
      const unplaced: string[] = [];
      for (const detail of result.details ?? []) {
        const field = errorKeyOf(detail.field, values);
        if (field) placed[field] = detail.message;
        else unplaced.push(detail.message);
      }
      setServerErrors(placed);
      if (unplaced.length > 0) setFormError(unplaced.join(" "));
      else if (Object.keys(placed).length === 0) setFormError(errorMessage(result));
      return;
    }
    const media = await syncMedia(result.data.id);
    if (media.problems.length > 0) {
      // The record exists; what did not upload is added again from its edit page.
      setFlash(`${t.created(result.data.name)} ${media.problems.join(" ")}`);
      navigate(paths.edit(kind, result.data.id));
      return;
    }
    setFlash(t.created(result.data.name));
    back();
  }

  async function update(current: Partner) {
    // The record first: when it is refused, nothing at all is written.
    const body = updateBody(kind, values, saved, may, countries);
    let next = current;
    const changed = Object.keys(body).length > 0;
    if (changed) {
      const result = await client.update(kind, current.id, body);
      if (!result.ok) {
        if (result.status === 409) {
          setServerErrors({ code: messages.errors.codeTaken });
          return;
        }
        const placed: PartyErrors = {};
        for (const detail of result.details ?? []) {
          const field = errorKeyOf(detail.field, values);
          if (field) placed[field] = detail.message;
        }
        setServerErrors(placed);
        if (Object.keys(placed).length === 0) setFormError(errorMessage(result));
        return;
      }
      next = result.data;
    }

    const contacts = await syncContacts(
      client.contacts(kind, current.id),
      rowKeys.current,
      values.contacts,
      saved.contacts,
      countries,
    );
    const banks =
      kind === "vendors" && may.bankAccounts
        ? await syncBankAccounts(
            client.bankAccounts(current.id),
            rowKeys.current,
            values.bankAccounts,
            saved.bankAccounts,
          )
        : undefined;

    const media = await syncMedia(current.id, next);
    if (media.record) next = { ...next, logo_url: media.record.logo_url };

    const failures =
      contacts.failures.length + (banks?.failures.length ?? 0) + media.problems.length;
    if (failures === 0) {
      setFlash(t.saved(next.name));
      back();
      return;
    }

    // What went through is the new baseline; what did not stays in the form for another save.
    const fresh = partnerToValues(next);
    setRecord(next);
    setSaved({
      ...fresh,
      contacts: contacts.saved,
      bankAccounts: banks?.saved ?? saved.bankAccounts,
    });
    setValues((typed) => ({
      ...typed,
      contacts: contacts.rows,
      bankAccounts: banks?.rows ?? typed.bankAccounts,
    }));
    setServerErrors({ ...contacts.errors, ...banks?.errors });
    const parts = [
      changed ? tf.detailsPart : "",
      contacts.done ? tf.contactChanges(contacts.done) : "",
      banks?.done ? tf.bankChanges(banks.done) : "",
      ...media.parts,
    ].filter(Boolean);
    const line = (row: (name: string) => string) => (failure: RowFailure) =>
      failure.missing
        ? `${row(failure.label)} ${tf.rowMissing}`
        : `${row(failure.label)} ${
            { add: tf.notAdded, update: tf.notChanged, remove: tf.notRemoved }[failure.action]
          } ${errorMessage(failure.error)}`;
    setReport({
      saved: parts,
      problems: [
        ...contacts.failures.map(line(tf.contactRow)),
        ...(banks?.failures.map(line(tf.bankRow)) ?? []),
        ...media.problems,
      ],
    });
  }

  async function submit(event: React.FormEvent) {
    event.preventDefault();
    if (submitting) return;
    setFormError(null);
    setReport(null);
    setServerErrors({});
    setSubmitted(true);
    const problems = validate();
    const filesOk = kind === "vendors" ? files.check() : true;
    if (Object.keys(problems).length > 0 || !filesOk) {
      tell(tf.check, "error");
      if (!notify) setFormError(tf.check);
      requestAnimationFrame(() =>
        form.current?.querySelector<HTMLElement>("[data-invalid], [aria-invalid=true]")?.focus(),
      );
      return;
    }
    setSubmitting(true);
    if (record) await update(record);
    else await create();
    setSubmitting(false);
  }

  const archived = record?.status === "archived";
  useBreadcrumbs(
    record
      ? [
          { label: t.title, href: paths.list(kind) },
          { label: record.name, href: paths.partner(kind, record.id) },
          { label: tc.edit },
        ]
      : [{ label: t.title, href: paths.list(kind) }, { label: t.createTitle }],
  );

  // Archiving and restoring take effect at once; what is typed in the form stays. The same menu
  // as beside Edit on the view page, here as the quiet icon at the end of the line under the name.
  const recordMenu = useRecordMenu({
    kind,
    partner: record,
    onChange: setRecord,
    onProblem: setFormError,
    variant: "row",
  });

  const limit = values.creditLimit.trim();
  const cards = { values, errors, set, countries };

  const alerts = (
    <>
      {formError && <Alert>{formError}</Alert>}
      {report && (
        <Alert>
          <p className="font-semibold">{tf.partialTitle}</p>
          <p>
            {report.saved.length > 0 ? tf.savedParts(report.saved.join(", ")) : tf.nothingSaved}
          </p>
          <ul className="mt-1 list-disc pl-4">
            {report.problems.map((problem, index) => (
              <li key={index}>{problem}</li>
            ))}
          </ul>
          <p className="mt-1">{tf.retryHint}</p>
        </Alert>
      )}
    </>
  );

  const figures = (
    <>
      <DocFigure
        label={td.creditLimit}
        value={/^\d+(\.\d+)?$/.test(limit) ? formatMoney(limit, currency, locale) : td.noLimit}
      />
      <DocFigure label={td.paymentTerms} value={tp.days(values.paymentTermsDays)} />
      <DocFigure label={td.contacts} value={values.contacts.length} />
      {kind === "vendors" && (
        <DocFigure label={td.bankAccounts} value={values.bankAccounts.length} />
      )}
    </>
  );

  const main = (
    <>
      {alerts}
      <CompanyCard
        {...cards}
        kind={kind}
        categories={categoryOptions}
        categoryUnavailable={categoryUnavailable}
        taxIdOwner={taxIdOwner}
        codeOwner={codeOwner}
        logo={
          <LogoPicker
            url={logoUrl}
            onPick={(file) => {
              if (logo.file) URL.revokeObjectURL(logo.preview);
              setLogo({ file, preview: URL.createObjectURL(file), removed: false });
            }}
            onRemove={() => {
              if (logo.file) URL.revokeObjectURL(logo.preview);
              setLogo({ file: null, preview: "", removed: true });
            }}
            onReject={() => tell(tf.logo.rejected, "error")}
          />
        }
      >
        {kind === "vendors" && (
          <TextField
            label={td.nib}
            inputMode="numeric"
            error={errors.nib}
            value={values.nib}
            onChange={(event) => set({ nib: event.target.value })}
          />
        )}
      </CompanyCard>
      <AddressCard value={values.address} errors={errors} onChange={setAddress} isNew={isNew} />
      <ContactsCard {...cards} kind={kind} />
      {kind === "vendors" && <BankCard {...cards} canManage={may.bankAccounts} />}
      {kind === "vendors" && files.card}
    </>
  );

  const aside = (
    <TermsPanel {...cards} kind={kind} currency={currency} canSetCreditLimit={may.creditLimit} />
  );

  // One layout for new and edit: the name as a very large headline field, a quiet line, the
  // figures, the cards, and a sticky bar with only Cancel and Save. Edit adds the status and, top
  // right at the end of the quiet line, the record's "…" menu (record actions live there).
  const heading = record ? tc.edit : t.createTitle;

  return (
    <>
      <form ref={form} noValidate onSubmit={submit}>
        <PageContainer className="mx-auto max-w-[90rem] pt-8">
          <h1 className="sr-only">{record ? `${heading}: ${record.name}` : heading}</h1>
          <div className="px-1 pt-4 pb-4 sm:pt-8 sm:pb-6">
            <HeroNameField
              label={tp.name}
              placeholder={tf.heroPlaceholder(t.kind)}
              autoFocus
              error={errors.name}
              value={values.name}
              onChange={(event) => set({ name: event.target.value })}
            />
            <div className="mt-3 flex min-w-0 items-center gap-3">
              <p className="min-w-0 truncate text-sm text-zinc-500 dark:text-zinc-400">
                {[t.kind, heading, values.code.trim(), values.address.district]
                  .filter(Boolean)
                  .join(" · ")}
              </p>
              {record && (
                <Badge tone={archived ? "neutral" : "success"} dot>
                  {archived ? tc.archived : tc.active}
                </Badge>
              )}
              {values.vatRegistered && <Badge tone="brand">{tf.pkpPill}</Badge>}
              {recordMenu.hasItems && <div className="ml-auto shrink-0">{recordMenu.menu}</div>}
            </div>
            <div className="mt-6 grid grid-cols-2 gap-x-6 gap-y-4 sm:grid-cols-4">{figures}</div>
          </div>
          <DocBody main={main} aside={aside} />
          <div className="sticky bottom-0 z-20 -mx-2 mt-4 flex items-center justify-end gap-2 rounded-t-xl border-x border-t border-zinc-200 bg-zinc-50/70 px-4 py-3 backdrop-blur-xl dark:border-white/10 dark:bg-zinc-900/60">
            <Button variant="secondary" onClick={back} disabled={submitting}>
              {tc.cancel}
            </Button>
            <Button type="submit" loading={submitting}>
              <CheckIcon aria-hidden="true" className="size-4" />
              {record ? tc.save : t.createLabel}
            </Button>
          </div>
        </PageContainer>
        {files.preview}
      </form>
      {recordMenu.dialog}
    </>
  );
}
