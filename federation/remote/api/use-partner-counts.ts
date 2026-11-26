import { useEffect, useState } from "react";
import type { PartnerKind, StatusCounts } from "./types";
import { useClient } from "./use-client";

export type PartnerCounts = Partial<StatusCounts>;

/**
 * How many records there are of each status, from `meta.counts` of one list call. Empty until it
 * answers, and when it cannot be read.
 */
export function usePartnerCounts(kind: PartnerKind): PartnerCounts {
  const client = useClient();
  const [counts, setCounts] = useState<PartnerCounts>({});

  useEffect(() => {
    const controller = new AbortController();
    client.list(kind, { page: 1, perPage: 1 }, controller.signal).then((result) => {
      if (controller.signal.aborted || !result.ok) return;
      setCounts(result.data.meta.counts);
    });
    return () => controller.abort();
  }, [client, kind]);

  return counts;
}
