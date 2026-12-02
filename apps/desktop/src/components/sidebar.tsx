import { Archive, File, Folder, Library, Tag, type LucideIcon } from "lucide-react";
import { Spinner } from "@noirlang/components";
import { useI18n, type MessageKey } from "../i18n";
import type { IndexProgress, KindFilter, TagCount } from "../types";

const kinds: Array<{ value: KindFilter; label: MessageKey; icon: LucideIcon }> = [
  { value: "all", label: "kind.all", icon: Library },
  { value: "file", label: "kind.file", icon: File },
  { value: "folder", label: "kind.folder", icon: Folder },
  { value: "archive", label: "kind.archive", icon: Archive },
];

export function Sidebar({
  kind,
  counts,
  tags,
  selectedTags,
  indexing,
  pending,
  onKind,
  onToggleTag,
}: {
  kind: KindFilter;
  counts: Record<KindFilter, number>;
  tags: TagCount[];
  selectedTags: string[];
  indexing: IndexProgress | null;
  pending: number;
  onKind: (kind: KindFilter) => void;
  onToggleTag: (tag: string) => void;
}) {
  const { t } = useI18n();
  const waiting = indexing?.pending ?? pending;

  return (
    <div className="rail">
      <nav aria-label={t("nav.library")}>
        <h2>{t("nav.library")}</h2>
        {kinds.map(({ value, label, icon: Icon }) => (
          <button
            key={value}
            type="button"
            className="rail-item"
            aria-current={kind === value ? "true" : undefined}
            onClick={() => onKind(value)}
          >
            <Icon size={16} aria-hidden="true" />
            <span>{t(label)}</span>
            <small>{counts[value]}</small>
          </button>
        ))}
      </nav>

      {tags.length > 0 ? (
        <nav className="rail-tags" aria-label={t("nav.tags")}>
          <h2>{t("nav.tags")}</h2>
          <div>
            {tags.map((tag) => (
              <button
                key={tag.name}
                type="button"
                className="rail-item"
                aria-pressed={selectedTags.includes(tag.name)}
                disabled={tag.count === 0 && !selectedTags.includes(tag.name)}
                onClick={() => onToggleTag(tag.name)}
              >
                <Tag size={15} aria-hidden="true" />
                <span title={tag.name}>{tag.name}</span>
                <small>{tag.count}</small>
              </button>
            ))}
          </div>
        </nav>
      ) : null}

      {waiting > 0 ? (
        <p className="rail-status" role="status">
          <Spinner size={13} />
          <span title={indexing?.current ?? undefined}>{t("index.running", { count: waiting })}</span>
        </p>
      ) : null}
    </div>
  );
}
