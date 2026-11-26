/** What the create and edit form reads besides the record itself. */
import { useDebouncedValue } from "@zerpto/ui";
import { useEffect, useState } from "react";
import { digitsOf } from "../lib/partner-form";
import type { PartnerKind } from "./types";
import { useClient } from "./use-client";
import { useRemote } from "./use-remote";

/** The company's base currency (IAM); undefined when it cannot be read. */
export function useBaseCurrency() {
  const client = useClient();
  return useRemote((signal) => client.baseCurrency(signal), "currency").data;
}

/** The people of the company (IAM); idle while `enabled` is false. */
export function useUsers(enabled: boolean) {
  const client = useClient();
  return useRemote((signal) => client.users(signal), "users", enabled);
}

/** The accounts of one type (accounting); idle while `enabled` is false. */
export function useAccounts(type: "expense" | "liability", enabled: boolean) {
  const client = useClient();
  return useRemote((signal) => client.accounts(type, signal), type, enabled);
}

const CODE_PREFIX: Record<PartnerKind, string> = { customers: "CUS", vendors: "VND" };

/**
 * The next free code to offer a new record: `VND-0042` is followed by `VND-0043`. Undefined while
 * loading, when it cannot be read, or when the company numbers its records some other way.
 */
export function useNextCode(kind: PartnerKind, enabled: boolean) {
  const client = useClient();
  const [next, setNext] = useState<string>();

  useEffect(() => {
    if (!enabled) return;
    const controller = new AbortController();
    const prefix = CODE_PREFIX[kind];
    client
      .list(kind, { sort: "-code", page: 1, perPage: 100 }, controller.signal)
      .then((result) => {
        if (controller.signal.aborted || !result.ok) return;
        const numbers = result.data.data.flatMap((partner) => {
          const match = new RegExp(`^${prefix}-(\\d+)$`).exec(partner.code);
          return match ? [Number(match[1])] : [];
        });
        if (result.data.data.length > 0 && numbers.length === 0) return;
        setNext(`${prefix}-${String(Math.max(0, ...numbers) + 1).padStart(4, "0")}`);
      });
    return () => controller.abort();
  }, [client, kind, enabled]);

  return next;
}

/** The name of another record of this kind with the same NPWP (`GET .../lookup`), if any. */
export function useTaxIdOwner(kind: PartnerKind, taxId: string, selfId: string | undefined) {
  const client = useClient();
  const asked = useDebouncedValue(taxId.trim(), 400);
  const [owner, setOwner] = useState<{ taxId: string; name: string }>();

  useEffect(() => {
    if (![15, 16].includes(digitsOf(asked).length)) return;
    const controller = new AbortController();
    client.lookup(kind, { taxId: asked, excludeId: selfId }, controller.signal).then((result) => {
      if (controller.signal.aborted || !result.ok) return;
      const other = result.data.tax_id;
      setOwner(other ? { taxId: asked, name: other.name } : undefined);
    });
    return () => controller.abort();
  }, [client, kind, asked, selfId]);

  return owner && owner.taxId === taxId.trim() ? owner.name : undefined;
}

/**
 * The name of another record of this kind that already has this code (`GET .../lookup`), if any.
 * Undefined while the code is blank or the saved record's own.
 */
export function useCodeOwner(
  kind: PartnerKind,
  code: string,
  selfId: string | undefined,
  savedCode: string | undefined,
) {
  const client = useClient();
  const asked = useDebouncedValue(code.trim(), 400);
  const [owner, setOwner] = useState<{ code: string; name: string }>();

  useEffect(() => {
    if (!asked || asked === savedCode) return;
    const controller = new AbortController();
    client.lookup(kind, { code: asked, excludeId: selfId }, controller.signal).then((result) => {
      if (controller.signal.aborted || !result.ok) return;
      const other = result.data.code;
      setOwner(other ? { code: asked, name: other.name } : undefined);
    });
    return () => controller.abort();
  }, [client, kind, asked, selfId, savedCode]);

  return owner && owner.code === code.trim() ? owner.name : undefined;
}
