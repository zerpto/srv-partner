import type { PartnerKind } from "./types";
import { useClient } from "./use-client";
import { useRemote } from "./use-remote";

/** GET /v1/partner/{kind}/{id}; idle without an id. */
export function usePartner(kind: PartnerKind, id: string | undefined) {
  const client = useClient();
  return useRemote(
    (signal) => client.get(kind, id ?? "", signal),
    `${kind}/${id ?? ""}`,
    Boolean(id),
  );
}
