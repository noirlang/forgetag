import React from "react";
import { X } from "lucide-react";
import { Button, Empty, IconButton, Skeleton } from "@noirlang/components";
import { formatDate, formatSize, itemIcon } from "../format";
import { useI18n } from "../i18n";
import type { LibraryItem } from "../types";
import { Highlight } from "./highlight";

function ItemRow({
  item,
  query,
  snippet,
  selected,
  onSelect,
  onOpen,
}: {
  item: LibraryItem;
  query: string;
  snippet: string | null | undefined;
  selected: boolean;
  onSelect: (id: string) => void;
  onOpen: (id: string) => void;
}) {
  const { locale } = useI18n();
  const Icon = itemIcon(item);

  return (
    <div
      id={`item-${item.id}`}
      role="option"
      aria-selected={selected}
      className="item-row"
      onClick={() => onSelect(item.id)}
      onDoubleClick={() => onOpen(item.id)}
    >
      <span className="kind-tile">
        <Icon size={17} aria-hidden="true" />
      </span>
      <span className="item-main">
        <strong>
          <Highlight text={item.title} query={query} />
        </strong>
        {item.tags ? (
          <em>
            <Highlight text={item.tags} query={query} />
          </em>
        ) : null}
        {snippet ? (
          <q>
            <Highlight text={snippet} query={query} />
          </q>
        ) : null}
      </span>
      <span className="item-meta">
        <time>{formatDate(item.date, locale)}</time>
        {item.size !== null ? <small>{formatSize(item.size, locale)}</small> : null}
      </span>
    </div>
  );
}

const MemoRow = React.memo(ItemRow);

export function ItemList({
  items,
  total,
  loaded,
  issues,
  query,
  snippets,
  selectedId,
  selectedTags,
  hasFilters,
  onSelect,
  onPick,
  onOpen,
  onTrash,
  onRemoveTag,
  onClearFilters,
  onAdd,
}: {
  items: LibraryItem[];
  total: number;
  loaded: boolean;
  issues: string[];
  query: string;
  snippets: Map<string, string | null>;
  selectedId: string | null;
  selectedTags: string[];
  hasFilters: boolean;
  onSelect: (id: string) => void;
  onPick: (id: string) => void;
  onOpen: (id: string) => void;
  onTrash: (id: string) => void;
  onRemoveTag: (tag: string) => void;
  onClearFilters: () => void;
  onAdd: React.ReactNode;
}) {
  const { t, plural } = useI18n();

  React.useEffect(() => {
    if (selectedId) {
      document.getElementById(`item-${selectedId}`)?.scrollIntoView({ block: "nearest" });
    }
  }, [selectedId]);

  function onKeyDown(event: React.KeyboardEvent) {
    if (items.length === 0) return;
    const index = items.findIndex((item) => item.id === selectedId);

    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      const step = event.key === "ArrowDown" ? 1 : -1;
      const next = Math.max(0, Math.min(items.length - 1, index + step));
      onSelect(items[next].id);
    } else if (event.key === "Home" || event.key === "End") {
      event.preventDefault();
      onSelect(items[event.key === "Home" ? 0 : items.length - 1].id);
    } else if (event.key === "Enter" && selectedId) {
      onOpen(selectedId);
    } else if (event.key === "Delete" && selectedId) {
      onTrash(selectedId);
    }
  }

  return (
    <section className="results" aria-label={t("list.label")}>
      <header className="results-head">
        <h1>{plural("list.count", items.length)}</h1>
        {selectedTags.map((tag) => (
          <span key={tag} className="filter-chip">
            {tag}
            <IconButton label={t("list.removeTag", { tag })} size="sm" onClick={() => onRemoveTag(tag)}>
              <X size={13} />
            </IconButton>
          </span>
        ))}
        {hasFilters ? (
          <Button tone="quiet" size="sm" onClick={onClearFilters}>
            {t("list.clearFilters")}
          </Button>
        ) : null}
      </header>

      {issues.length > 0 ? (
        <p className="results-issue" role="alert">
          {plural("issues", issues.length, { names: issues.join(", ") })}
        </p>
      ) : null}

      {!loaded ? (
        <div className="results-loading" aria-hidden="true">
          {[0, 1, 2, 3, 4].map((row) => (
            <Skeleton key={row} height={52} radius={11} />
          ))}
        </div>
      ) : items.length === 0 ? (
        total === 0 ? (
          <Empty title={t("empty.library.title")} action={onAdd}>
            {t("empty.library.body")}
          </Empty>
        ) : (
          <Empty
            title={t("empty.results.title")}
            action={
              <Button onClick={onClearFilters}>{t("list.clearFilters")}</Button>
            }
          >
            {t("empty.results.body")}
          </Empty>
        )
      ) : (
        <div
          className="item-list"
          role="listbox"
          tabIndex={0}
          aria-label={t("list.label")}
          aria-activedescendant={selectedId ? `item-${selectedId}` : undefined}
          onKeyDown={onKeyDown}
        >
          {items.map((item) => (
            <MemoRow
              key={item.id}
              item={item}
              query={query}
              snippet={snippets.get(item.id)}
              selected={item.id === selectedId}
              onSelect={onPick}
              onOpen={onOpen}
            />
          ))}
        </div>
      )}
    </section>
  );
}
