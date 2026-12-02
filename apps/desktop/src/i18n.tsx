import React from "react";

export type Locale = "tr" | "en";
export type LocalePreference = Locale | "system";

const STORAGE_KEY = "forgetag-locale";

const en = {
  "app.tagline": "Local-first file library by noirLang",
  "common.add": "Add",
  "common.cancel": "Cancel",
  "common.clear": "Clear",
  "common.close": "Close",
  "common.save": "Save",
  "common.system": "System",
  "kind.all": "All items",
  "kind.file": "Files",
  "kind.folder": "Folders",
  "kind.archive": "Archives",
  "kindOne.file": "File",
  "kindOne.folder": "Folder",
  "kindOne.archive": "Archive",
  "nav.filters": "Filters",
  "nav.library": "Library",
  "nav.settings": "Settings",
  "nav.tags": "Tags",
  "nav.theme": "Switch theme",
  "search.clear": "Clear search",
  "search.commands": "Open commands",
  "search.label": "Search library",
  "search.placeholder": "Search names, tags, notes, and file contents",
  "list.count.one": "{count} item",
  "list.count.other": "{count} items",
  "list.label": "Library items",
  "list.removeTag": "Remove tag filter {tag}",
  "list.clearFilters": "Clear filters",
  "empty.library.title": "Your library is empty",
  "empty.library.body": "Add files, folders, or archives, or drop them anywhere in this window.",
  "empty.results.title": "Nothing matches",
  "empty.results.body": "Try another word or clear the filters.",
  "issues.one": "1 item could not be read: {names}",
  "issues.other": "{count} items could not be read: {names}",
  "index.running": "Indexing {count} left",
  "inspector.empty": "Select an item to preview it.",
  "inspector.label": "Item details",
  "inspector.reveal": "Show in folder",
  "inspector.edit": "Edit",
  "inspector.trash": "Move to trash",
  "inspector.added": "Date",
  "inspector.size": "Size",
  "inspector.type": "Type",
  "inspector.source": "Original location",
  "inspector.stored": "Library location",
  "inspector.notes": "Notes",
  "inspector.indexing": "Reading contents…",
  "inspector.partial": "Some content could not be read.",
  "preview.contents": "Contents",
  "preview.entries.one": "{count} entry",
  "preview.entries.other": "{count} entries",
  "preview.ocr": "Recognized text",
  "preview.document": "Document text",
  "preview.needsPoppler": "Install Poppler to preview PDFs.",
  "preview.unlisted": "This archive type cannot be listed.",
  "preview.imageError": "This image format cannot be previewed.",
  "preview.alt": "Preview of {title}",
  "add.title": "Add to library",
  "add.titleMany": "Add {count} items",
  "add.file": "Files",
  "add.folder": "Folder",
  "add.archive": "Archive",
  "add.more": "Add more",
  "add.remove": "Remove {name}",
  "add.confirm": "Add to library",
  "add.checking": "Checking",
  "add.copying": "Copying {current} of {total}",
  "add.anyway": "Add anyway",
  "add.skip": "Skip duplicates",
  "add.exists": "In library",
  "add.duplicate.one": "Already in your library",
  "add.duplicate.other": "{count} items are already in your library",
  "add.drop": "Drop to add",
  "add.dropHint": "Files are copied. Originals stay where they are.",
  "field.title": "Title",
  "field.date": "Date",
  "field.tags": "Tags",
  "field.tagsHint": "Separate tags with commas.",
  "field.tagsPlaceholder": "work, invoice, design",
  "field.notes": "Notes",
  "field.notesPlaceholder": "A short note",
  "field.titleRequired": "Enter a title.",
  "edit.title": "Edit item",
  "trash.title": "Move to trash?",
  "trash.body": "“{title}” leaves the library. You can restore it from the system trash.",
  "trash.confirm": "Move to trash",
  "settings.title": "Settings",
  "settings.general": "General",
  "settings.ocr": "Text recognition",
  "settings.backup": "Backup",
  "settings.about": "About",
  "settings.theme": "Theme",
  "settings.dark": "Dark",
  "settings.light": "Light",
  "settings.language": "Language",
  "ocr.description": "Reads text in images and scanned PDFs on this device.",
  "ocr.checking": "Checking text recognition…",
  "ocr.missing.title": "Tesseract is not installed",
  "ocr.missing.body": "Install Tesseract with a language pack, then choose Index again.",
  "ocr.pdfMissing": "Install Poppler to read PDFs.",
  "ocr.auto": "Recognize text automatically",
  "ocr.languages": "Languages",
  "ocr.reindex": "Index again",
  "ocr.reindexHint": "Reads every item in the library again.",
  "ocr.pending": "{count} items waiting",
  "backup.description": "A ZIP backup contains your files and their details.",
  "backup.export": "Export ZIP",
  "backup.exportHint": "Save the whole library as one archive.",
  "backup.import": "Restore ZIP",
  "backup.importHint": "Restored items are added next to your current library.",
  "about.description": "A private, offline library for your files. Your data stays in readable folders on this computer.",
  "about.version": "Version",
  "about.repository": "Source code",
  "about.creator": "noirLang",
  "about.check": "Check for updates",
  "about.checking": "Checking",
  "about.download": "Download {version}",
  "about.latest": "You are on the latest version.",
  "about.available": "Version {version} is available.",
  "palette.placeholder": "Search commands and items",
  "palette.empty": "No results",
  "palette.actions": "Actions",
  "palette.items": "Items",
  "palette.theme": "Switch to {theme} theme",
  "toast.added.one": "Item added",
  "toast.added.other": "{count} items added",
  "toast.failed": "{count} could not be added",
  "toast.saved": "Saved",
  "toast.trashed": "Moved to trash",
  "toast.revealed": "Opened in file manager",
  "toast.exported": "{count} items exported",
  "toast.imported": "{count} items restored",
  "toast.importSkipped": "{skipped} could not be read",
  "toast.reindex": "Indexing library",
  "toast.desktopOnly": "This is available in the desktop app.",
  "progress.backup": "Library backup",
  "progress.restore": "Library restore",
  "error.update": "Could not check for updates.",
} as const;

export type MessageKey = keyof typeof en;

const tr: Record<MessageKey, string> = {
  "app.tagline": "noirLang'den yerel dosya kütüphanesi",
  "common.add": "Ekle",
  "common.cancel": "Vazgeç",
  "common.clear": "Temizle",
  "common.close": "Kapat",
  "common.save": "Kaydet",
  "common.system": "Sistem",
  "kind.all": "Tüm öğeler",
  "kind.file": "Dosyalar",
  "kind.folder": "Klasörler",
  "kind.archive": "Arşivler",
  "kindOne.file": "Dosya",
  "kindOne.folder": "Klasör",
  "kindOne.archive": "Arşiv",
  "nav.filters": "Filtreler",
  "nav.library": "Kütüphane",
  "nav.settings": "Ayarlar",
  "nav.tags": "Etiketler",
  "nav.theme": "Temayı değiştir",
  "search.clear": "Aramayı temizle",
  "search.commands": "Komutları aç",
  "search.label": "Kütüphanede ara",
  "search.placeholder": "Ad, etiket, not ve dosya içeriğinde ara",
  "list.count.one": "{count} öğe",
  "list.count.other": "{count} öğe",
  "list.label": "Kütüphane öğeleri",
  "list.removeTag": "{tag} etiket filtresini kaldır",
  "list.clearFilters": "Filtreleri temizle",
  "empty.library.title": "Kütüphaneniz boş",
  "empty.library.body": "Dosya, klasör veya arşiv ekleyin ya da bu pencerenin herhangi bir yerine bırakın.",
  "empty.results.title": "Eşleşen öğe yok",
  "empty.results.body": "Başka bir kelime deneyin veya filtreleri temizleyin.",
  "issues.one": "1 öğe okunamadı: {names}",
  "issues.other": "{count} öğe okunamadı: {names}",
  "index.running": "İndeksleniyor, {count} kaldı",
  "inspector.empty": "Önizlemek için bir öğe seçin.",
  "inspector.label": "Öğe ayrıntıları",
  "inspector.reveal": "Klasörde göster",
  "inspector.edit": "Düzenle",
  "inspector.trash": "Çöp kutusuna taşı",
  "inspector.added": "Tarih",
  "inspector.size": "Boyut",
  "inspector.type": "Tür",
  "inspector.source": "Özgün konum",
  "inspector.stored": "Kütüphane konumu",
  "inspector.notes": "Notlar",
  "inspector.indexing": "İçerik okunuyor…",
  "inspector.partial": "İçeriğin bir bölümü okunamadı.",
  "preview.contents": "İçindekiler",
  "preview.entries.one": "{count} öğe",
  "preview.entries.other": "{count} öğe",
  "preview.ocr": "Tanınan metin",
  "preview.document": "Belge metni",
  "preview.needsPoppler": "PDF önizlemesi için Poppler kurun.",
  "preview.unlisted": "Bu arşiv türünün içeriği listelenemiyor.",
  "preview.imageError": "Bu görsel biçimi önizlenemiyor.",
  "preview.alt": "{title} önizlemesi",
  "add.title": "Kütüphaneye ekle",
  "add.titleMany": "{count} öğe ekle",
  "add.file": "Dosya",
  "add.folder": "Klasör",
  "add.archive": "Arşiv",
  "add.more": "Daha ekle",
  "add.remove": "{name} öğesini çıkar",
  "add.confirm": "Kütüphaneye ekle",
  "add.checking": "Denetleniyor",
  "add.copying": "{total} öğeden {current}. kopyalanıyor",
  "add.anyway": "Yine de ekle",
  "add.skip": "Kopyaları atla",
  "add.exists": "Zaten var",
  "add.duplicate.one": "Bu öğe kütüphanenizde zaten var",
  "add.duplicate.other": "{count} öğe kütüphanenizde zaten var",
  "add.drop": "Eklemek için bırakın",
  "add.dropHint": "Dosyalar kopyalanır, özgünleri yerinde kalır.",
  "field.title": "Başlık",
  "field.date": "Tarih",
  "field.tags": "Etiketler",
  "field.tagsHint": "Etiketleri virgülle ayırın.",
  "field.tagsPlaceholder": "iş, fatura, tasarım",
  "field.notes": "Notlar",
  "field.notesPlaceholder": "Kısa bir not",
  "field.titleRequired": "Bir başlık girin.",
  "edit.title": "Öğeyi düzenle",
  "trash.title": "Çöp kutusuna taşınsın mı?",
  "trash.body": "“{title}” kütüphaneden çıkar. Sistem çöp kutusundan geri yükleyebilirsiniz.",
  "trash.confirm": "Çöp kutusuna taşı",
  "settings.title": "Ayarlar",
  "settings.general": "Genel",
  "settings.ocr": "Metin tanıma",
  "settings.backup": "Yedekleme",
  "settings.about": "Hakkında",
  "settings.theme": "Tema",
  "settings.dark": "Koyu",
  "settings.light": "Açık",
  "settings.language": "Dil",
  "ocr.description": "Görsellerdeki ve taranmış PDF'lerdeki metni bu cihazda okur.",
  "ocr.checking": "Metin tanıma denetleniyor…",
  "ocr.missing.title": "Tesseract kurulu değil",
  "ocr.missing.body": "Tesseract'ı bir dil paketiyle kurun, ardından Yeniden indeksle'yi seçin.",
  "ocr.pdfMissing": "PDF'leri okumak için Poppler kurun.",
  "ocr.auto": "Metni otomatik tanı",
  "ocr.languages": "Diller",
  "ocr.reindex": "Yeniden indeksle",
  "ocr.reindexHint": "Kütüphanedeki tüm öğeleri yeniden okur.",
  "ocr.pending": "{count} öğe bekliyor",
  "backup.description": "ZIP yedeği dosyalarınızı ve ayrıntılarını içerir.",
  "backup.export": "ZIP olarak dışa aktar",
  "backup.exportHint": "Tüm kütüphaneyi tek arşiv olarak kaydedin.",
  "backup.import": "ZIP'ten geri yükle",
  "backup.importHint": "Geri yüklenen öğeler mevcut kütüphanenin yanına eklenir.",
  "about.description": "Dosyalarınız için özel ve çevrimdışı bir kütüphane. Verileriniz bu bilgisayarda okunabilir klasörlerde kalır.",
  "about.version": "Sürüm",
  "about.repository": "Kaynak kod",
  "about.creator": "noirLang",
  "about.check": "Güncellemeleri denetle",
  "about.checking": "Denetleniyor",
  "about.download": "{version} sürümünü indir",
  "about.latest": "En güncel sürümü kullanıyorsunuz.",
  "about.available": "{version} sürümü yayımlandı.",
  "palette.placeholder": "Komut ve öğelerde ara",
  "palette.empty": "Sonuç yok",
  "palette.actions": "İşlemler",
  "palette.items": "Öğeler",
  "palette.theme": "{theme} temaya geç",
  "toast.added.one": "Öğe eklendi",
  "toast.added.other": "{count} öğe eklendi",
  "toast.failed": "{count} öğe eklenemedi",
  "toast.saved": "Kaydedildi",
  "toast.trashed": "Çöp kutusuna taşındı",
  "toast.revealed": "Dosya yöneticisinde açıldı",
  "toast.exported": "{count} öğe dışa aktarıldı",
  "toast.imported": "{count} öğe geri yüklendi",
  "toast.importSkipped": "{skipped} öğe okunamadı",
  "toast.reindex": "Kütüphane indeksleniyor",
  "toast.desktopOnly": "Bu işlem masaüstü uygulamasında kullanılabilir.",
  "progress.backup": "Kütüphane yedeği",
  "progress.restore": "Kütüphane geri yükleme",
  "error.update": "Güncellemeler denetlenemedi.",
};

// Backend errors the user can act on. Anything else is shown as received.
const backendErrorsTr: Array<[string, string]> = [
  ["This folder contains the forgetag library. Choose a folder inside it.", "Bu klasör forgetag kütüphanesini içeriyor. İçindeki bir klasörü seçin."],
  ["This is already in the forgetag library.", "Bu öğe zaten forgetag kütüphanesinde."],
  ["Choose an export location outside the forgetag library.", "Dışa aktarma için forgetag kütüphanesinin dışında bir konum seçin."],
  ["Title cannot be empty.", "Başlık boş olamaz."],
  ["Item not found.", "Öğe bulunamadı."],
  ["Import archive not found.", "Yedek arşivi bulunamadı."],
  ["Select at least one OCR language.", "En az bir OCR dili seçin."],
  ["Selected OCR language is not installed.", "Seçilen OCR dili kurulu değil."],
  ["PDF preview is unavailable.", "PDF önizlemesi kullanılamıyor."],
  ["Image is too large to preview.", "Görsel önizleme için çok büyük."],
  ["No file manager found.", "Dosya yöneticisi bulunamadı."],
  ["Item location:", "Öğe konumu:"],
  ["Source not found:", "Kaynak bulunamadı:"],
  ["Failed to move item to trash", "Öğe çöp kutusuna taşınamadı"],
];

const languageNames: Record<string, Record<Locale, string>> = {
  ara: { tr: "Arapça", en: "Arabic" },
  aze: { tr: "Azerice", en: "Azerbaijani" },
  bul: { tr: "Bulgarca", en: "Bulgarian" },
  chi_sim: { tr: "Çince (Basit)", en: "Chinese (Simplified)" },
  chi_tra: { tr: "Çince (Geleneksel)", en: "Chinese (Traditional)" },
  deu: { tr: "Almanca", en: "German" },
  ell: { tr: "Yunanca", en: "Greek" },
  eng: { tr: "İngilizce", en: "English" },
  fra: { tr: "Fransızca", en: "French" },
  ita: { tr: "İtalyanca", en: "Italian" },
  jpn: { tr: "Japonca", en: "Japanese" },
  kor: { tr: "Korece", en: "Korean" },
  nld: { tr: "Felemenkçe", en: "Dutch" },
  pol: { tr: "Lehçe", en: "Polish" },
  por: { tr: "Portekizce", en: "Portuguese" },
  rus: { tr: "Rusça", en: "Russian" },
  spa: { tr: "İspanyolca", en: "Spanish" },
  tur: { tr: "Türkçe", en: "Turkish" },
  ukr: { tr: "Ukraynaca", en: "Ukrainian" },
};

type Params = Record<string, string | number>;

function systemLocale(): Locale {
  return navigator.language.toLowerCase().startsWith("tr") ? "tr" : "en";
}

function storedPreference(): LocalePreference {
  try {
    const value = localStorage.getItem(STORAGE_KEY);
    return value === "tr" || value === "en" ? value : "system";
  } catch {
    return "system";
  }
}

type I18n = {
  locale: Locale;
  preference: LocalePreference;
  setPreference: (value: LocalePreference) => void;
  t: (key: MessageKey, params?: Params) => string;
  plural: (base: string, count: number, params?: Params) => string;
  errorMessage: (error: unknown) => string;
  languageName: (code: string) => string;
};

const I18nContext = React.createContext<I18n | null>(null);

export function I18nProvider({ children }: { children: React.ReactNode }) {
  const [preference, setPreferenceState] = React.useState(storedPreference);
  const locale = preference === "system" ? systemLocale() : preference;

  React.useEffect(() => {
    document.documentElement.lang = locale;
  }, [locale]);

  const value = React.useMemo<I18n>(() => {
    const messages = locale === "tr" ? tr : en;
    const t = (key: MessageKey, params: Params = {}) =>
      messages[key].replace(/\{(\w+)\}/g, (match, name: string) =>
        name in params ? String(params[name]) : match,
      );

    return {
      locale,
      preference,
      setPreference: (next) => {
        setPreferenceState(next);
        try {
          localStorage.setItem(STORAGE_KEY, next);
        } catch {
          // The choice still applies for this session.
        }
      },
      t,
      plural: (base, count, params = {}) =>
        t(`${base}.${count === 1 ? "one" : "other"}` as MessageKey, { count, ...params }),
      errorMessage: (error) => {
        const text = error instanceof Error ? error.message : String(error);
        if (locale !== "tr") return text;
        return backendErrorsTr.reduce((current, [from, to]) => current.replace(from, to), text);
      },
      languageName: (code) => languageNames[code]?.[locale] ?? code,
    };
  }, [locale, preference]);

  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
}

export function useI18n() {
  const context = React.useContext(I18nContext);
  if (!context) throw new Error("useI18n must be used inside I18nProvider");
  return context;
}
