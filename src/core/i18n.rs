//! Turkish and English copy, localized date/size formatting, and tag helpers.
//! 1:1 parity with `apps/desktop/src/i18n.tsx` and `apps/desktop/src/format.ts`.

use crate::core::prefs::LocalePreference;
use crate::core::service::LibraryItem;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locale {
    Tr,
    En,
}

impl Locale {
    pub fn resolve(pref: LocalePreference) -> Self {
        match pref {
            LocalePreference::Tr => Self::Tr,
            LocalePreference::En => Self::En,
            LocalePreference::System => Self::detect_system(),
        }
    }

    pub fn detect_system() -> Self {
        for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(val) = std::env::var(var) {
                if !val.is_empty() {
                    return if val.to_ascii_lowercase().starts_with("tr") {
                        Self::Tr
                    } else {
                        Self::En
                    };
                }
            }
        }
        Self::En
    }
}

pub fn t(locale: Locale, key: &str) -> &'static str {
    match locale {
        Locale::En => en_msg(key),
        Locale::Tr => tr_msg(key),
    }
}

pub fn t_fmt(locale: Locale, key: &str, replacements: &[(&str, &str)]) -> String {
    let mut out = t(locale, key).to_string();
    for (name, value) in replacements {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

pub fn plural(locale: Locale, base: &str, count: usize, extra: &[(&str, &str)]) -> String {
    let suffix = if count == 1 { "one" } else { "other" };
    let key = format!("{base}.{suffix}");
    let count_str = count.to_string();
    let mut out = t(locale, &key).replace("{count}", &count_str);
    for (name, value) in extra {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

pub fn error_message(locale: Locale, error: &str) -> String {
    if locale != Locale::Tr {
        return error.to_string();
    }
    const MAP: &[(&str, &str)] = &[
        (
            "This folder contains the forgetag library. Choose a folder inside it.",
            "Bu klasör forgetag kütüphanesini içeriyor. İçindeki bir klasörü seçin.",
        ),
        (
            "This is already in the forgetag library.",
            "Bu öğe zaten forgetag kütüphanesinde.",
        ),
        (
            "Choose an export location outside the forgetag library.",
            "Dışa aktarma için forgetag kütüphanesinin dışında bir konum seçin.",
        ),
        ("Title cannot be empty.", "Başlık boş olamaz."),
        ("Item not found.", "Öğe bulunamadı."),
        ("Import archive not found.", "Yedek arşivi bulunamadı."),
        (
            "Select at least one OCR language.",
            "En az bir OCR dili seçin.",
        ),
        (
            "Selected OCR language is not installed.",
            "Seçilen OCR dili kurulu değil.",
        ),
        (
            "PDF preview is unavailable.",
            "PDF önizlemesi kullanılamıyor.",
        ),
        (
            "Image is too large to preview.",
            "Görsel önizleme için çok büyük.",
        ),
        (
            "This image format cannot be previewed.",
            "Bu görsel biçimi önizlenemiyor.",
        ),
        ("No file manager found.", "Dosya yöneticisi bulunamadı."),
        ("Item location:", "Öğe konumu:"),
        ("Source not found:", "Kaynak bulunamadı:"),
        (
            "Failed to move item to trash",
            "Öğe çöp kutusuna taşınamadı",
        ),
    ];
    let mut text = error.to_string();
    for (from, to) in MAP {
        text = text.replace(from, to);
    }
    text
}

pub fn language_name(locale: Locale, code: &str) -> &str {
    match (code, locale) {
        ("ara", Locale::Tr) => "Arapça",
        ("ara", Locale::En) => "Arabic",
        ("aze", Locale::Tr) => "Azerice",
        ("aze", Locale::En) => "Azerbaijani",
        ("bul", Locale::Tr) => "Bulgarca",
        ("bul", Locale::En) => "Bulgarian",
        ("chi_sim", Locale::Tr) => "Çince (Basit)",
        ("chi_sim", Locale::En) => "Chinese (Simplified)",
        ("chi_tra", Locale::Tr) => "Çince (Geleneksel)",
        ("chi_tra", Locale::En) => "Chinese (Traditional)",
        ("deu", Locale::Tr) => "Almanca",
        ("deu", Locale::En) => "German",
        ("ell", Locale::Tr) => "Yunanca",
        ("ell", Locale::En) => "Greek",
        ("eng", Locale::Tr) => "İngilizce",
        ("eng", Locale::En) => "English",
        ("fra", Locale::Tr) => "Fransızca",
        ("fra", Locale::En) => "French",
        ("ita", Locale::Tr) => "İtalyanca",
        ("ita", Locale::En) => "Italian",
        ("jpn", Locale::Tr) => "Japonca",
        ("jpn", Locale::En) => "Japanese",
        ("kor", Locale::Tr) => "Korece",
        ("kor", Locale::En) => "Korean",
        ("nld", Locale::Tr) => "Felemenkçe",
        ("nld", Locale::En) => "Dutch",
        ("pol", Locale::Tr) => "Lehçe",
        ("pol", Locale::En) => "Polish",
        ("por", Locale::Tr) => "Portekizce",
        ("por", Locale::En) => "Portuguese",
        ("rus", Locale::Tr) => "Rusça",
        ("rus", Locale::En) => "Russian",
        ("spa", Locale::Tr) => "İspanyolca",
        ("spa", Locale::En) => "Spanish",
        ("tur", Locale::Tr) => "Türkçe",
        ("tur", Locale::En) => "Turkish",
        ("ukr", Locale::Tr) => "Ukraynaca",
        ("ukr", Locale::En) => "Ukrainian",
        _ => code,
    }
}

pub fn file_name_from_path(path: &str) -> &str {
    path.split(['/', '\\'])
        .rfind(|part| !part.is_empty())
        .unwrap_or(path)
}

pub fn format_size(bytes: u64, locale: Locale) -> String {
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    const UNITS: &[&str] = &["KB", "MB", "GB", "TB"];
    let mut value = bytes as f64 / 1024.0;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    let formatted = if value >= 10.0 {
        format!("{:.0}", value)
    } else {
        let s = format!("{:.1}", value);
        let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
        if locale == Locale::Tr {
            s.replace('.', ",")
        } else {
            s
        }
    };
    format!("{formatted} {}", UNITS[unit])
}

/// Dates are free text in metadata, so only valid `YYYY-MM-DD` dates are localized.
pub fn format_date(value: &str, locale: Locale) -> String {
    let trimmed = value.trim();
    let parts: Vec<&str> = trimmed.split('-').collect();
    if parts.len() != 3 || parts[0].len() != 4 || parts[1].len() != 2 || parts[2].len() != 2 {
        return value.to_string();
    }
    let Ok(year) = parts[0].parse::<i32>() else {
        return value.to_string();
    };
    let Ok(month) = parts[1].parse::<u32>() else {
        return value.to_string();
    };
    let Ok(day) = parts[2].parse::<u32>() else {
        return value.to_string();
    };
    if chrono::NaiveDate::from_ymd_opt(year, month, day).is_none() {
        return value.to_string();
    }
    const TR_MONTHS: [&str; 12] = [
        "Oca", "Şub", "Mar", "Nis", "May", "Haz", "Tem", "Ağu", "Eyl", "Eki", "Kas", "Ara",
    ];
    const EN_MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let idx = (month - 1) as usize;
    match locale {
        Locale::Tr => format!("{day} {} {year}", TR_MONTHS[idx]),
        Locale::En => format!("{} {day}, {year}", EN_MONTHS[idx]),
    }
}

pub fn parse_tags(value: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for raw in value.split(',') {
        let tag = raw.trim();
        if tag.is_empty() {
            continue;
        }
        let key = forgetag_search::fold(tag);
        if seen.insert(key) {
            out.push(tag.to_string());
        }
    }
    out
}

pub fn item_icon_name(item: &LibraryItem) -> &'static str {
    if item.kind == "folder" {
        return "folder";
    }
    if item.kind == "archive" {
        return "archive";
    }
    let name = file_name_from_path(&item.managed_path);
    let ext = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "tif" | "tiff" => "file-image",
        "pdf" | "txt" | "md" | "doc" | "docx" | "odt" | "rtf" | "csv" => "file-text",
        _ => "file",
    }
}

pub fn today_iso() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

fn en_msg(key: &str) -> &'static str {
    match key {
        "app.tagline" => "Local-first file library by noirLang",
        "common.add" => "Add",
        "common.cancel" => "Cancel",
        "common.clear" => "Clear",
        "common.close" => "Close",
        "common.save" => "Save",
        "common.system" => "System",
        "kind.all" => "All items",
        "kind.file" => "Files",
        "kind.folder" => "Folders",
        "kind.archive" => "Archives",
        "kindOne.file" => "File",
        "kindOne.folder" => "Folder",
        "kindOne.archive" => "Archive",
        "nav.filters" => "Filters",
        "nav.library" => "Library",
        "nav.settings" => "Settings",
        "nav.tags" => "Tags",
        "nav.theme" => "Switch theme",
        "search.clear" => "Clear search",
        "search.commands" => "Open commands",
        "search.label" => "Search library",
        "search.placeholder" => "Search names, tags, notes, and file contents",
        "list.count.one" => "{count} item",
        "list.count.other" => "{count} items",
        "list.label" => "Library items",
        "list.removeTag" => "Remove tag filter {tag}",
        "list.clearFilters" => "Clear filters",
        "empty.library.title" => "Your library is empty",
        "empty.library.body" => "Add files, folders, or archives, or drop them anywhere in this window.",
        "empty.results.title" => "Nothing matches",
        "empty.results.body" => "Try another word or clear the filters.",
        "issues.one" => "1 item could not be read: {names}",
        "issues.other" => "{count} items could not be read: {names}",
        "index.running" => "Indexing {count} left",
        "inspector.empty" => "Select an item to preview it.",
        "inspector.label" => "Item details",
        "inspector.reveal" => "Show in folder",
        "inspector.edit" => "Edit",
        "inspector.trash" => "Move to trash",
        "inspector.added" => "Date",
        "inspector.size" => "Size",
        "inspector.type" => "Type",
        "inspector.source" => "Original location",
        "inspector.stored" => "Library location",
        "inspector.notes" => "Notes",
        "inspector.indexing" => "Reading contents…",
        "inspector.partial" => "Some content could not be read.",
        "preview.contents" => "Contents",
        "preview.entries.one" => "{count} entry",
        "preview.entries.other" => "{count} entries",
        "preview.ocr" => "Recognized text",
        "preview.document" => "Document text",
        "preview.needsPoppler" => "Install Poppler to preview PDFs.",
        "preview.unlisted" => "This archive type cannot be listed.",
        "preview.imageError" => "This image format cannot be previewed.",
        "preview.alt" => "Preview of {title}",
        "add.title" => "Add to library",
        "add.titleMany" => "Add {count} items",
        "add.file" => "Files",
        "add.folder" => "Folder",
        "add.archive" => "Archive",
        "add.more" => "Add more",
        "add.remove" => "Remove {name}",
        "add.confirm" => "Add to library",
        "add.checking" => "Checking",
        "add.copying" => "Copying {current} of {total}",
        "add.anyway" => "Add anyway",
        "add.skip" => "Skip duplicates",
        "add.exists" => "In library",
        "add.duplicate.one" => "Already in your library",
        "add.duplicate.other" => "{count} items are already in your library",
        "add.drop" => "Drop to add",
        "add.dropHint" => "Files are copied. Originals stay where they are.",
        "field.title" => "Title",
        "field.date" => "Date",
        "field.tags" => "Tags",
        "field.tagsHint" => "Separate tags with commas.",
        "field.tagsPlaceholder" => "work, invoice, design",
        "field.notes" => "Notes",
        "field.notesPlaceholder" => "A short note",
        "field.titleRequired" => "Enter a title.",
        "edit.title" => "Edit item",
        "trash.title" => "Move to trash?",
        "trash.body" => "“{title}” leaves the library. You can restore it from the system trash.",
        "trash.confirm" => "Move to trash",
        "settings.title" => "Settings",
        "settings.general" => "General",
        "settings.ocr" => "Text recognition",
        "settings.backup" => "Backup",
        "settings.about" => "About",
        "settings.theme" => "Theme",
        "settings.dark" => "Dark",
        "settings.light" => "Light",
        "settings.language" => "Language",
        "ocr.description" => "Reads text in images and scanned PDFs on this device.",
        "ocr.checking" => "Checking text recognition…",
        "ocr.missing.title" => "Tesseract is not installed",
        "ocr.missing.body" => "Install Tesseract with a language pack, then choose Index again.",
        "ocr.pdfMissing" => "Install Poppler to read PDFs.",
        "ocr.auto" => "Recognize text automatically",
        "ocr.languages" => "Languages",
        "ocr.reindex" => "Index again",
        "ocr.reindexHint" => "Reads every item in the library again.",
        "ocr.pending" => "{count} items waiting",
        "backup.description" => "A ZIP backup contains your files and their details.",
        "backup.export" => "Export ZIP",
        "backup.exportHint" => "Save the whole library as one archive.",
        "backup.import" => "Restore ZIP",
        "backup.importHint" => "Restored items are added next to your current library.",
        "about.description" => "A private, offline library for your files. Your data stays in readable folders on this computer.",
        "about.version" => "Version",
        "about.repository" => "Source code",
        "about.creator" => "noirLang",
        "about.check" => "Check for updates",
        "about.checking" => "Checking",
        "about.download" => "Download {version}",
        "about.latest" => "You are on the latest version.",
        "about.available" => "Version {version} is available.",
        "palette.placeholder" => "Search commands and items",
        "palette.empty" => "No results",
        "palette.actions" => "Actions",
        "palette.items" => "Items",
        "palette.theme" => "Switch to {theme} theme",
        "toast.added.one" => "Item added",
        "toast.added.other" => "{count} items added",
        "toast.failed" => "{count} could not be added",
        "toast.saved" => "Saved",
        "toast.trashed" => "Moved to trash",
        "toast.revealed" => "Opened in file manager",
        "toast.exported" => "{count} items exported",
        "toast.imported" => "{count} items restored",
        "toast.importSkipped" => "{skipped} could not be read",
        "toast.reindex" => "Indexing library",
        "progress.backup" => "Library backup",
        "progress.restore" => "Library restore",
        "error.update" => "Could not check for updates.",
        _ => "",
    }
}

fn tr_msg(key: &str) -> &'static str {
    match key {
        "app.tagline" => "noirLang'den yerel dosya kütüphanesi",
        "common.add" => "Ekle",
        "common.cancel" => "Vazgeç",
        "common.clear" => "Temizle",
        "common.close" => "Kapat",
        "common.save" => "Kaydet",
        "common.system" => "Sistem",
        "kind.all" => "Tüm öğeler",
        "kind.file" => "Dosyalar",
        "kind.folder" => "Klasörler",
        "kind.archive" => "Arşivler",
        "kindOne.file" => "Dosya",
        "kindOne.folder" => "Klasör",
        "kindOne.archive" => "Arşiv",
        "nav.filters" => "Filtreler",
        "nav.library" => "Kütüphane",
        "nav.settings" => "Ayarlar",
        "nav.tags" => "Etiketler",
        "nav.theme" => "Temayı değiştir",
        "search.clear" => "Aramayı temizle",
        "search.commands" => "Komutları aç",
        "search.label" => "Kütüphanede ara",
        "search.placeholder" => "Ad, etiket, not ve dosya içeriğinde ara",
        "list.count.one" => "{count} öğe",
        "list.count.other" => "{count} öğe",
        "list.label" => "Kütüphane öğeleri",
        "list.removeTag" => "{tag} etiket filtresini kaldır",
        "list.clearFilters" => "Filtreleri temizle",
        "empty.library.title" => "Kütüphaneniz boş",
        "empty.library.body" => "Dosya, klasör veya arşiv ekleyin ya da bu pencerenin herhangi bir yerine bırakın.",
        "empty.results.title" => "Eşleşen öğe yok",
        "empty.results.body" => "Başka bir kelime deneyin veya filtreleri temizleyin.",
        "issues.one" => "1 öğe okunamadı: {names}",
        "issues.other" => "{count} öğe okunamadı: {names}",
        "index.running" => "İndeksleniyor, {count} kaldı",
        "inspector.empty" => "Önizlemek için bir öğe seçin.",
        "inspector.label" => "Öğe ayrıntıları",
        "inspector.reveal" => "Klasörde göster",
        "inspector.edit" => "Düzenle",
        "inspector.trash" => "Çöp kutusuna taşı",
        "inspector.added" => "Tarih",
        "inspector.size" => "Boyut",
        "inspector.type" => "Tür",
        "inspector.source" => "Özgün konum",
        "inspector.stored" => "Kütüphane konumu",
        "inspector.notes" => "Notlar",
        "inspector.indexing" => "İçerik okunuyor…",
        "inspector.partial" => "İçeriğin bir bölümü okunamadı.",
        "preview.contents" => "İçindekiler",
        "preview.entries.one" => "{count} öğe",
        "preview.entries.other" => "{count} öğe",
        "preview.ocr" => "Tanınan metin",
        "preview.document" => "Belge metni",
        "preview.needsPoppler" => "PDF önizlemesi için Poppler kurun.",
        "preview.unlisted" => "Bu arşiv türünün içeriği listelenemiyor.",
        "preview.imageError" => "Bu görsel biçimi önizlenemiyor.",
        "preview.alt" => "{title} önizlemesi",
        "add.title" => "Kütüphaneye ekle",
        "add.titleMany" => "{count} öğe ekle",
        "add.file" => "Dosya",
        "add.folder" => "Klasör",
        "add.archive" => "Arşiv",
        "add.more" => "Daha ekle",
        "add.remove" => "{name} öğesini çıkar",
        "add.confirm" => "Kütüphaneye ekle",
        "add.checking" => "Denetleniyor",
        "add.copying" => "{total} öğeden {current}. kopyalanıyor",
        "add.anyway" => "Yine de ekle",
        "add.skip" => "Kopyaları atla",
        "add.exists" => "Zaten var",
        "add.duplicate.one" => "Bu öğe kütüphanenizde zaten var",
        "add.duplicate.other" => "{count} öğe kütüphanenizde zaten var",
        "add.drop" => "Eklemek için bırakın",
        "add.dropHint" => "Dosyalar kopyalanır, özgünleri yerinde kalır.",
        "field.title" => "Başlık",
        "field.date" => "Tarih",
        "field.tags" => "Etiketler",
        "field.tagsHint" => "Etiketleri virgülle ayırın.",
        "field.tagsPlaceholder" => "iş, fatura, tasarım",
        "field.notes" => "Notlar",
        "field.notesPlaceholder" => "Kısa bir not",
        "field.titleRequired" => "Bir başlık girin.",
        "edit.title" => "Öğeyi düzenle",
        "trash.title" => "Çöp kutusuna taşınsın mı?",
        "trash.body" => "“{title}” kütüphaneden çıkar. Sistem çöp kutusundan geri yükleyebilirsiniz.",
        "trash.confirm" => "Çöp kutusuna taşı",
        "settings.title" => "Ayarlar",
        "settings.general" => "Genel",
        "settings.ocr" => "Metin tanıma",
        "settings.backup" => "Yedekleme",
        "settings.about" => "Hakkında",
        "settings.theme" => "Tema",
        "settings.dark" => "Koyu",
        "settings.light" => "Açık",
        "settings.language" => "Dil",
        "ocr.description" => "Görsellerdeki ve taranmış PDF'lerdeki metni bu cihazda okur.",
        "ocr.checking" => "Metin tanıma denetleniyor…",
        "ocr.missing.title" => "Tesseract kurulu değil",
        "ocr.missing.body" => "Tesseract'ı bir dil paketiyle kurun, ardından Yeniden indeksle'yi seçin.",
        "ocr.pdfMissing" => "PDF'leri okumak için Poppler kurun.",
        "ocr.auto" => "Metni otomatik tanı",
        "ocr.languages" => "Diller",
        "ocr.reindex" => "Yeniden indeksle",
        "ocr.reindexHint" => "Kütüphanedeki tüm öğeleri yeniden okur.",
        "ocr.pending" => "{count} öğe bekliyor",
        "backup.description" => "ZIP yedeği dosyalarınızı ve ayrıntılarını içerir.",
        "backup.export" => "ZIP olarak dışa aktar",
        "backup.exportHint" => "Tüm kütüphaneyi tek arşiv olarak kaydedin.",
        "backup.import" => "ZIP'ten geri yükle",
        "backup.importHint" => "Geri yüklenen öğeler mevcut kütüphanenin yanına eklenir.",
        "about.description" => "Dosyalarınız için özel ve çevrimdışı bir kütüphane. Verileriniz bu bilgisayarda okunabilir klasörlerde kalır.",
        "about.version" => "Sürüm",
        "about.repository" => "Kaynak kod",
        "about.creator" => "noirLang",
        "about.check" => "Güncellemeleri denetle",
        "about.checking" => "Denetleniyor",
        "about.download" => "{version} sürümünü indir",
        "about.latest" => "En güncel sürümü kullanıyorsunuz.",
        "about.available" => "{version} sürümü yayımlandı.",
        "palette.placeholder" => "Komut ve öğelerde ara",
        "palette.empty" => "Sonuç yok",
        "palette.actions" => "İşlemler",
        "palette.items" => "Öğeler",
        "palette.theme" => "{theme} temaya geç",
        "toast.added.one" => "Öğe eklendi",
        "toast.added.other" => "{count} öğe eklendi",
        "toast.failed" => "{count} öğe eklenemedi",
        "toast.saved" => "Kaydedildi",
        "toast.trashed" => "Çöp kutusuna taşındı",
        "toast.revealed" => "Dosya yöneticisinde açıldı",
        "toast.exported" => "{count} öğe dışa aktarıldı",
        "toast.imported" => "{count} öğe geri yüklendi",
        "toast.importSkipped" => "{skipped} öğe okunamadı",
        "toast.reindex" => "Kütüphane indeksleniyor",
        "progress.backup" => "Kütüphane yedeği",
        "progress.restore" => "Kütüphane geri yükleme",
        "error.update" => "Güncellemeler denetlenemedi.",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_dates_and_sizes_per_locale() {
        assert_eq!(format_date("2026-11-18", Locale::Tr), "18 Kas 2026");
        assert_eq!(format_date("2026-11-18", Locale::En), "Nov 18, 2026");
        assert_eq!(format_date("not-a-date", Locale::Tr), "not-a-date");
        assert_eq!(format_size(1887437, Locale::Tr), "1,8 MB");
        assert_eq!(format_size(1887437, Locale::En), "1.8 MB");
        assert_eq!(format_size(512, Locale::Tr), "512 B");
    }

    #[test]
    fn parses_deduplicated_tags() {
        assert_eq!(parse_tags("fatura, ev, FATURA,  "), vec!["fatura", "ev"]);
    }
}
