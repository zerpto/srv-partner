/** The settings panel of the customer and vendor form: terms, accounting (vendors) and notes. */
import {
  DocAside,
  DocAsideSection,
  MoneyField,
  SelectField,
  StepperField,
  TextAreaField,
  TextField,
} from "@zerpto/ui";
import { useAccounts, useUsers } from "../../api/use-form-lookups";
import type { PartnerKind } from "../../api/types";
import { useHost } from "../../host";
import type { CardProps } from "./form-cards";

export function TermsPanel({
  kind,
  values,
  errors,
  set,
  currency,
  canSetCreditLimit,
}: CardProps & { kind: PartnerKind; currency: string | undefined; canSetCreditLimit: boolean }) {
  const { t: messages } = useHost();
  const tp = messages.partner;
  const tf = messages.form;
  const td = messages.detail;
  const vendor = kind === "vendors";

  return (
    <DocAside title={tf.settings}>
      <DocAsideSection title={tp.terms}>
        <div className="flex flex-col gap-3">
          <StepperField
            label={tp.paymentTerms}
            value={values.paymentTermsDays}
            onChange={(paymentTermsDays) => set({ paymentTermsDays })}
            min={0}
            max={365}
          />
          <MoneyField
            label={td.creditLimit}
            currency={currency}
            decimals={2}
            disabled={!canSetCreditLimit}
            hint={canSetCreditLimit ? tf.creditHint : tf.creditNoPermission}
            error={errors.creditLimit}
            value={values.creditLimit}
            onChange={(creditLimit) => set({ creditLimit })}
          />
          {vendor ? (
            <>
              <TextField
                label={td.deliveryTerms}
                error={errors.deliveryTerms}
                value={values.deliveryTerms}
                onChange={(event) => set({ deliveryTerms: event.target.value })}
              />
              <TextField
                label={tf.leadTimeDays}
                inputMode="numeric"
                error={errors.leadTimeDays}
                value={values.leadTimeDays}
                onChange={(event) => set({ leadTimeDays: event.target.value })}
              />
            </>
          ) : (
            <SalespersonField values={values} errors={errors} set={set} />
          )}
        </div>
      </DocAsideSection>
      {vendor && (
        <DocAsideSection title={tf.accounting}>
          <div className="flex flex-col gap-3">
            <AccountField
              type="expense"
              label={tf.expenseAccount}
              value={values.expenseAccountId}
              error={errors.expenseAccountId}
              onChange={(expenseAccountId) => set({ expenseAccountId })}
            />
            <AccountField
              type="liability"
              label={tf.payableAccount}
              value={values.payableAccountId}
              error={errors.payableAccountId}
              onChange={(payableAccountId) => set({ payableAccountId })}
            />
          </div>
        </DocAsideSection>
      )}
      <DocAsideSection title={td.notes}>
        <TextAreaField
          label={tf.notes}
          hint={tf.notesHint}
          rows={4}
          error={errors.notes}
          value={values.notes}
          onChange={(event) => set({ notes: event.target.value })}
        />
      </DocAsideSection>
    </DocAside>
  );
}

/**
 * A choice among another service's records. When the list cannot be read, or does not have the
 * saved one, the saved choice stays as it is.
 */
function RemoteSelect({
  label,
  value,
  options,
  loading,
  unavailable,
  error,
  onChange,
}: {
  label: string;
  value: string;
  options: { value: string; label: string }[];
  loading: boolean;
  unavailable: boolean;
  error?: string;
  onChange: (value: string) => void;
}) {
  const tf = useHost().t.form;
  const missing = value && !options.some((option) => option.value === value);
  return (
    <SelectField
      label={label}
      value={value}
      disabled={loading || unavailable}
      hint={unavailable ? tf.listUnavailable : undefined}
      error={error}
      onChange={onChange}
      options={[
        { value: "", label: tf.none },
        ...(missing ? [{ value, label: tf.savedChoice }] : []),
        ...options,
      ]}
    />
  );
}

function SalespersonField({ values, errors, set }: CardProps) {
  const tf = useHost().t.form;
  const users = useUsers(true);
  return (
    <RemoteSelect
      label={tf.salesperson}
      value={values.salespersonId}
      loading={users.isPending}
      unavailable={users.isError}
      error={errors.salespersonId}
      onChange={(salespersonId) => set({ salespersonId })}
      options={(users.data ?? [])
        .filter((user) => user.status !== "deactivated" || user.id === values.salespersonId)
        .map((user) => ({ value: user.id, label: user.name || user.email }))}
    />
  );
}

function AccountField({
  type,
  label,
  value,
  error,
  onChange,
}: {
  type: "expense" | "liability";
  label: string;
  value: string;
  error?: string;
  onChange: (value: string) => void;
}) {
  const accounts = useAccounts(type, true);
  return (
    <RemoteSelect
      label={label}
      value={value}
      loading={accounts.isPending}
      unavailable={accounts.isError}
      error={error}
      onChange={onChange}
      options={(accounts.data ?? [])
        .filter(
          (account) => account.id === value || (account.is_postable && account.status === "active"),
        )
        .map((account) => ({ value: account.id, label: `${account.code} ${account.name}` }))}
    />
  );
}
