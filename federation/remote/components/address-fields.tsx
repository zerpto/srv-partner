import { ComboboxField, SelectField, TextField, useDebouncedValue } from "@zerpto/ui";
import { useEffect, useMemo, useState } from "react";
import { useRegion, useRegions } from "../api/use-regions";
import type { Region } from "../api/types";
import { useHost } from "../host";
import {
  ADDRESS_LEVELS,
  type AddressLevel,
  type AddressValue,
  type PickedRegion,
  pickedFrom,
  regionChain,
} from "../lib/address";

type Props = {
  value: AddressValue;
  onChange: (value: AddressValue) => void;
  /** Error message per field. */
  errors?: Partial<Record<keyof AddressValue, string>>;
  /** The country preselected while nothing has been entered (a new record). */
  defaultCountry?: string;
};

const ROOT = "root";
/** The most one page of regions holds: a shorter list is the whole list. */
const PAGE = 100;

/**
 * A street address picked down the region tree (`GET /v1/ref/regions`): country, province, city,
 * district, village. Each level offers the regions under the one above. Where there are none to
 * choose from (the country has no region data, or the level below the last one that has any), the
 * level is typed, and so are the ones under it.
 */
export function AddressFields({ value, onChange, errors = {}, defaultCountry }: Props) {
  const t = useHost().t.address;
  // Regions whose child list came back empty: their children are typed instead.
  const [emptyParents, setEmptyParents] = useState<ReadonlySet<string>>(new Set());
  useRestoreChain(value, onChange);
  useDefaultCountry(value, onChange, defaultCountry);

  const markEmpty = (parentKey: string) =>
    setEmptyParents((current) =>
      current.has(parentKey) ? current : new Set(current).add(parentKey),
    );

  // Walk the levels top-down to decide, for each, whether it is a dropdown, a disabled dropdown
  // (waiting for the level above) or a text input.
  const levels: {
    level: AddressLevel;
    depth: number;
    parent: PickedRegion | null;
    parentKey: string;
    mode: "text" | "select" | "waiting";
  }[] = [];
  let typed = false;
  for (const [index, level] of ADDRESS_LEVELS.entries()) {
    const depth = index + 1;
    const parent = depth === 1 ? null : (value.picked[depth - 2] ?? null);
    const parentKey = depth === 1 ? ROOT : (parent?.id ?? "");
    const waiting = depth > 1 && !parent && !typed;
    typed =
      typed || (depth > 1 && parent ? !parent.hasChildren : false) || emptyParents.has(parentKey);
    levels.push({
      level,
      depth,
      parent,
      parentKey,
      mode: typed ? "text" : waiting ? "waiting" : "select",
    });
  }

  // The country says how deep an address must go. Block submitting while a dropdown is still due.
  const requiredDepth = value.picked[0]?.requiredDepth ?? 0;
  const next = levels[value.picked.length];
  const incompleteLevel: AddressLevel | "" =
    requiredDepth > value.picked.length && next?.mode === "select" ? next.level : "";
  useEffect(() => {
    if (value.incompleteLevel !== incompleteLevel) onChange({ ...value, incompleteLevel });
  });

  /** What the person changes: no longer just the preselected country. */
  function set(patch: Partial<AddressValue>) {
    onChange({ ...value, ...patch, defaulted: false });
  }

  function pick(depth: number, region: Region | null) {
    const keep = value.picked.slice(0, depth - 1);
    const cleared = Object.fromEntries(ADDRESS_LEVELS.slice(depth - 1).map((field) => [field, ""]));
    if (!region) {
      set({ ...cleared, picked: keep, regionId: keep.at(-1)?.id ?? "", postalCode: "" });
      return;
    }
    set({
      ...cleared,
      [ADDRESS_LEVELS[depth - 1]]: depth === 1 ? region.code : region.name,
      picked: [...keep, pickedFrom(region)],
      regionId: region.id,
      postalCode: region.postal_code ?? "",
    });
  }

  const postalFromRegion =
    Boolean(value.picked.at(-1)?.postalCode) &&
    value.postalCode === value.picked.at(-1)?.postalCode;

  return (
    <div className="grid gap-3 sm:grid-cols-2">
      {levels.map(({ level, depth, parent, parentKey, mode }) =>
        mode === "text" ? (
          <TextField
            key={`${level}:text`}
            label={t.levels[level]}
            maxLength={level === "country" ? 2 : undefined}
            hint={level === "country" ? t.countryHint : undefined}
            error={
              errors[level] ??
              (value.incompleteLevel === level ? t.pickLevel(t.levels[level]) : undefined)
            }
            value={value[level]}
            onChange={(event) =>
              set({
                [level]:
                  level === "country" ? event.target.value.toUpperCase() : event.target.value,
              })
            }
          />
        ) : (
          <RegionSelect
            key={`${level}:select`}
            level={level}
            parentId={parent?.id}
            parentKey={parentKey}
            disabled={mode === "waiting"}
            selected={value.picked[depth - 1] ?? null}
            error={errors[level]}
            onPick={(region) => pick(depth, region)}
            onEmpty={markEmpty}
          />
        ),
      )}

      <div className="sm:col-span-2">
        <TextField
          label={t.line1}
          error={errors.line1}
          value={value.line1}
          onChange={(event) => set({ line1: event.target.value })}
        />
      </div>
      <TextField
        label={t.line2}
        error={errors.line2}
        value={value.line2}
        onChange={(event) => set({ line2: event.target.value })}
      />
      <TextField
        label={t.postalCode}
        inputMode="numeric"
        hint={postalFromRegion ? t.postalFromRegion : undefined}
        disabled={postalFromRegion}
        error={errors.postalCode}
        value={value.postalCode}
        onChange={(event) => set({ postalCode: event.target.value })}
      />
    </div>
  );
}

function RegionSelect({
  level,
  parentId,
  parentKey,
  disabled,
  selected,
  error,
  onPick,
  onEmpty,
}: {
  level: AddressLevel;
  parentId: string | undefined;
  parentKey: string;
  disabled: boolean;
  selected: PickedRegion | null;
  error?: string;
  onPick: (region: Region | null) => void;
  onEmpty: (parentKey: string) => void;
}) {
  const t = useHost().t;
  const [search, setSearch] = useState("");
  const q = useDebouncedValue(search, 250) || undefined;
  const query = useRegions(parentId, q, !disabled);
  // A level still waiting for its parent has no `parentId`: ignore the countries it would show.
  const regions = useMemo(() => (disabled ? [] : query.regions), [disabled, query.regions]);

  // No regions under this one, or they cannot be loaded: the level is typed instead.
  useEffect(() => {
    if (disabled || !query.settled || q) return;
    if (query.failed || regions.length === 0) onEmpty(parentKey);
  }, [disabled, query.settled, query.failed, q, regions.length, parentKey, onEmpty]);

  const options = regions.map((region) => ({
    value: region.id,
    label: region.name,
    description: region.postal_code ?? undefined,
  }));
  const label = regions[0]?.level_label ?? t.address.levels[level];
  const current = selected ? { value: selected.id, label: selected.name } : null;
  const choose = (id: string) => onPick(regions.find((region) => region.id === id) ?? null);

  // A country list that fits one page is a plain dropdown; a longer one has to be searched.
  if (level === "country" && !q && query.settled && regions.length < PAGE) {
    return (
      <SelectField
        label={label}
        value={selected?.id}
        placeholder={t.form.choose}
        error={error}
        onChange={choose}
        options={options}
      />
    );
  }
  return (
    <ComboboxField
      label={label}
      value={selected?.id ?? ""}
      selected={current}
      options={options}
      onSearch={setSearch}
      loading={query.isFetching}
      onChange={choose}
      placeholder={t.form.choose}
      emptyText={t.form.noMatch}
      disabled={disabled}
      error={error}
    />
  );
}

/** Rebuilds the picked chain from a saved `regionId` (editing an address). */
function useRestoreChain(value: AddressValue, onChange: (value: AddressValue) => void) {
  const needed = Boolean(value.regionId) && value.picked.length === 0;
  const query = useRegion(value.regionId, needed);
  useEffect(() => {
    if (needed && query.data) onChange({ ...value, picked: regionChain(query.data) });
  });
}

/** Preselects `code` while the address is still blank. Nothing of it is saved by itself. */
function useDefaultCountry(
  value: AddressValue,
  onChange: (value: AddressValue) => void,
  code: string | undefined,
) {
  const blank =
    Boolean(code) &&
    !value.country &&
    !value.regionId &&
    !value.line1 &&
    !value.line2 &&
    !value.postalCode;
  const countries = useRegions(undefined, undefined, blank);
  useEffect(() => {
    if (!blank || value.defaulted !== undefined) return;
    const country = countries.regions.find((region) => region.code === code);
    if (!country) return;
    onChange({
      ...value,
      country: country.code,
      picked: [pickedFrom(country)],
      regionId: country.id,
      defaulted: true,
    });
  });
}
