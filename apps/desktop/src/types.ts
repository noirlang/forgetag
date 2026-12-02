export type ImportKind = "file" | "folder" | "archive";
export type KindFilter = "all" | ImportKind;

export type ImportSource = {
  kind: ImportKind;
  source: string;
  title: string;
};

export type ImportDraft = {
  sources: ImportSource[];
  date: string;
  tags: string;
  description: string;
};

export type LibraryItem = {
  id: string;
  kind: ImportKind;
  source: string;
  title: string;
  date: string;
  tags: string;
  description: string;
  managedPath: string;
  createdAt: number;
  size: number | null;
  indexState: "pending" | "complete" | "failed";
  indexError: string | null;
};

export type ItemFields = Pick<LibraryItem, "title" | "date" | "tags" | "description">;

export type TagCount = {
  name: string;
  count: number;
};

export type LibrarySnapshot = {
  items: LibraryItem[];
  tags: TagCount[];
  issues: string[];
  pending: number;
};

export type SearchHit = {
  id: string;
  snippet: string | null;
};

export type DuplicateMatch = {
  source: string;
  itemId: string;
  title: string;
};

export type ListingEntry = {
  name: string;
  size: number;
  isDir: boolean;
};

export type Listing = {
  entries: ListingEntry[];
  total: number;
  supported: boolean;
};

export type ItemPreview = {
  previewType: "image" | "pdf" | "text" | "archive" | "folder" | "none";
  mime: string | null;
  text: string | null;
  truncated: boolean;
  listing: Listing | null;
  extracted: string;
  ocr: string;
  needsPdfTools: boolean;
};

export type OcrSettings = {
  available: boolean;
  version: string | null;
  languages: string[];
  pdfTools: boolean;
  enabled: boolean;
  selected: string[];
  pending: number;
};

export type TransferProgress = {
  label: string;
  done: number;
  total: number;
};

export type IndexProgress = {
  pending: number;
  current: string | null;
};

export type LibraryTransferResult = {
  path: string;
  itemCount: number;
  skippedCount: number;
};

export type UpdateTarget = {
  os: string;
  arch: string;
  packageKind: "appimage" | "deb" | "rpm" | "dmg" | "msi" | "unknown";
  extension: string;
};

export type UpdateState = {
  status: "idle" | "checking" | "latest" | "available" | "error";
  error?: string;
  version?: string;
  url?: string;
  assetName?: string;
};
