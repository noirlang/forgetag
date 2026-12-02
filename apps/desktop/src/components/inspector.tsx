import React from "react";
import { FolderOpen, Pencil, Trash2 } from "lucide-react";
import { Button, IconButton, Pill, Skeleton } from "@noirlang/components";
import { api, isTauri } from "../api";
import { formatDate, formatSize, itemIcon, parseTags } from "../format";
import { useI18n, type MessageKey } from "../i18n";
import type { ItemPreview, LibraryItem, Listing } from "../types";
import { Highlight } from "./highlight";

function usePreview(item: LibraryItem) {
  const { errorMessage } = useI18n();
  const [preview, setPreview] = React.useState<ItemPreview | null>(null);
  const [imageUrl, setImageUrl] = React.useState<string | null>(null);
  const [error, setError] = React.useState<string | null>(null);
  const messageRef = React.useRef(errorMessage);
  messageRef.current = errorMessage;

  React.useEffect(() => {
    if (!isTauri()) return;

    let cancelled = false;
    let objectUrl: string | null = null;
    setPreview(null);
    setImageUrl(null);
    setError(null);

    void (async () => {
      try {
        const next = await api.itemPreview(item.id);
        if (cancelled) return;
        setPreview(next);

        if ((next.previewType === "image" || next.previewType === "pdf") && !next.needsPdfTools) {
          const bytes = await api.itemImage(item.id);
          if (cancelled) return;
          objectUrl = URL.createObjectURL(new Blob([bytes], { type: next.mime ?? undefined }));
          setImageUrl(objectUrl);
        }
      } catch (caught) {
        if (!cancelled) setError(messageRef.current(caught));
      }
    })();

    return () => {
      cancelled = true;
      if (objectUrl) URL.revokeObjectURL(objectUrl);
    };
  }, [item.id, item.indexState, item.managedPath]);

  return { preview, imageUrl, error, setError };
}

function ListingView({ listing }: { listing: Listing }) {
  const { t, plural, locale } = useI18n();
  if (!listing.supported) return <p className="inspector-note">{t("preview.unlisted")}</p>;

  return (
    <section className="inspector-section">
      <h3>
        {t("preview.contents")}
        <small>{plural("preview.entries", listing.total)}</small>
      </h3>
      <ul className="listing">
        {listing.entries.map((entry) => (
          <li key={entry.name}>
            <span title={entry.name}>{entry.name}</span>
            {entry.isDir ? null : <small>{formatSize(entry.size, locale)}</small>}
          </li>
        ))}
      </ul>
    </section>
  );
}

function Detail({ label, children, mono }: { label: MessageKey; children: React.ReactNode; mono?: boolean }) {
  const { t } = useI18n();
  return (
    <div>
      <dt>{t(label)}</dt>
      <dd className={mono ? "mono" : undefined}>{children}</dd>
    </div>
  );
}

function ItemInspector({
  item,
  query,
  onReveal,
  onEdit,
  onTrash,
}: {
  item: LibraryItem;
  query: string;
  onReveal: (id: string) => void;
  onEdit: (item: LibraryItem) => void;
  onTrash: (item: LibraryItem) => void;
}) {
  const { t, locale } = useI18n();
  const { preview, imageUrl, error, setError } = usePreview(item);
  const Icon = itemIcon(item);
  const tags = parseTags(item.tags);
  const kindLabel = `kindOne.${item.kind}` as MessageKey;
  const wantsImage =
    (preview?.previewType === "image" || preview?.previewType === "pdf") && !preview.needsPdfTools;

  return (
    <div className="inspector-body">
      {wantsImage && !error ? (
        <figure className="preview-frame">
          {imageUrl ? (
            <img
              src={imageUrl}
              alt={t("preview.alt", { title: item.title })}
              onError={() => setError(t("preview.imageError"))}
            />
          ) : (
            <Skeleton height={200} radius={8} />
          )}
        </figure>
      ) : null}

      <header className="inspector-head">
        <span className="kind-tile">
          <Icon size={17} aria-hidden="true" />
        </span>
        <h2 title={item.title}>
          <Highlight text={item.title} query={query} />
        </h2>
      </header>

      <div className="inspector-actions">
        <Button tone="primary" onClick={() => onReveal(item.id)}>
          <FolderOpen size={16} aria-hidden="true" />
          {t("inspector.reveal")}
        </Button>
        <IconButton label={t("inspector.edit")} tone="secondary" onClick={() => onEdit(item)}>
          <Pencil size={16} />
        </IconButton>
        <IconButton label={t("inspector.trash")} tone="secondary" onClick={() => onTrash(item)}>
          <Trash2 size={16} />
        </IconButton>
      </div>

      {item.indexState === "pending" ? <p className="inspector-note">{t("inspector.indexing")}</p> : null}
      {item.indexError ? <p className="inspector-note warn">{t("inspector.partial")}</p> : null}
      {error ? <p className="inspector-note">{error}</p> : null}
      {preview?.needsPdfTools ? <p className="inspector-note">{t("preview.needsPoppler")}</p> : null}

      {tags.length > 0 ? (
        <div className="inspector-tags">
          {tags.map((tag) => (
            <Pill key={tag}>
              <Highlight text={tag} query={query} />
            </Pill>
          ))}
        </div>
      ) : null}

      {item.description ? (
        <section className="inspector-section">
          <h3>{t("inspector.notes")}</h3>
          <p className="notes">
            <Highlight text={item.description} query={query} />
          </p>
        </section>
      ) : null}

      {!preview && !error && isTauri() ? <Skeleton height={96} radius={8} /> : null}

      {preview?.ocr ? (
        <section className="inspector-section">
          <h3>{t("preview.ocr")}</h3>
          <pre className="text-preview reading">
            <Highlight text={preview.ocr} query={query} />
          </pre>
        </section>
      ) : null}

      {preview && preview.text !== null ? (
        <section className="inspector-section">
          <h3>{t("preview.contents")}</h3>
          <pre className="text-preview">
            <Highlight text={preview.text} query={query} />
            {preview.truncated ? "\n…" : ""}
          </pre>
        </section>
      ) : null}

      {preview?.listing ? <ListingView listing={preview.listing} /> : null}

      {preview?.extracted ? (
        <details className="inspector-section">
          <summary>{t("preview.document")}</summary>
          <pre className="text-preview reading">
            <Highlight text={preview.extracted} query={query} />
          </pre>
        </details>
      ) : null}

      <dl className="details">
        <Detail label="inspector.type">{t(kindLabel)}</Detail>
        <Detail label="inspector.added">{formatDate(item.date, locale)}</Detail>
        {item.size !== null ? <Detail label="inspector.size">{formatSize(item.size, locale)}</Detail> : null}
        <Detail label="inspector.stored" mono>
          {item.managedPath}
        </Detail>
        <Detail label="inspector.source" mono>
          <Highlight text={item.source} query={query} />
        </Detail>
      </dl>
    </div>
  );
}

export function Inspector({
  item,
  libraryEmpty,
  query,
  onReveal,
  onEdit,
  onTrash,
}: {
  item: LibraryItem | null;
  libraryEmpty: boolean;
  query: string;
  onReveal: (id: string) => void;
  onEdit: (item: LibraryItem) => void;
  onTrash: (item: LibraryItem) => void;
}) {
  const { t } = useI18n();

  if (!item) {
    return libraryEmpty ? null : <p className="inspector-empty">{t("inspector.empty")}</p>;
  }

  return (
    <ItemInspector
      key={item.id}
      item={item}
      query={query}
      onReveal={onReveal}
      onEdit={onEdit}
      onTrash={onTrash}
    />
  );
}
