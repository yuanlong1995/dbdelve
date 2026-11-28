//! Application UI strings.
//!
//! Keys are dotted by surface (`welcome.*`, `settings.*`). English is the
//! fallback catalog; a missing Chinese entry never blanks the UI. The active
//! locale is also pushed into gpui-component via [`gpui_component::set_locale`]
//! so library widgets (select placeholders, calendar, …) stay in sync.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use serde_json::Value;

/// Preference stored in settings: follow the OS, or pin a language.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum LanguagePreference {
    #[default]
    System,
    English,
    ZhHans,
}

impl LanguagePreference {
    pub const ALL: [Self; 3] = [Self::System, Self::English, Self::ZhHans];

    pub fn slug(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::English => "en",
            Self::ZhHans => "zh-Hans",
        }
    }

    pub fn from_slug(slug: Option<&str>) -> Self {
        match slug {
            Some("en") => Self::English,
            Some("zh-Hans" | "zh-CN" | "zh") => Self::ZhHans,
            Some("system") | None => Self::System,
            Some(_) => Self::System,
        }
    }

    /// Label shown on the settings control; language names stay native.
    pub fn choice_label(self) -> String {
        match self {
            Self::System => t("settings.language.system"),
            Self::English => t("settings.language.english"),
            Self::ZhHans => t("settings.language.zh_hans"),
        }
    }

    /// Locale tag gpui-component / rust-i18n understand.
    pub fn component_locale(self) -> &'static str {
        match self.resolve() {
            ResolvedLocale::English => "en",
            ResolvedLocale::ZhHans => "zh-CN",
        }
    }

    pub fn resolve(self) -> ResolvedLocale {
        match self {
            Self::English => ResolvedLocale::English,
            Self::ZhHans => ResolvedLocale::ZhHans,
            Self::System => system_locale(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResolvedLocale {
    English,
    ZhHans,
}

fn system_locale() -> ResolvedLocale {
    // Prefer a Chinese UI when the process environment says so. Cloud and
    // Linux builds have no AppKit locale; LANG / LC_ALL cover those, and a
    // Chinese-first personal build still wins when the preference is pinned.
    let lang = std::env::var("LC_ALL")
        .or_else(|_| std::env::var("LC_MESSAGES"))
        .or_else(|_| std::env::var("LANG"))
        .unwrap_or_default();
    let lang = lang.to_ascii_lowercase();
    if lang.starts_with("zh") {
        ResolvedLocale::ZhHans
    } else {
        ResolvedLocale::English
    }
}

fn catalog(locale: ResolvedLocale) -> &'static HashMap<String, String> {
    match locale {
        ResolvedLocale::English => en_catalog(),
        ResolvedLocale::ZhHans => zh_catalog(),
    }
}

fn parse_catalog(raw: &str) -> HashMap<String, String> {
    let value: Value = serde_json::from_str(raw).expect("i18n catalog must be valid JSON");
    let Value::Object(map) = value else {
        panic!("i18n catalog must be a JSON object");
    };
    map.into_iter()
        .filter_map(|(key, value)| match value {
            Value::String(text) => Some((key, text)),
            _ => None,
        })
        .collect()
}

fn en_catalog() -> &'static HashMap<String, String> {
    static EN: OnceLock<HashMap<String, String>> = OnceLock::new();
    EN.get_or_init(|| parse_catalog(include_str!("en.json")))
}

fn zh_catalog() -> &'static HashMap<String, String> {
    static ZH: OnceLock<HashMap<String, String>> = OnceLock::new();
    ZH.get_or_init(|| parse_catalog(include_str!("zh-CN.json")))
}

fn active_preference() -> &'static Mutex<LanguagePreference> {
    static PREFERENCE: OnceLock<Mutex<LanguagePreference>> = OnceLock::new();
    PREFERENCE.get_or_init(|| Mutex::new(LanguagePreference::default()))
}

/// Look up a UI string for the active preference. Falls back to English, then
/// the key itself so a missing entry is obvious in development.
pub fn t(key: &str) -> String {
    let preference = *active_preference()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let resolved = preference.resolve();
    catalog(resolved)
        .get(key)
        .cloned()
        .or_else(|| en_catalog().get(key).cloned())
        .unwrap_or_else(|| key.to_string())
}

/// English catalog entry, for bilingual search and for tests that pin English.
pub fn english(key: &str) -> String {
    en_catalog()
        .get(key)
        .cloned()
        .unwrap_or_else(|| key.to_string())
}

/// [`t`] with `{name}` placeholders replaced. Names are matched literally,
/// including the braces, so call sites spell `("{scope}", value)`.
pub fn t_replace(key: &str, replacements: &[(&str, &str)]) -> String {
    let mut text = t(key);
    for (needle, value) in replacements {
        text = text.replace(needle, value);
    }
    text
}

/// Install the preference for this process and sync gpui-component's locale.
pub fn apply(preference: LanguagePreference) {
    if let Ok(mut slot) = active_preference().lock() {
        *slot = preference;
    }
    gpui_component::set_locale(preference.component_locale());
}

pub fn current() -> LanguagePreference {
    *active_preference()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chinese_catalog_covers_the_english_keys() {
        let en = en_catalog();
        let zh = zh_catalog();
        for key in en.keys() {
            assert!(zh.contains_key(key), "missing zh-CN key: {key}");
        }
    }

    #[test]
    fn every_keybinding_has_an_action_string() {
        for spec in crate::keybindings::REGISTRY {
            let key = format!("action.{}", spec.id);
            assert_eq!(
                en_catalog().get(&key).map(String::as_str),
                Some(spec.label),
                "English action label drift for {}",
                spec.id
            );
            assert!(
                zh_catalog().contains_key(&key),
                "missing zh-CN action key: {key}"
            );
        }
    }

    #[test]
    fn slug_round_trips() {
        for preference in LanguagePreference::ALL {
            assert_eq!(
                LanguagePreference::from_slug(Some(preference.slug())),
                preference
            );
        }
        assert_eq!(
            LanguagePreference::from_slug(None),
            LanguagePreference::System
        );
        assert_eq!(
            LanguagePreference::from_slug(Some("zh-CN")),
            LanguagePreference::ZhHans
        );
    }

    #[test]
    fn apply_switches_lookup_and_component_locale() {
        apply(LanguagePreference::English);
        assert_eq!(current(), LanguagePreference::English);
        assert_eq!(t("welcome.title"), "Connect a database");
        assert_eq!(&*gpui_component::locale(), "en");
        apply(LanguagePreference::ZhHans);
        assert_eq!(current(), LanguagePreference::ZhHans);
        assert_eq!(t("welcome.title"), "连接数据库");
        assert_eq!(&*gpui_component::locale(), "zh-CN");
        apply(LanguagePreference::System);
        assert_eq!(current(), LanguagePreference::System);
    }

    #[test]
    fn explorer_grid_and_status_keys_are_chinese() {
        // Read the catalogs directly so parallel tests that call `apply` cannot
        // race this check. Coverage of key presence is the point here.
        let zh = zh_catalog();
        let en = en_catalog();
        for (key, chinese, english) in [
            ("explorer.category.tables", "表", "Tables"),
            ("explorer.files", "文件", "Files"),
            ("explorer.pinned", "已固定", "Pinned"),
            ("status.apply_edits", "应用编辑", "Apply edits"),
            ("status.edit_classic", "经典", "Classic"),
            ("status.count", "计数", "Count"),
            ("grid.copy", "复制", "Copy"),
            (
                "empty.open_table_or_query",
                "从侧栏打开表，或开始新查询。",
                "Open a table from the sidebar, or start a new query.",
            ),
        ] {
            assert_eq!(zh.get(key).map(String::as_str), Some(chinese), "{key}");
            assert_eq!(en.get(key).map(String::as_str), Some(english), "{key}");
        }
    }

    #[test]
    fn query_chrome_and_dialog_keys_are_chinese() {
        let zh = zh_catalog();
        let en = en_catalog();
        for (key, chinese, english) in [
            ("query.toolbar.run", "运行", "Run"),
            ("query.toolbar.data", "数据", "Data"),
            ("query.filter.add", "添加筛选", "Add filter"),
            ("query.switcher.messages", "消息", "Messages"),
            ("dialog.button.cancel", "取消", "Cancel"),
            ("dialog.button.discard", "丢弃", "Discard"),
            ("dialog.discard.title_close", "关闭标签页", "Close tab"),
            ("dialog.queue.title", "运行已停止", "Run stopped"),
            (
                "toast.copied_create",
                "已复制 CREATE 语句。",
                "Copied the CREATE statement.",
            ),
        ] {
            assert_eq!(zh.get(key).map(String::as_str), Some(chinese), "{key}");
            assert_eq!(en.get(key).map(String::as_str), Some(english), "{key}");
        }
    }

    #[test]
    fn import_export_and_remaining_chrome_keys_are_chinese() {
        let zh = zh_catalog();
        let en = en_catalog();
        for (key, chinese, english) in [
            ("import.header", "第一行是表头", "First row is a header"),
            ("import.txn.all_or_nothing", "全部或全不", "All or nothing"),
            ("export.all_rows", "导出全部行", "Export All Rows"),
            ("export.schema_title", "将架构导出为 SQL", "Export Schema as SQL"),
            ("edit.insert_title", "插入", "Insert"),
            ("edit.delete_row_title", "删除行", "Delete row"),
            ("diagram.find_table", "查找表", "Find table"),
            ("structure.columns", "列", "Columns"),
            ("users.report.superusers", "超级用户", "Superusers"),
            ("grants.review", "审阅更改…", "Review changes…"),
            ("notice.connection_not_open", "连接未打开。", "The connection is not open."),
            ("palette.scratch_query", "临时查询", "Scratch query"),
            ("grid.binary_no_edit", "此连接上无法编辑二进制值。", "Binary values cannot be edited on this connection."),
        ] {
            assert_eq!(zh.get(key).map(String::as_str), Some(chinese), "{key}");
            assert_eq!(en.get(key).map(String::as_str), Some(english), "{key}");
        }
    }
}
