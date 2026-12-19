/**
 * The cards of the customer and vendor form: company, address, contacts and (vendors) bank
 * accounts.
 */
import {
  type ComboOption,
  DocCard,
  type EditableColumn,
  EditableTable,
  PhoneField,
  type PhoneCountry,
  SelectField,
  SwitchField,
  TextField,
} from "@zerpto/ui";
import type { ContactRole, PartnerKind } from "../../api/types";
import { useHost } from "../../host";
import type { AddressValue } from "../../lib/address";
import { newIdempotencyKey } from "../../lib/forms";
import {
  type BankRow,
  CONTACT_ROLES,
  type ContactRow,
  type PartyErrors,
  type PartyValues,
} from "../../lib/partner-form";
import { phoneParts } from "../../lib/phone";
import { AddressFields } from "../address-fields";

export type CardProps = {
  values: PartyValues;
  errors: PartyErrors;
  /** Changes some fields; their server errors are dropped. */
  set: (patch: Partial<PartyValues>) => void;
};

/** The cards with a phone field. `countries` is empty while they load (or cannot be read). */
type PhoneCardProps = CardProps & { countries: PhoneCountry[] };

/** What the API accepts of each. */
const MAX_CONTACTS = 50;
const MAX_BANK_ACCOUNTS = 20;

/** The padding of a `DocCard` body that holds a table. */
// `overflow-clip rounded-b-xl`: the table is white to its edges and would square off the card.
const tableCardBody =
  "overflow-clip rounded-b-xl [--gutter:1.25rem] [--row-start:1.25rem] [--shell-rail:0px]";

export function CompanyCard({
  kind,
  values,
  errors,
  set,
  countries,
  categories,
  categoryUnavailable,
  taxIdOwner,
  codeOwner,
  logo,
  children,
}: PhoneCardProps & {
  kind: PartnerKind;
  categories: ComboOption[];
  /** The category list cannot be read: the saved one stays. */
  categoryUnavailable: boolean;
  /** The name of another record with this NPWP, if any. */
  taxIdOwner: string | undefined;
  /** The name of another record with this code, if any: the save would be refused. */
  codeOwner: string | undefined;
  /** The logo picker, left of the fields. */
  logo?: React.ReactNode;
  /** The name is typed elsewhere on the page (the headline field of a new record). */
  /** Fields only one kind of party has. */
  children?: React.ReactNode;
}) {
  const { t: messages } = useHost();
  const tp = messages.partner;
  const tf = messages.form;
  const phone = phoneParts(values, countries);

  return (
    <DocCard title={messages.detail.company}>
      <div className="flex flex-col gap-4 sm:flex-row">
        {logo}
        <div className="grid min-w-0 flex-1 content-start gap-3 sm:grid-cols-2">
          <TextField
            label={tp.code}
            error={errors.code ?? (codeOwner ? tf.codeUsed(codeOwner) : undefined)}
            value={values.code}
            onChange={(event) => set({ code: event.target.value })}
          />
          <SelectField
            label={messages.detail.category}
            value={values.categoryId || undefined}
            placeholder={tf.choose}
            disabled={categoryUnavailable}
            hint={categoryUnavailable ? tf.listUnavailable : undefined}
            error={errors.categoryId}
            onChange={(categoryId) => set({ categoryId })}
            options={categories}
          />
          <TextField
            label={tp.taxId}
            inputMode="numeric"
            error={errors.taxId}
            hint={
              taxIdOwner ? (
                <span className="text-amber-700 dark:text-amber-400">
                  {tf.taxIdUsed(taxIdOwner)}
                </span>
              ) : undefined
            }
            value={values.taxId}
            onChange={(event) => set({ taxId: event.target.value })}
          />
          <TextField
            label={tp.email}
            type="email"
            error={errors.email}
            value={values.email}
            onChange={(event) => set({ email: event.target.value })}
          />
          <PhoneField
            label={tp.phone}
            countries={countries}
            country={phone.country}
            onCountryChange={(phoneCountry) => set({ phoneCountry, phone: phone.number })}
            error={errors.phone}
            value={phone.number}
            onChange={(event) => set({ phoneCountry: phone.country, phone: event.target.value })}
          />
          <TextField
            label={tf.website}
            error={errors.website}
            value={values.website}
            onChange={(event) => set({ website: event.target.value })}
          />
          {children}
          <div className="sm:col-span-2">
            <SwitchField
              label={tf.vatRegistered}
              description={messages[kind].vatHint}
              checked={values.vatRegistered}
              onChange={(vatRegistered) => set({ vatRegistered })}
            />
          </div>
        </div>
      </div>
    </DocCard>
  );
}

export function AddressCard({
  value,
  errors,
  onChange,
  isNew,
}: {
  value: AddressValue;
  errors: PartyErrors;
  onChange: (address: AddressValue) => void;
  isNew: boolean;
}) {
  const { t: messages } = useHost();
  const own = Object.fromEntries(
    Object.entries(errors).flatMap(([key, message]) =>
      key.startsWith("address.") ? [[key.slice("address.".length), message]] : [],
    ),
  );
  return (
    <DocCard title={messages.partner.address}>
      <AddressFields
        value={value}
        onChange={onChange}
        errors={own}
        defaultCountry={isNew ? "ID" : undefined}
      />
    </DocCard>
  );
}

/** The radio that marks one row of a table as the primary one. */
function PrimaryRadio({
  name,
  label,
  checked,
  disabled,
  onChange,
}: {
  name: string;
  label: string;
  checked: boolean;
  disabled?: boolean;
  onChange: () => void;
}) {
  return (
    <label className="flex cursor-pointer justify-center px-3 py-2">
      <input
        type="radio"
        name={name}
        checked={checked}
        disabled={disabled}
        onChange={onChange}
        className="accent-brand-600 size-4"
      />
      <span className="sr-only">{label}</span>
    </label>
  );
}

/** The rows without the one at `index`; removing the primary one makes the first one primary. */
function without<Row extends { primary: boolean }>(rows: Row[], index: number): Row[] {
  const rest = rows.filter((_, i) => i !== index);
  return rows[index].primary
    ? rest.map((row, i) => (i === 0 ? { ...row, primary: true } : row))
    : rest;
}

export function ContactsCard({
  kind,
  values,
  errors,
  set,
  countries,
}: PhoneCardProps & { kind: PartnerKind }) {
  const { t: messages } = useHost();
  const tp = messages.partner;
  const tf = messages.form;
  const rows = values.contacts;
  const full = rows.length >= MAX_CONTACTS;
  const change = (uid: string, patch: Partial<ContactRow>) =>
    set({ contacts: rows.map((row) => (row.uid === uid ? { ...row, ...patch } : row)) });

  const text = (key: "name" | "email", header: string, row: ContactRow): React.ReactNode => (
    <TextField
      seamless
      label={header}
      error={errors[`contacts.${row.uid}.${key}`]}
      value={row[key]}
      onChange={(event) => change(row.uid, { [key]: event.target.value })}
    />
  );

  const columns: EditableColumn<ContactRow>[] = [
    {
      id: "name",
      header: tp.name,
      frozen: true,
      cell: ({ row }) => text("name", tp.name, row),
    },
    {
      id: "role",
      header: tf.role,
      className: "w-40",
      cell: ({ row }) => {
        // A saved contact may have a role this kind does not offer.
        const roles = CONTACT_ROLES[kind].includes(row.role)
          ? CONTACT_ROLES[kind]
          : [...CONTACT_ROLES[kind], row.role];
        return (
          <SelectField<ContactRole>
            seamless
            label={tf.role}
            value={row.role}
            onChange={(role) => change(row.uid, { role })}
            options={roles.map((role) => ({ value: role, label: messages.detail.roles[role] }))}
          />
        );
      },
    },
    { id: "email", header: tp.email, cell: ({ row }) => text("email", tp.email, row) },
    {
      id: "phone",
      header: tp.phone,
      className: "w-56",
      cell: ({ row }) => {
        const phone = phoneParts(row, countries);
        return (
          <PhoneField
            seamless
            label={tp.phone}
            countries={countries}
            country={phone.country}
            onCountryChange={(phoneCountry) =>
              change(row.uid, { phoneCountry, phone: phone.number })
            }
            error={errors[`contacts.${row.uid}.phone`]}
            value={phone.number}
            onChange={(event) =>
              change(row.uid, { phoneCountry: phone.country, phone: event.target.value })
            }
          />
        );
      },
    },
    {
      id: "primary",
      header: tf.primary,
      className: "w-20",
      cell: ({ row }) => (
        <PrimaryRadio
          name="primaryContact"
          label={tf.primary}
          checked={row.primary}
          onChange={() =>
            set({ contacts: rows.map((other) => ({ ...other, primary: other.uid === row.uid })) })
          }
        />
      ),
    },
  ];

  return (
    <DocCard
      title={messages.detail.contacts}
      subtitle={full ? tf.contactsFull : tf.contactsHint}
      bodyClassName={tableCardBody}
    >
      <EditableTable
        columns={columns}
        rows={rows}
        rowKey={(row) => row.uid}
        minRows={0}
        minWidth="54rem"
        frozenWidth="12rem"
        onAddRow={
          full
            ? undefined
            : () =>
                set({
                  contacts: [
                    ...rows,
                    {
                      uid: newIdempotencyKey(),
                      id: null,
                      name: "",
                      role: CONTACT_ROLES[kind][0],
                      email: "",
                      phone: "",
                      phoneCountry: "",
                      primary: rows.length === 0,
                    },
                  ],
                })
        }
        onRemoveRow={(index) => set({ contacts: without(rows, index) })}
        addLabel={tf.addContact}
      />
    </DocCard>
  );
}

export function BankCard({ values, errors, set, canManage }: CardProps & { canManage: boolean }) {
  const { t: messages } = useHost();
  const tf = messages.form;
  const rows = values.bankAccounts;
  const full = rows.length >= MAX_BANK_ACCOUNTS;
  const change = (uid: string, patch: Partial<BankRow>) =>
    set({ bankAccounts: rows.map((row) => (row.uid === uid ? { ...row, ...patch } : row)) });

  const text = (key: "bank" | "number" | "holder", header: string): EditableColumn<BankRow> => ({
    id: key,
    header,
    cell: ({ row }) => (
      <TextField
        seamless
        label={header}
        disabled={!canManage}
        error={errors[`bankAccounts.${row.uid}.${key}`]}
        value={row[key]}
        onChange={(event) => change(row.uid, { [key]: event.target.value })}
      />
    ),
  });

  const columns: EditableColumn<BankRow>[] = [
    { ...text("bank", tf.bankName), frozen: true },
    text("number", tf.accountNumber),
    text("holder", tf.accountHolder),
    {
      id: "primary",
      header: tf.primary,
      className: "w-20",
      cell: ({ row }) => (
        <PrimaryRadio
          name="primaryBankAccount"
          label={tf.primary}
          checked={row.primary}
          disabled={!canManage}
          onChange={() =>
            set({
              bankAccounts: rows.map((other) => ({ ...other, primary: other.uid === row.uid })),
            })
          }
        />
      ),
    },
  ];

  const subtitle = !canManage ? tf.bankNoPermission : full ? tf.banksFull : tf.bankHint;

  return (
    <DocCard title={messages.detail.bankAccounts} subtitle={subtitle} bodyClassName={tableCardBody}>
      <EditableTable
        columns={columns}
        rows={rows}
        rowKey={(row) => row.uid}
        minRows={0}
        minWidth="36rem"
        frozenWidth="10rem"
        onAddRow={
          !canManage || full
            ? undefined
            : () =>
                set({
                  bankAccounts: [
                    ...rows,
                    {
                      uid: newIdempotencyKey(),
                      id: null,
                      bank: "",
                      number: "",
                      holder: values.name,
                      primary: rows.length === 0,
                    },
                  ],
                })
        }
        onRemoveRow={canManage ? (index) => set({ bankAccounts: without(rows, index) }) : undefined}
        addLabel={tf.addBank}
      />
    </DocCard>
  );
}
