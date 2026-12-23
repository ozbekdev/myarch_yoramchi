pub mod en;
pub mod kk;
pub mod ky;
pub mod ru;
pub mod uz;

use crate::config::LanguageCode;

#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub struct Translations {
    pub app_name: &'static str,
    pub app_subtitle: &'static str,

    // Navigation
    pub nav_apps: &'static str,
    pub nav_system: &'static str,
    pub nav_cleanup: &'static str,
    pub nav_settings: &'static str,

    // Common
    pub status_installed: &'static str,
    pub status_not_installed: &'static str,
    pub status_managed: &'static str,
    pub btn_install: &'static str,
    pub btn_remove: &'static str,
    pub btn_back: &'static str,
    pub btn_refresh_status: &'static str,
    pub btn_install_selected: &'static str,
    pub btn_update_system: &'static str,
    pub btn_update_aur: &'static str,
    pub btn_clear_log: &'static str,
    pub label_theme_dark: &'static str,
    pub label_theme_light: &'static str,

    // Recommended apps view
    pub apps_title: &'static str,
    pub apps_desc: &'static str,
    pub apps_summary_format: &'static str,
    pub apps_paru_missing: &'static str,

    // Package descriptions
    pub desc_chrome: &'static str,
    pub desc_vscode: &'static str,
    pub desc_chatgpt: &'static str,
    pub desc_claude: &'static str,
    pub desc_telegram: &'static str,
    pub desc_yandex_music: &'static str,
    pub desc_antigravity: &'static str,

    // System update view
    pub system_title: &'static str,
    pub system_desc: &'static str,
    pub system_card_title: &'static str,
    pub system_card_desc: &'static str,
    pub system_command_label: &'static str,
    pub log_title: &'static str,
    pub log_empty: &'static str,
    pub log_started_update: &'static str,
    pub log_started_install: &'static str,
    pub log_started_remove: &'static str,
    pub log_finished: &'static str,
    pub log_error_prefix: &'static str,
    pub log_status_refreshed: &'static str,

    // Cleanup view
    pub cleanup_title: &'static str,
    pub cleanup_desc: &'static str,
    pub cleanup_empty_title: &'static str,
    pub cleanup_empty_desc: &'static str,
    pub cleanup_origin_managed: &'static str,

    // Settings view
    pub settings_title: &'static str,
    pub settings_desc: &'static str,
    pub settings_autostart_title: &'static str,
    pub settings_autostart_desc: &'static str,
    pub settings_autostart_enabled: &'static str,
    pub settings_autostart_disabled: &'static str,
    pub settings_theme_title: &'static str,
    pub settings_theme_desc: &'static str,
    pub settings_language_title: &'static str,
    pub settings_language_desc: &'static str,
    pub settings_about_title: &'static str,
    pub settings_about_desc: &'static str,
    pub settings_config_path_label: &'static str,
    pub settings_sys_lang_title: &'static str,
    pub settings_sys_lang_desc: &'static str,
    pub settings_sys_lang_apply: &'static str,

    // Mirror selector (reflector)
    pub mirror_title: &'static str,
    pub mirror_desc: &'static str,
    pub mirror_country: &'static str,
    pub mirror_protocol: &'static str,
    pub mirror_sort: &'static str,
    pub mirror_btn_search: &'static str,
    pub mirror_btn_searching: &'static str,
    pub mirror_btn_save: &'static str,
    pub mirror_btn_install_reflector: &'static str,
    pub mirror_missing_reflector: &'static str,
    pub mirror_empty: &'static str,
    pub mirror_saved_log: &'static str,
    pub mirror_found_prefix: &'static str,

    // AUR search view
    pub nav_aur: &'static str,
    pub aur_title: &'static str,
    pub aur_desc: &'static str,
    pub aur_search_placeholder: &'static str,
    pub aur_btn_search: &'static str,
    pub aur_btn_searching: &'static str,
    pub aur_empty: &'static str,
    pub aur_no_results: &'static str,
    pub aur_found_prefix: &'static str,
    pub aur_btn_installed: &'static str,
    pub aur_installed_title: &'static str,
    pub aur_installed_desc: &'static str,
    pub aur_installed_empty: &'static str,

    // Reboot prompt after system locale change
    pub reboot_title: &'static str,
    pub reboot_message: &'static str,
    pub reboot_btn_later: &'static str,
    pub reboot_btn_now: &'static str,

    // Background update notification
    pub notif_updates_title: &'static str,
    pub notif_updates_body_prefix: &'static str,

    // Sudo password prompt
    pub sudo_title: &'static str,
    pub sudo_desc: &'static str,
    pub sudo_placeholder: &'static str,
    pub sudo_btn_cancel: &'static str,
    pub sudo_btn_confirm: &'static str,
    pub sudo_btn_checking: &'static str,
    pub sudo_err_empty: &'static str,
    pub sudo_err_wrong_password: &'static str,
    pub sudo_err_not_allowed: &'static str,
}

impl Translations {
    pub fn for_language(lang: LanguageCode) -> &'static Self {
        match lang {
            LanguageCode::Uz => &uz::STRINGS,
            LanguageCode::Kk => &kk::STRINGS,
            LanguageCode::Ky => &ky::STRINGS,
            LanguageCode::En => &en::STRINGS,
            LanguageCode::Ru => &ru::STRINGS,
        }
    }
}
