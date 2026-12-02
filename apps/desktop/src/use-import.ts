import React from "react";
import { toast } from "@noirlang/components";
import { api, isTauri } from "./api";
import { fileNameFromPath } from "./format";
import { useI18n } from "./i18n";
import type { DuplicateMatch, ImportDraft, ImportKind, ImportSource, ItemFields } from "./types";

const archiveExtensions = new Set(["zip", "rar", "7z", "tar", "gz", "bz2", "xz", "tgz"]);

function todayIso() {
  const now = new Date();
  const local = new Date(now.getTime() - now.getTimezoneOffset() * 60_000);
  return local.toISOString().slice(0, 10);
}

function toSource(kind: ImportKind, source: string): ImportSource {
  return { kind, source, title: fileNameFromPath(source).replace(/\.[^.]+$/, "") };
}

function inferKind(path: string): ImportKind {
  const extension = fileNameFromPath(path).split(".").pop()?.toLowerCase() ?? "";
  return archiveExtensions.has(extension) ? "archive" : "file";
}

export type AddMode = "check" | "all" | "skip";

export function useImport({
  refresh,
  onAdded,
  clearProgress,
}: {
  refresh: () => Promise<void>;
  onAdded: (id: string) => void;
  clearProgress: () => void;
}) {
  const { t, plural, errorMessage } = useI18n();
  const [draft, setDraft] = React.useState<ImportDraft | null>(null);
  const [duplicates, setDuplicates] = React.useState<DuplicateMatch[]>([]);
  const [busy, setBusy] = React.useState<null | "checking" | { current: number; total: number }>(null);

  const mergeSources = React.useCallback((sources: ImportSource[]) => {
    setDuplicates([]);
    setDraft((current) => {
      if (!current) return { sources, date: todayIso(), tags: "", description: "" };
      const known = new Set(current.sources.map((source) => source.source));
      return {
        ...current,
        sources: [...current.sources, ...sources.filter((source) => !known.has(source.source))],
      };
    });
  }, []);

  const addPaths = React.useCallback(
    async (paths: string[]) => {
      const sources = await Promise.all(
        paths.map(async (path) =>
          toSource(await api.classifyPath(path).catch(() => inferKind(path)), path),
        ),
      );
      mergeSources(sources);
    },
    [mergeSources],
  );

  const choose = React.useCallback(
    async (kind: ImportKind) => {
      if (!isTauri()) {
        toast({ title: t("toast.desktopOnly"), tone: "info" });
        return;
      }

      try {
        const { open } = await import("@tauri-apps/plugin-dialog");
        const selection = await open({
          multiple: true,
          directory: kind === "folder",
          filters:
            kind === "archive"
              ? [{ name: t("add.archive"), extensions: [...archiveExtensions] }]
              : undefined,
        });
        if (selection && selection.length > 0) {
          mergeSources(selection.map((path) => toSource(kind, path)));
        }
      } catch (error) {
        toast.error(errorMessage(error));
      }
    },
    [errorMessage, mergeSources, t],
  );

  function update(field: keyof ItemFields, value: string) {
    setDraft((current) => {
      if (!current) return current;
      if (field !== "title") return { ...current, [field]: value };
      return {
        ...current,
        sources: current.sources.map((source, index) =>
          index === 0 ? { ...source, title: value } : source,
        ),
      };
    });
  }

  function removeSource(path: string) {
    setDuplicates((current) => current.filter((duplicate) => duplicate.source !== path));
    setDraft((current) => {
      if (!current) return current;
      const sources = current.sources.filter((source) => source.source !== path);
      return sources.length > 0 ? { ...current, sources } : null;
    });
  }

  function cancel() {
    setDraft(null);
    setDuplicates([]);
  }

  async function add(mode: AddMode) {
    if (!draft || busy) return;

    try {
      if (mode === "check") {
        setBusy("checking");
        const found = await api.findDuplicates(draft.sources.map((source) => source.source));
        if (found.length > 0) {
          setDuplicates(found);
          return;
        }
      }

      const skipped = new Set(mode === "skip" ? duplicates.map((item) => item.source) : []);
      const queue = draft.sources.filter((source) => !skipped.has(source.source));
      const failed: ImportSource[] = [];
      let lastError = "";
      let lastId: string | null = null;

      for (const [index, source] of queue.entries()) {
        setBusy({ current: index + 1, total: queue.length });
        try {
          lastId = await api.importItem(
            { ...source, title: source.title.trim() || fileNameFromPath(source.source) },
            { date: draft.date, tags: draft.tags, description: draft.description },
          );
        } catch (error) {
          failed.push(source);
          lastError = errorMessage(error);
        }
      }

      await refresh();
      if (lastId) onAdded(lastId);
      setDuplicates([]);

      const added = queue.length - failed.length;
      if (added > 0) toast(plural("toast.added", added));
      if (failed.length > 0) {
        setDraft({ ...draft, sources: failed });
        toast.error(t("toast.failed", { count: failed.length }), lastError);
      } else {
        setDraft(null);
      }
    } catch (error) {
      toast.error(errorMessage(error));
    } finally {
      clearProgress();
      setBusy(null);
    }
  }

  return { draft, duplicates, busy, addPaths, choose, update, removeSource, cancel, add };
}
