import { invoke, isTauri } from "@tauri-apps/api/core";
import type {
  DuplicateMatch,
  ImportKind,
  ImportSource,
  ItemFields,
  ItemPreview,
  LibrarySnapshot,
  LibraryTransferResult,
  OcrSettings,
  SearchHit,
  UpdateTarget,
} from "./types";

export { isTauri };

export const api = {
  classifyPath: (path: string) => invoke<ImportKind>("classify_import_path", { path }),
  listItems: () => invoke<LibrarySnapshot>("list_items"),
  searchItems: (query: string, tags: string[]) =>
    invoke<SearchHit[]>("search_items", { query, tags }),
  findDuplicates: (paths: string[]) => invoke<DuplicateMatch[]>("find_duplicates", { paths }),
  importItem: (
    source: ImportSource,
    fields: { date: string; tags: string; description: string },
  ) => invoke<string>("import_item", { request: { ...source, ...fields } }),
  updateItem: (id: string, update: ItemFields) => invoke<void>("update_item", { id, update }),
  trashItem: (id: string) => invoke<void>("trash_item", { id }),
  revealItem: (id: string) => invoke<void>("reveal_item", { id }),
  itemPreview: (id: string) => invoke<ItemPreview>("item_preview", { id }),
  itemImage: (id: string) => invoke<ArrayBuffer>("item_image", { id }),
  exportLibrary: (destination: string) =>
    invoke<LibraryTransferResult>("export_library", { destination }),
  importLibrary: (source: string) =>
    invoke<LibraryTransferResult>("import_library_archive", { source }),
  ocrSettings: () => invoke<OcrSettings>("ocr_settings"),
  setOcrSettings: (enabled: boolean, languages: string[]) =>
    invoke<void>("set_ocr_settings", { settings: { enabled, languages } }),
  reindexLibrary: () => invoke<void>("reindex_library"),
  openExternalUrl: (url: string) => invoke<void>("open_external_url", { url }),
  updateTarget: () => invoke<UpdateTarget>("update_target"),
};

export function errorText(error: unknown) {
  return error instanceof Error ? error.message : String(error);
}
