import type { TableList } from "@zerpto/ui";
import { useCallback, useEffect, useRef, useState } from "react";
import { useHost } from "../host";
import { type DocumentList, type DocumentRow, type DocumentTab, listDocuments } from "./documents";
import type { ApiError } from "./result";
import type { PartnerKind } from "./types";

type Loaded = {
  /** What was asked, so another tab's answer is never shown. */
  id: string;
  list: DocumentList;
  page: number;
  error: ApiError | null;
};

const NOTHING: DocumentList = { rows: [], total: 0, totalPages: 1 };

/**
 * The open tab's documents, one page at a time ("load more"), shaped as `TableList` for
 * `DataTable`; `total` is how many there are in all, once known.
 */
export function useDocuments(
  kind: PartnerKind,
  tab: DocumentTab,
  partnerId: string,
): TableList<DocumentRow> & { total: number | undefined } {
  const { apiFetch } = useHost();
  const latest = useRef(apiFetch);
  latest.current = apiFetch;
  const [attempt, setAttempt] = useState(0);
  const [loaded, setLoaded] = useState<Loaded | null>(null);
  const [loadingMore, setLoadingMore] = useState(false);
  const id = `${kind}|${tab}|${partnerId}|${attempt}`;
  const currentId = useRef(id);
  currentId.current = id;

  const load = useCallback(
    (page: number, signal?: AbortSignal) =>
      listDocuments((path, init) => latest.current(path, init), kind, tab, partnerId, page, signal),
    [kind, tab, partnerId],
  );

  useEffect(() => {
    const controller = new AbortController();
    load(1, controller.signal).then((result) => {
      if (controller.signal.aborted) return;
      setLoadingMore(false);
      setLoaded(
        result.ok
          ? { id, list: result.data, page: 1, error: null }
          : { id, list: NOTHING, page: 1, error: result },
      );
    });
    return () => controller.abort();
  }, [load, id]);

  const current = loaded?.id === id ? loaded : null;
  const hasNextPage =
    current !== null && current.error === null && current.page < current.list.totalPages;

  const fetchNextPage = useCallback(async () => {
    if (!current || loadingMore) return;
    setLoadingMore(true);
    const result = await load(current.page + 1);
    // Another tab was opened meanwhile: this page belongs to the old one.
    if (currentId.current !== id) return;
    setLoadingMore(false);
    if (!result.ok) return;
    const known = new Set(current.list.rows.map((row) => row.id));
    const added = result.data.rows.filter((row) => !known.has(row.id));
    setLoaded({
      ...current,
      list: { ...result.data, rows: [...current.list.rows, ...added] },
      page: current.page + 1,
    });
  }, [current, id, load, loadingMore]);

  return {
    rows: current?.list.rows ?? [],
    total: current && !current.error ? current.list.total : undefined,
    isPending: current === null,
    isError: current?.error != null,
    error: current?.error ?? null,
    refetch: () => setAttempt((count) => count + 1),
    hasNextPage,
    isFetchingNextPage: loadingMore,
    fetchNextPage,
  };
}
