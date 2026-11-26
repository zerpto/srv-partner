import { useCallback, useEffect, useRef, useState } from "react";
import type { ApiError } from "./result";
import type { ListParams, Partner, PartnerKind } from "./types";
import { useClient } from "./use-client";

const PER_PAGE = 25;

type Loaded = {
  /** What was asked, so an answer to an older question is never shown. */
  id: string;
  rows: Partner[];
  page: number;
  totalPages: number;
  error: ApiError | null;
};

/**
 * The partners of `kind` matching `filter`, one page at a time ("load more"): `rows` is every
 * loaded page. Shaped as `TableList` for `DataTable`. Reloads from page 1 when the filter or the
 * order changes, or after `refetch`.
 */
export function usePartnerList(
  kind: PartnerKind,
  { status, q, categoryId, sort }: Omit<ListParams, "page" | "perPage">,
) {
  const client = useClient();
  const [attempt, setAttempt] = useState(0);
  const [loaded, setLoaded] = useState<Loaded | null>(null);
  const [loadingMore, setLoadingMore] = useState(false);
  const id = `${kind}|${status ?? ""}|${categoryId ?? ""}|${sort ?? ""}|${q ?? ""}|${attempt}`;
  const currentId = useRef(id);
  currentId.current = id;

  useEffect(() => {
    const controller = new AbortController();
    const params = { status, q, categoryId, sort, page: 1, perPage: PER_PAGE };
    client.list(kind, params, controller.signal).then((result) => {
      if (controller.signal.aborted) return;
      setLoadingMore(false);
      setLoaded(
        result.ok
          ? {
              id,
              rows: result.data.data,
              page: 1,
              totalPages: result.data.meta.pagination.total_pages,
              error: null,
            }
          : { id, rows: [], page: 1, totalPages: 1, error: result },
      );
    });
    return () => controller.abort();
  }, [client, kind, status, q, categoryId, sort, id]);

  const current = loaded?.id === id ? loaded : null;
  const hasNextPage =
    current !== null && current.error === null && current.page < current.totalPages;

  const fetchNextPage = useCallback(async () => {
    if (!current || loadingMore) return;
    setLoadingMore(true);
    const result = await client.list(kind, {
      status,
      q,
      categoryId,
      sort,
      page: current.page + 1,
      perPage: PER_PAGE,
    });
    // The filter changed meanwhile: this page belongs to another list.
    if (currentId.current !== id) return;
    setLoadingMore(false);
    if (!result.ok) return;
    const known = new Set(current.rows.map((row) => row.id));
    setLoaded({
      ...current,
      rows: [...current.rows, ...result.data.data.filter((row) => !known.has(row.id))],
      page: current.page + 1,
      totalPages: result.data.meta.pagination.total_pages,
    });
  }, [client, current, id, kind, loadingMore, q, status, categoryId, sort]);

  return {
    rows: current?.rows ?? [],
    isPending: current === null,
    isError: current?.error != null,
    error: current?.error ?? null,
    refetch: () => setAttempt((count) => count + 1),
    hasNextPage,
    isFetchingNextPage: loadingMore,
    fetchNextPage,
  };
}
