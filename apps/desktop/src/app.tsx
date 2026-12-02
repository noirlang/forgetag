import React from "react";
import { getVersion } from "@tauri-apps/api/app";
import {
  Archive,
  Download,
  FilePlus2,
  FolderPlus,
  ListFilter,
  Monitor,
  Moon,
  Plus,
  RefreshCw,
  Search,
  Settings,
  SquareSlash,
  Sun,
  Upload,
  X,
} from "lucide-react";
import {
  Button,
  CommandPalette,
  Glass,
  IconButton,
  Kbd,
  Menu,
  Progress,
  Sheet,
  Toolbar,
  toast,
  useTheme,
  type Command,
} from "@noirlang/components";
import logoUrl from "./assets/logo.png";
import { api, isTauri } from "./api";
import { Inspector } from "./components/inspector";
import { AddDialog, EditDialog, TrashDialog } from "./components/item-dialogs";
import { ItemList } from "./components/item-list";
import { SettingsDialog } from "./components/settings-dialog";
import { Sidebar } from "./components/sidebar";
import { formatSize } from "./format";
import { useI18n } from "./i18n";
import type { ImportKind, LibraryItem } from "./types";
import { useImport } from "./use-import";
import { useLibrary } from "./use-library";

function useMediaQuery(query: string) {
  const [matches, setMatches] = React.useState(() => window.matchMedia(query).matches);

  React.useEffect(() => {
    const media = window.matchMedia(query);
    const update = () => setMatches(media.matches);
    update();
    media.addEventListener("change", update);
    return () => media.removeEventListener("change", update);
  }, [query]);

  return matches;
}

function todayIso() {
  const now = new Date();
  return new Date(now.getTime() - now.getTimezoneOffset() * 60_000).toISOString().slice(0, 10);
}

export function App() {
  const { t, plural, locale, errorMessage } = useI18n();
  const { theme, resolved, setTheme } = useTheme();
  const library = useLibrary();
  const searchRef = React.useRef<HTMLInputElement>(null);
  const [version, setVersion] = React.useState("dev");
  const [isDragging, setIsDragging] = React.useState(false);
  const [transferring, setTransferring] = React.useState(false);
  const [paletteOpen, setPaletteOpen] = React.useState(false);
  const [settingsOpen, setSettingsOpen] = React.useState(false);
  const [filtersOpen, setFiltersOpen] = React.useState(false);
  const [inspectorOpen, setInspectorOpen] = React.useState(false);
  const [editing, setEditing] = React.useState<LibraryItem | null>(null);
  const [trashing, setTrashing] = React.useState<LibraryItem | null>(null);
  const compactInspector = useMediaQuery("(max-width: 900px)");
  const compactRail = useMediaQuery("(max-width: 760px)");

  const { refresh, setSelectedId, setTransfer, setQuery } = library;
  const clearProgress = React.useCallback(() => setTransfer(null), [setTransfer]);
  const imports = useImport({ refresh, onAdded: setSelectedId, clearProgress });
  const { addPaths, choose } = imports;

  const selectedId = library.selected?.id ?? null;
  const hasFilters =
    library.query.trim().length > 0 || library.selectedTags.length > 0 || library.kind !== "all";

  React.useEffect(() => {
    if (isTauri()) void getVersion().then(setVersion).catch(() => undefined);
  }, []);

  React.useEffect(() => {
    if (!isTauri()) return;

    let disposed = false;
    let cleanup: (() => void) | undefined;
    void import("@tauri-apps/api/webview").then(async ({ getCurrentWebview }) => {
      const unlisten = await getCurrentWebview().onDragDropEvent((event) => {
        if (event.payload.type === "enter" || event.payload.type === "over") {
          setIsDragging(true);
        } else if (event.payload.type === "leave") {
          setIsDragging(false);
        } else if (event.payload.type === "drop") {
          setIsDragging(false);
          if (event.payload.paths.length > 0) void addPaths(event.payload.paths);
        }
      });
      if (disposed) unlisten();
      else cleanup = unlisten;
    });

    return () => {
      disposed = true;
      cleanup?.();
    };
  }, [addPaths]);

  React.useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (!(event.metaKey || event.ctrlKey)) return;
      const key = event.key.toLowerCase();
      if (key === "k") {
        event.preventDefault();
        setPaletteOpen((open) => !open);
      } else if (key === "f") {
        event.preventDefault();
        searchRef.current?.focus();
        searchRef.current?.select();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  const selectItem = React.useCallback(
    (id: string) => {
      setSelectedId(id);
    },
    [setSelectedId],
  );

  const clickItem = React.useCallback(
    (id: string) => {
      setSelectedId(id);
      if (compactInspector) setInspectorOpen(true);
    },
    [compactInspector, setSelectedId],
  );

  const reveal = React.useCallback(
    async (id: string) => {
      setSelectedId(id);
      try {
        await api.revealItem(id);
        toast({ title: t("toast.revealed"), duration: 2200 });
      } catch (error) {
        toast.error(errorMessage(error));
      }
    },
    [errorMessage, setSelectedId, t],
  );

  const askTrash = React.useCallback(
    (id: string) => {
      const item = library.snapshot.items.find((candidate) => candidate.id === id);
      if (item) setTrashing(item);
    },
    [library.snapshot.items],
  );

  const exportLibrary = React.useCallback(async () => {
    if (!isTauri()) {
      toast({ title: t("toast.desktopOnly"), tone: "info" });
      return;
    }

    setTransferring(true);
    try {
      const { save } = await import("@tauri-apps/plugin-dialog");
      const destination = await save({
        defaultPath: `forgetag-library-${todayIso()}.zip`,
        filters: [{ name: "ZIP", extensions: ["zip"] }],
      });
      if (!destination) return;
      const result = await api.exportLibrary(destination);
      toast(t("toast.exported", { count: result.itemCount }));
    } catch (error) {
      toast.error(errorMessage(error));
    } finally {
      setTransfer(null);
      setTransferring(false);
    }
  }, [errorMessage, setTransfer, t]);

  const importLibrary = React.useCallback(async () => {
    if (!isTauri()) {
      toast({ title: t("toast.desktopOnly"), tone: "info" });
      return;
    }

    setTransferring(true);
    try {
      const { open } = await import("@tauri-apps/plugin-dialog");
      const selection = await open({
        multiple: false,
        filters: [{ name: "ZIP", extensions: ["zip"] }],
      });
      if (!selection) return;
      const result = await api.importLibrary(selection);
      await refresh();
      toast({
        title: t("toast.imported", { count: result.itemCount }),
        body:
          result.skippedCount > 0 ? t("toast.importSkipped", { skipped: result.skippedCount }) : undefined,
      });
    } catch (error) {
      toast.error(errorMessage(error));
    } finally {
      setTransfer(null);
      setTransferring(false);
    }
  }, [errorMessage, refresh, setTransfer, t]);

  const reindex = React.useCallback(async () => {
    try {
      await api.reindexLibrary();
      toast({ title: t("toast.reindex"), tone: "info" });
    } catch (error) {
      toast.error(errorMessage(error));
    }
  }, [errorMessage, t]);

  const nextTheme = theme === "system" ? (resolved === "dark" ? "light" : "dark") : theme === "dark" ? "light" : "system";
  const ThemeIcon = theme === "system" ? Monitor : theme === "dark" ? Moon : Sun;

  const addItems: Array<{ kind: ImportKind; label: string; icon: React.ReactNode }> = [
    { kind: "file", label: t("add.file"), icon: <FilePlus2 size={16} /> },
    { kind: "folder", label: t("add.folder"), icon: <FolderPlus size={16} /> },
    { kind: "archive", label: t("add.archive"), icon: <Archive size={16} /> },
  ];

  const addMenu = (
    <Menu
      align="end"
      label={t("common.add")}
      trigger={
        <Button tone="primary" size="sm">
          <Plus size={16} aria-hidden="true" />
          <span className="hide-narrow">{t("common.add")}</span>
        </Button>
      }
      items={addItems.map((item) => ({
        label: item.label,
        icon: item.icon,
        onSelect: () => void choose(item.kind),
      }))}
    />
  );

  const commands = React.useMemo<Command[]>(() => {
    const group = t("palette.actions");
    const themeName = t(nextTheme === "dark" ? "settings.dark" : nextTheme === "light" ? "settings.light" : "common.system");
    const actions: Command[] = [
      { id: "add-file", group, label: t("add.file"), icon: <FilePlus2 size={16} />, keywords: t("common.add"), onSelect: () => void choose("file") },
      { id: "add-folder", group, label: t("add.folder"), icon: <FolderPlus size={16} />, keywords: t("common.add"), onSelect: () => void choose("folder") },
      { id: "add-archive", group, label: t("add.archive"), icon: <Archive size={16} />, keywords: t("common.add"), onSelect: () => void choose("archive") },
      { id: "settings", group, label: t("nav.settings"), icon: <Settings size={16} />, onSelect: () => setSettingsOpen(true) },
      { id: "theme", group, label: t("palette.theme", { theme: themeName }), icon: <ThemeIcon size={16} />, onSelect: () => setTheme(nextTheme) },
      { id: "export", group, label: t("backup.export"), icon: <Download size={16} />, onSelect: () => void exportLibrary() },
      { id: "import", group, label: t("backup.import"), icon: <Upload size={16} />, onSelect: () => void importLibrary() },
      { id: "reindex", group, label: t("ocr.reindex"), icon: <RefreshCw size={16} />, onSelect: () => void reindex() },
    ];
    const itemsGroup = t("palette.items");
    const items = library.snapshot.items.slice(0, 300).map<Command>((item) => ({
      id: item.id,
      group: itemsGroup,
      label: item.title,
      hint: item.size !== null ? formatSize(item.size, locale) : undefined,
      keywords: `${item.tags} ${item.description}`,
      onSelect: () => {
        library.clearFilters();
        selectItem(item.id);
      },
    }));
    return [...actions, ...items];
  }, [ThemeIcon, choose, exportLibrary, importLibrary, library.clearFilters, library.snapshot.items, locale, nextTheme, reindex, selectItem, setTheme, t]);

  const sidebar = (
    <Sidebar
      kind={library.kind}
      counts={library.counts}
      tags={library.tags}
      selectedTags={library.selectedTags}
      indexing={library.indexing}
      pending={library.snapshot.pending}
      onKind={library.setKind}
      onToggleTag={library.toggleTag}
    />
  );

  const inspector = (
    <Inspector
      item={library.selected}
      libraryEmpty={library.snapshot.items.length === 0}
      query={library.query}
      onReveal={reveal}
      onEdit={setEditing}
      onTrash={setTrashing}
    />
  );

  const transfer = library.transfer;
  const transferValue = transfer && transfer.total > 0 ? transfer.done / transfer.total : undefined;
  const transferLabel =
    transfer?.label === "Library backup"
      ? t("progress.backup")
      : transfer?.label === "Library restore"
        ? t("progress.restore")
        : transfer?.label;

  return (
    <div className="shell">
      <Toolbar
        className="shell-bar"
        aria-label="forgetag"
        leading={
          <div className="brand">
            {compactRail ? (
              <IconButton label={t("nav.filters")} onClick={() => setFiltersOpen(true)}>
                <ListFilter size={17} />
              </IconButton>
            ) : null}
            <img src={logoUrl} alt="" />
            <span className="hide-narrow">forgetag</span>
          </div>
        }
        title={
          <div className="search-field" role="search">
            <Search size={16} aria-hidden="true" />
            <input
              ref={searchRef}
              type="search"
              aria-label={t("search.label")}
              placeholder={t("search.placeholder")}
              value={library.query}
              spellCheck={false}
              onChange={(event) => setQuery(event.target.value)}
              onKeyDown={(event) => {
                if (event.key === "Escape") setQuery("");
                if (event.key === "ArrowDown") {
                  event.preventDefault();
                  document.querySelector<HTMLElement>(".item-list")?.focus();
                }
              }}
            />
            {library.query ? (
              <IconButton label={t("search.clear")} size="sm" onClick={() => setQuery("")}>
                <X size={14} />
              </IconButton>
            ) : (
              <span className="search-keys" aria-hidden="true">
                <Kbd>Ctrl</Kbd>
                <Kbd>F</Kbd>
              </span>
            )}
          </div>
        }
        trailing={
          <>
            {addMenu}
            <IconButton label={`${t("search.commands")} (Ctrl K)`} onClick={() => setPaletteOpen(true)}>
              <SquareSlash size={17} />
            </IconButton>
            <IconButton label={t("nav.theme")} onClick={() => setTheme(nextTheme)}>
              <ThemeIcon size={17} />
            </IconButton>
            <IconButton label={t("nav.settings")} onClick={() => setSettingsOpen(true)}>
              <Settings size={17} />
            </IconButton>
          </>
        }
      />

      <div className="panes">
        {compactRail ? null : <aside className="pane-rail">{sidebar}</aside>}
        <main className="pane-results">
          <ItemList
            items={library.visible}
            total={library.snapshot.items.length}
            loaded={library.loaded}
            issues={library.snapshot.issues}
            query={library.query}
            snippets={library.snippets}
            selectedId={selectedId}
            selectedTags={library.selectedTags}
            hasFilters={hasFilters}
            onSelect={selectItem}
            onPick={clickItem}
            onOpen={reveal}
            onTrash={askTrash}
            onRemoveTag={library.toggleTag}
            onClearFilters={library.clearFilters}
            onAdd={addMenu}
          />
        </main>
        {compactInspector ? null : (
          <aside className="pane-inspector" aria-label={t("inspector.label")}>
            {inspector}
          </aside>
        )}
      </div>

      {compactInspector ? (
        <Sheet
          open={inspectorOpen}
          onClose={() => setInspectorOpen(false)}
          side="right"
          label={t("inspector.label")}
          closeLabel={t("common.close")}
        >
          {inspector}
        </Sheet>
      ) : null}

      {compactRail ? (
        <Sheet
          open={filtersOpen}
          onClose={() => setFiltersOpen(false)}
          side="right"
          label={t("nav.filters")}
          closeLabel={t("common.close")}
        >
          {sidebar}
        </Sheet>
      ) : null}

      {transfer ? (
        <Glass strong className="transfer-dock" refract={false} role="status">
          <span>
            <strong title={transferLabel}>{transferLabel}</strong>
            <small>
              {formatSize(transfer.done, locale)} / {formatSize(transfer.total, locale)}
            </small>
          </span>
          <Progress value={transferValue} label={transferLabel ?? ""} />
        </Glass>
      ) : null}

      {isDragging ? (
        <div className="drop-veil">
          <Glass strong className="drop-card" refract={false}>
            <Upload size={26} aria-hidden="true" />
            <strong>{t("add.drop")}</strong>
            <small>{t("add.dropHint")}</small>
          </Glass>
        </div>
      ) : null}

      <AddDialog
        draft={imports.draft}
        duplicates={imports.duplicates}
        busy={imports.busy}
        onMore={() => void choose("file")}
        onUpdate={imports.update}
        onRemove={imports.removeSource}
        onCancel={imports.cancel}
        onAdd={(mode) => void imports.add(mode)}
      />
      <EditDialog item={editing} onClose={() => setEditing(null)} onSaved={refresh} />
      <TrashDialog
        item={trashing}
        onClose={() => setTrashing(null)}
        onTrashed={async () => {
          setInspectorOpen(false);
          await refresh();
        }}
      />
      <SettingsDialog
        open={settingsOpen}
        version={version}
        pending={library.indexing?.pending ?? library.snapshot.pending}
        transferring={transferring}
        onClose={() => setSettingsOpen(false)}
        onExport={() => void exportLibrary()}
        onImport={() => void importLibrary()}
      />
      <CommandPalette
        open={paletteOpen}
        onClose={() => setPaletteOpen(false)}
        commands={commands}
        placeholder={t("palette.placeholder")}
        empty={t("palette.empty")}
      />
      <span className="sr-only" role="status">
        {plural("list.count", library.visible.length)}
      </span>
    </div>
  );
}
