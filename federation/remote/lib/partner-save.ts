import type { PhoneCountry } from "@zerpto/ui";
import type { EntryApi } from "../api/client";
import type { ApiError } from "../api/result";
import type { PartnerContactInput, VendorBankAccountInput } from "../api/types";
import {
  BANK_FIELDS,
  type BankRow,
  bankInput,
  CONTACT_FIELDS,
  contactInput,
  type ContactRow,
  type PartyErrors,
} from "./partner-form";
import { newIdempotencyKey, shouldRotateIdempotencyKey } from "./forms";

type Row = { uid: string; id: string | null; primary: boolean };

export type RowAction = "add" | "update" | "remove";

export type RowFailure = {
  action: RowAction;
  /** The row's name, as shown to the user. */
  label: string;
  /** The row is gone on the server: saving again adds it back. */
  missing: boolean;
  error: ApiError;
};

export type SyncResult<T extends Row> = {
  /** The table as it stands: new rows have their id, so saving again does not add them twice. */
  rows: T[];
  /** What the server now holds, to compare the next save with. */
  saved: T[];
  /** How many calls went through. */
  done: number;
  failures: RowFailure[];
  errors: PartyErrors;
};

type Table<T extends Row, Input> = {
  /** Prefix of the table's error keys. */
  name: "contacts" | "bankAccounts";
  api: EntryApi<{ id: string }, Input>;
  toInput: (row: T) => Input;
  labelOf: (row: T) => string;
  fields: Record<string, string>;
  /** Idempotency keys of the rows not added yet, kept between saves. */
  keys: Map<string, string>;
};

/** The parts of `next` that differ from `before`; `primary` only when it has to be sent. */
function changes<Input extends object>(
  next: Input,
  before: Input,
  otherIsPrimary: boolean,
): Partial<Input> {
  return Object.fromEntries(
    Object.entries(next).filter(([key, value]) => {
      if (value === before[key as keyof Input]) return false;
      // Making another one primary already takes it from this one.
      return !(key === "primary" && value === false && otherIsPrimary);
    }),
  ) as Partial<Input>;
}

/**
 * Brings the server's list in line with the table: removes first (so the API's limit is not in the
 * way), then adds, then changes. Each call is saved at once; a failure does not stop the others.
 */
async function syncRows<T extends Row, Input extends { primary: boolean }>(
  table: Table<T, Input>,
  current: T[],
  before: T[],
): Promise<SyncResult<T>> {
  let rows = [...current];
  let saved = [...before];
  let done = 0;
  const failures: RowFailure[] = [];
  const errors: PartyErrors = {};

  function fail(action: RowAction, row: T, error: ApiError, missing = false) {
    failures.push({ action, label: table.labelOf(row), missing, error });
    for (const detail of error.details ?? []) {
      const field = detail.field ? table.fields[detail.field] : undefined;
      if (field) errors[`${table.name}.${row.uid}.${field}`] = detail.message;
    }
  }
  /** Records `row` as the server now has it; a new primary one takes the flag from the rest. */
  function keep(row: T) {
    done += 1;
    const others = saved
      .filter((other) => other.id !== row.id)
      .map((other) => (row.primary ? { ...other, primary: false } : other));
    saved = [...others, row];
  }

  for (const row of before) {
    if (current.some((other) => other.id === row.id)) continue;
    const result = await table.api.remove(row.id!);
    // Already gone is as good as removed.
    if (result.ok || result.status === 404) {
      done += 1;
      saved = saved.filter((other) => other.id !== row.id);
    } else {
      fail("remove", row, result);
    }
  }

  for (const row of current) {
    if (row.id) continue;
    const key = table.keys.get(row.uid) ?? newIdempotencyKey();
    table.keys.set(row.uid, key);
    const result = await table.api.create(table.toInput(row), key);
    if (!result.ok) {
      if (shouldRotateIdempotencyKey(result)) table.keys.delete(row.uid);
      fail("add", row, result);
      continue;
    }
    // Used up: adding this row again later would be a new request.
    table.keys.delete(row.uid);
    const added = { ...row, id: result.data.id };
    rows = rows.map((other) => (other.uid === row.uid ? added : other));
    keep(added);
  }

  for (const row of current) {
    const known = row.id ? before.find((other) => other.id === row.id) : undefined;
    if (!known) continue;
    const otherIsPrimary = current.some((other) => other.uid !== row.uid && other.primary);
    const body = changes(table.toInput(row), table.toInput(known), otherIsPrimary);
    if (Object.keys(body).length === 0) continue;
    const result = await table.api.update(row.id!, body);
    if (result.ok) {
      keep(row);
    } else if (result.status === 404) {
      saved = saved.filter((other) => other.id !== row.id);
      rows = rows.map((other) => (other.uid === row.uid ? { ...other, id: null } : other));
      fail("update", row, result, true);
    } else {
      fail("update", row, result);
    }
  }

  return { rows, saved, done, failures, errors };
}

export function syncContacts(
  api: EntryApi<{ id: string }, PartnerContactInput>,
  keys: Map<string, string>,
  current: ContactRow[],
  before: ContactRow[],
  countries: PhoneCountry[],
) {
  return syncRows<ContactRow, PartnerContactInput>(
    {
      name: "contacts",
      api,
      toInput: (row) => contactInput(row, countries),
      labelOf: (row) => row.name.trim(),
      fields: CONTACT_FIELDS,
      keys,
    },
    current,
    before,
  );
}

export function syncBankAccounts(
  api: EntryApi<{ id: string }, VendorBankAccountInput>,
  keys: Map<string, string>,
  current: BankRow[],
  before: BankRow[],
) {
  return syncRows<BankRow, VendorBankAccountInput>(
    {
      name: "bankAccounts",
      api,
      toInput: bankInput,
      labelOf: (row) => `${row.bank.trim()} ${row.number.trim()}`,
      fields: BANK_FIELDS,
      keys,
    },
    current,
    before,
  );
}
