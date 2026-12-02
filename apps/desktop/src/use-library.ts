import React from "react";
import { toast } from "@noirlang/components";
import { api, isTauri } from "./api";
import { foldText } from "./components/highlight";
import { parseTags } from "./format";
import { useI18n } from "./i18n";
import type {
  IndexProgress,
  KindFilter,
  LibrarySnapshot,
  SearchHit,
  TransferProgress,
} from "./types";

const emptySnapshot: LibrarySnapshot = { items: [], tags: [], issues: [], pending: 0 };

export function useLibrary() {
  const { errorMessage } = useI18n();
  const [snapshot, setSnapshot] = React.useState(emptySnapshot);
  const [loaded, setLoaded] = React.useState(false);
  const [query, setQuery] = React.useState("");
  const [selectedTags, setSelectedTags] = React.useState<string[]>([]);
  const [kind, setKind] = React.useState<KindFilter>("all");
  const [hits, setHits] = React.useState<SearchHit[] | null>(null);
  const [selectedId, setSelectedId] = React.useState<string | null>(null);
  const [transfer, setTransfer] = React.useState<TransferProgress | null>(null);
  const [indexing, setIndexing] = React.useState<IndexProgress | null>(null);
  const errorRef = React.useRef(errorMessage);
  errorRef.current = errorMessage;

  const refresh = React.useCallback(async () => {
    if (!isTauri()) {
      setLoaded(true);
      return;
    }

    try {
      const next = await api.listItems();
      setSnapshot(next);
      setSelectedId((current) =>
        current && next.items.some((item) => item.id === current) ? current : null,
      );
    } catch (error) {
      toast.error(errorRef.current(error));
    } finally {
      setLoaded(true);
    }
  }, []);

  React.useEffect(() => {
    void refresh();
    if (!isTauri()) return;

    let disposed = false;
    const cleanups: Array<() => void> = [];
    const keep = (cleanup: () => void) => {
      if (disposed) cleanup();
      else cleanups.push(cleanup);
    };

    void import("@tauri-apps/api/event").then(async ({ listen }) => {
      keep(await listen<TransferProgress>("transfer-progress", (event) => setTransfer(event.payload)));
      keep(
        await listen<IndexProgress>("index-progress", (event) =>
          setIndexing(event.payload.pending > 0 ? event.payload : null),
        ),
      );
      keep(await listen("library-changed", () => void refresh()));
    });

    return () => {
      disposed = true;
      cleanups.forEach((cleanup) => cleanup());
    };
  }, [refresh]);

  React.useEffect(() => {
    if (!query.trim() && selectedTags.length === 0) {
      setHits(null);
      return;
    }
    if (!isTauri()) return;

    let cancelled = false;
    const timer = window.setTimeout(() => {
      api
        .searchItems(query, selectedTags)
        .then((next) => {
          if (!cancelled) setHits(next);
        })
        .catch((error) => {
          if (!cancelled) toast.error(errorRef.current(error));
        });
    }, 120);

    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [query, selectedTags, snapshot]);

  // Search and tags scope the kind counts, so each count is what a click will show.
  const scoped = React.useMemo(() => {
    if (!hits) return snapshot.items;
    const byId = new Map(snapshot.items.map((item) => [item.id, item]));
    return hits.flatMap((hit) => byId.get(hit.id) ?? []);
  }, [hits, snapshot.items]);

  const counts = React.useMemo(() => {
    const result: Record<KindFilter, number> = { all: scoped.length, file: 0, folder: 0, archive: 0 };
    for (const item of scoped) {
      if (item.kind in result) result[item.kind] += 1;
    }
    return result;
  }, [scoped]);

  const visible = React.useMemo(
    () => (kind === "all" ? scoped : scoped.filter((item) => item.kind === kind)),
    [kind, scoped],
  );

  const tags = React.useMemo(() => {
    const tagCounts = new Map<string, number>();
    for (const item of visible) {
      for (const tag of new Set(parseTags(item.tags).map(foldText))) {
        tagCounts.set(tag, (tagCounts.get(tag) ?? 0) + 1);
      }
    }
    return snapshot.tags.map((tag) => ({
      name: tag.name,
      count: tagCounts.get(foldText(tag.name)) ?? 0,
    }));
  }, [snapshot.tags, visible]);

  const snippets = React.useMemo(
    () => new Map(hits?.map((hit) => [hit.id, hit.snippet]) ?? []),
    [hits],
  );

  // Keep a visible selection without overriding an explicit choice that is still listed.
  const selected = visible.find((item) => item.id === selectedId) ?? visible[0] ?? null;

  const toggleTag = React.useCallback((tag: string) => {
    setSelectedTags((current) =>
      current.includes(tag) ? current.filter((item) => item !== tag) : [...current, tag],
    );
  }, []);

  const clearFilters = React.useCallback(() => {
    setSelectedTags([]);
    setKind("all");
    setQuery("");
  }, []);

  return {
    snapshot,
    loaded,
    query,
    setQuery,
    selectedTags,
    toggleTag,
    kind,
    setKind,
    counts,
    tags,
    visible,
    snippets,
    selected,
    setSelectedId,
    transfer,
    setTransfer,
    indexing,
    refresh,
    clearFilters,
  };
}
