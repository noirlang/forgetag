import React from "react";
import { FilePlus2, X } from "lucide-react";
import {
  Button,
  Confirm,
  Dialog,
  Field,
  IconButton,
  Input,
  Pill,
  Textarea,
  toast,
} from "@noirlang/components";
import { api } from "../api";
import { fileNameFromPath } from "../format";
import { useI18n, type MessageKey } from "../i18n";
import type { DuplicateMatch, ImportDraft, ItemFields, LibraryItem } from "../types";
import type { AddMode } from "../use-import";

function MetadataFields({
  fields,
  showTitle,
  titleError,
  onChange,
}: {
  fields: { title?: string; date: string; tags: string; description: string };
  showTitle: boolean;
  titleError?: string;
  onChange: (field: keyof ItemFields, value: string) => void;
}) {
  const { t } = useI18n();

  return (
    <div className="form-grid">
      {showTitle ? (
        <Field label={t("field.title")} error={titleError}>
          <Input
            data-autofocus
            value={fields.title ?? ""}
            onChange={(event) => onChange("title", event.target.value)}
          />
        </Field>
      ) : null}
      <Field label={t("field.date")} className={showTitle ? undefined : "wide"}>
        <Input
          value={fields.date}
          inputMode="numeric"
          placeholder="2026-05-24"
          onChange={(event) => onChange("date", event.target.value)}
        />
      </Field>
      <Field label={t("field.tags")} hint={t("field.tagsHint")} className="wide">
        <Input
          value={fields.tags}
          placeholder={t("field.tagsPlaceholder")}
          onChange={(event) => onChange("tags", event.target.value)}
        />
      </Field>
      <Field label={t("field.notes")} className="wide">
        <Textarea
          value={fields.description}
          placeholder={t("field.notesPlaceholder")}
          onChange={(event) => onChange("description", event.target.value)}
        />
      </Field>
    </div>
  );
}

export function AddDialog({
  draft,
  duplicates,
  busy,
  onMore,
  onUpdate,
  onRemove,
  onCancel,
  onAdd,
}: {
  draft: ImportDraft | null;
  duplicates: DuplicateMatch[];
  busy: null | "checking" | { current: number; total: number };
  onMore: () => void;
  onUpdate: (field: keyof ItemFields, value: string) => void;
  onRemove: (path: string) => void;
  onCancel: () => void;
  onAdd: (mode: AddMode) => void;
}) {
  const { t, plural } = useI18n();
  const count = draft?.sources.length ?? 0;
  const single = count === 1 ? draft?.sources[0] : undefined;
  const allDuplicates = count > 0 && duplicates.length >= count;
  const working = busy !== null;
  const busyLabel =
    busy === "checking"
      ? t("add.checking")
      : busy
        ? t("add.copying", { current: busy.current, total: busy.total })
        : null;

  return (
    <Dialog
      open={draft !== null}
      onClose={() => {
        if (!working) onCancel();
      }}
      size="lg"
      title={count > 1 ? t("add.titleMany", { count }) : t("add.title")}
      description={t("add.dropHint")}
      closeLabel={t("common.close")}
      footer={
        <>
          <Button tone="quiet" disabled={working} onClick={onCancel}>
            {t("common.cancel")}
          </Button>
          {duplicates.length > 0 ? (
            <>
              <Button
                busy={allDuplicates && working}
                disabled={working}
                onClick={() => onAdd("all")}
              >
                {allDuplicates ? (busyLabel ?? t("add.anyway")) : t("add.anyway")}
              </Button>
              {allDuplicates ? null : (
                <Button tone="primary" busy={working} onClick={() => onAdd("skip")}>
                  {busyLabel ?? t("add.skip")}
                </Button>
              )}
            </>
          ) : (
            <Button tone="primary" busy={working} onClick={() => onAdd("check")}>
              {busyLabel ?? t("add.confirm")}
            </Button>
          )}
        </>
      }
    >
      {draft ? (
        <div className="add-body">
          <div className="source-head">
            <ul className="source-list">
              {draft.sources.map((source) => (
                <li key={source.source}>
                  {duplicates.some((duplicate) => duplicate.source === source.source) ? (
                    <Pill tone="yellow">{t("add.exists")}</Pill>
                  ) : (
                    <Pill>{t(`kindOne.${source.kind}` as MessageKey)}</Pill>
                  )}
                  <span title={source.source}>{fileNameFromPath(source.source)}</span>
                  <small title={source.source}>{source.source}</small>
                  <IconButton
                    label={t("add.remove", { name: fileNameFromPath(source.source) })}
                    size="sm"
                    disabled={working}
                    onClick={() => onRemove(source.source)}
                  >
                    <X size={14} />
                  </IconButton>
                </li>
              ))}
            </ul>
            <Button tone="quiet" size="sm" disabled={working} onClick={onMore}>
              <FilePlus2 size={15} aria-hidden="true" />
              {t("add.more")}
            </Button>
          </div>

          <MetadataFields
            fields={{ ...draft, title: single?.title }}
            showTitle={single !== undefined}
            onChange={onUpdate}
          />

          {duplicates.length > 0 ? (
            <div className="duplicate-note" role="status">
              <strong>{plural("add.duplicate", duplicates.length)}</strong>
              <small>
                {duplicates
                  .map((duplicate) => `${fileNameFromPath(duplicate.source)}: ${duplicate.title}`)
                  .join(", ")}
              </small>
            </div>
          ) : null}
        </div>
      ) : null}
    </Dialog>
  );
}

export function EditDialog({
  item,
  onClose,
  onSaved,
}: {
  item: LibraryItem | null;
  onClose: () => void;
  onSaved: () => Promise<void>;
}) {
  const { t, errorMessage } = useI18n();
  const [fields, setFields] = React.useState<ItemFields | null>(null);
  const [titleError, setTitleError] = React.useState<string>();
  const [saving, setSaving] = React.useState(false);

  React.useEffect(() => {
    setTitleError(undefined);
    setFields(
      item
        ? { title: item.title, date: item.date, tags: item.tags, description: item.description }
        : null,
    );
  }, [item]);

  async function save() {
    if (!item || !fields) return;
    if (!fields.title.trim()) {
      setTitleError(t("field.titleRequired"));
      return;
    }

    setSaving(true);
    try {
      await api.updateItem(item.id, fields);
      await onSaved();
      toast(t("toast.saved"));
      onClose();
    } catch (error) {
      toast.error(errorMessage(error));
    } finally {
      setSaving(false);
    }
  }

  return (
    <Dialog
      open={item !== null}
      onClose={onClose}
      size="lg"
      title={t("edit.title")}
      closeLabel={t("common.close")}
      footer={
        <>
          <Button tone="quiet" onClick={onClose}>
            {t("common.cancel")}
          </Button>
          <Button tone="primary" busy={saving} onClick={save}>
            {t("common.save")}
          </Button>
        </>
      }
    >
      {fields ? (
        <MetadataFields
          fields={fields}
          showTitle
          titleError={titleError}
          onChange={(field, value) => {
            if (field === "title") setTitleError(undefined);
            setFields((current) => (current ? { ...current, [field]: value } : current));
          }}
        />
      ) : null}
    </Dialog>
  );
}

export function TrashDialog({
  item,
  onClose,
  onTrashed,
}: {
  item: LibraryItem | null;
  onClose: () => void;
  onTrashed: () => Promise<void>;
}) {
  const { t, errorMessage } = useI18n();
  const [busy, setBusy] = React.useState(false);
  const titleRef = React.useRef("");
  if (item) titleRef.current = item.title;

  async function confirm() {
    if (!item) return;
    setBusy(true);
    try {
      await api.trashItem(item.id);
      await onTrashed();
      toast(t("toast.trashed"));
      onClose();
    } catch (error) {
      toast.error(errorMessage(error));
    } finally {
      setBusy(false);
    }
  }

  return (
    <Confirm
      open={item !== null}
      onClose={onClose}
      onConfirm={confirm}
      danger
      busy={busy}
      title={t("trash.title")}
      confirmLabel={t("trash.confirm")}
      cancelLabel={t("common.cancel")}
    >
      {t("trash.body", { title: titleRef.current })}
    </Confirm>
  );
}
