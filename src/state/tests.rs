//! GPUI state transition tests using `#[gpui::test]`.

use crate::core::{
    i18n::Locale,
    prefs::{LocalePreference, ThemePreference},
    service::{LibraryItem, LibrarySnapshot, TagCount},
};
use crate::state::app_store::{AppStore, KindFilter, ToastTone};
use crate::ui::theme::ThemeMode;
use gpui::{AppContext, TestAppContext};

fn sample_item(id: &str, kind: &str, title: &str, tags: &str) -> LibraryItem {
    LibraryItem {
        id: id.to_string(),
        kind: kind.to_string(),
        source: format!("/tmp/{title}"),
        title: title.to_string(),
        date: "2026-11-18".to_string(),
        tags: tags.to_string(),
        description: String::new(),
        managed_path: format!("/tmp/lib/{title}"),
        created_at: 1000,
        size: Some(1024),
        index_state: "complete".to_string(),
        index_error: None,
    }
}

#[gpui::test]
fn test_theme_and_locale_transitions(cx: &mut TestAppContext) {
    let store = cx.update(|cx| cx.new(|_| AppStore::new_for_test(None)));

    store.update(cx, |s, cx| {
        s.set_theme_pref(ThemePreference::Light, cx);
        assert_eq!(s.theme.mode, ThemeMode::Light);
        assert_eq!(s.prefs.theme, ThemePreference::Light);

        s.set_theme_pref(ThemePreference::Dark, cx);
        assert_eq!(s.theme.mode, ThemeMode::Dark);

        s.set_locale_pref(LocalePreference::Tr, cx);
        assert_eq!(s.locale, Locale::Tr);
        s.set_locale_pref(LocalePreference::En, cx);
        assert_eq!(s.locale, Locale::En);
    });
}

#[gpui::test]
fn test_kind_filtering_navigation_and_toasts(cx: &mut TestAppContext) {
    let store = cx.update(|cx| cx.new(|_| AppStore::new_for_test(None)));

    store.update(cx, |s, cx| {
        s.snapshot = LibrarySnapshot {
            items: vec![
                sample_item("1", "file", "Elektrik faturası", "fatura, ev"),
                sample_item("2", "folder", "Marka görselleri", "tasarım, iş"),
                sample_item("3", "archive", "Yedek arşivi", "yedek"),
            ],
            tags: vec![
                TagCount {
                    name: "fatura".into(),
                    count: 1,
                },
                TagCount {
                    name: "ev".into(),
                    count: 1,
                },
                TagCount {
                    name: "tasarım".into(),
                    count: 1,
                },
            ],
            issues: vec![],
            pending: 0,
        };

        let counts = s.kind_counts();
        assert_eq!(counts.all, 3);
        assert_eq!(counts.file, 1);
        assert_eq!(counts.folder, 1);
        assert_eq!(counts.archive, 1);

        assert_eq!(s.selected_item().map(|i| i.id.as_str()), Some("1"));
        s.select_step(1, cx);
        assert_eq!(s.selected_item().map(|i| i.id.as_str()), Some("2"));
        s.select_last(cx);
        assert_eq!(s.selected_item().map(|i| i.id.as_str()), Some("3"));
        s.select_first(cx);
        assert_eq!(s.selected_item().map(|i| i.id.as_str()), Some("1"));

        s.set_kind(KindFilter::Folder, cx);
        assert_eq!(s.visible_items().len(), 1);
        assert_eq!(s.visible_items()[0].id, "2");

        s.clear_filters(cx);
        assert_eq!(s.visible_items().len(), 3);

        s.push_toast(ToastTone::Success, "Kaydedildi", None, 2000, cx);
        assert_eq!(s.toasts.len(), 1);
        let id = s.toasts[0].id;
        s.dismiss_toast(id, cx);
        assert!(s.toasts.is_empty());
    });
}
