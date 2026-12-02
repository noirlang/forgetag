import { Archive, File, FileImage, FileText, Folder, type LucideIcon } from "lucide-react";
import type { Locale } from "./i18n";
import type { LibraryItem } from "./types";

const imageExtensions = new Set(["png", "jpg", "jpeg", "webp", "gif", "bmp", "tif", "tiff"]);
const documentExtensions = new Set(["pdf", "txt", "md", "doc", "docx", "odt", "rtf", "csv"]);

export function fileNameFromPath(path: string) {
  const parts = path.split(/[\\/]/).filter(Boolean);
  return parts[parts.length - 1] ?? path;
}

export function formatSize(bytes: number, locale: Locale) {
  if (bytes < 1024) return `${bytes} B`;
  const units = ["KB", "MB", "GB", "TB"];
  let value = bytes / 1024;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  const number = new Intl.NumberFormat(locale, {
    maximumFractionDigits: value >= 10 ? 0 : 1,
  }).format(value);
  return `${number} ${units[unit]}`;
}

/** Dates are free text in metadata, so only real ISO dates are localized. */
export function formatDate(value: string, locale: Locale) {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(value.trim());
  if (!match) return value;
  const date = new Date(Number(match[1]), Number(match[2]) - 1, Number(match[3]));
  if (date.getMonth() !== Number(match[2]) - 1) return value;
  return new Intl.DateTimeFormat(locale, { day: "numeric", month: "short", year: "numeric" }).format(date);
}

export function parseTags(value: string) {
  const seen = new Set<string>();
  return value
    .split(",")
    .map((tag) => tag.trim())
    .filter((tag) => {
      const key = tag.toLocaleLowerCase("tr");
      if (!tag || seen.has(key)) return false;
      seen.add(key);
      return true;
    });
}

export function itemIcon(item: LibraryItem): LucideIcon {
  if (item.kind === "folder") return Folder;
  if (item.kind === "archive") return Archive;
  const extension = fileNameFromPath(item.managedPath).split(".").pop()?.toLowerCase() ?? "";
  if (imageExtensions.has(extension)) return FileImage;
  if (documentExtensions.has(extension)) return FileText;
  return File;
}
