import { useEffect, useRef, useState } from "react";
import type { Region } from "./types";
import { useClient } from "./use-client";
import { useRemote } from "./use-remote";

/**
 * GET /v1/ref/regions: the regions under `parentId` (the countries without one) matching `q`.
 * `regions` keeps the last answer while a new one loads, so a dropdown does not flash empty.
 * `settled` is true once the answer for the current `parentId` and `q` is in.
 */
export function useRegions(parentId: string | undefined, q: string | undefined, enabled: boolean) {
  const client = useClient();
  const [state, setState] = useState<{ key: string; regions: Region[]; failed: boolean }>({
    key: "",
    regions: [],
    failed: false,
  });
  const key = `${parentId ?? ""}|${q ?? ""}`;
  const keyRef = useRef(key);
  keyRef.current = key;

  useEffect(() => {
    if (!enabled) return;
    const controller = new AbortController();
    client.regions({ parentId, q }, controller.signal).then((result) => {
      if (controller.signal.aborted) return;
      setState({ key, regions: result.ok ? result.data : [], failed: !result.ok });
    });
    return () => controller.abort();
  }, [client, enabled, key, parentId, q]);

  return {
    regions: state.regions,
    isFetching: enabled && state.key !== key,
    settled: enabled && state.key === key,
    /** The list could not be loaded: let the person type instead. */
    failed: enabled && state.key === key && state.failed,
  };
}

/** GET /v1/ref/regions/{id} with its parents; idle while `enabled` is false. */
export function useRegion(id: string, enabled: boolean) {
  const client = useClient();
  return useRemote((signal) => client.region(id, signal), id, enabled && Boolean(id));
}
