import type { PartnerKind } from "./types";
import { useClient } from "./use-client";
import { useRemote } from "./use-remote";

/** The categories of customers or vendors; idle while `enabled` is false. */
export function useCategories(kind: PartnerKind, enabled: boolean) {
  const client = useClient();
  const type = kind === "customers" ? "customer" : "vendor";
  return useRemote((signal) => client.categories(type, signal), type, enabled);
}
