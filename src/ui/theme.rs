use crate::config::ThemeMode;
use gtk4::gdk::Display;
use gtk4::{CssProvider, STYLE_PROVIDER_PRIORITY_APPLICATION};

const SHARED_CSS: &str = r#"
* {
    font-family: "Space Grotesk", "Noto Sans", "DejaVu Sans", sans-serif;
}

.remix-icon {
    font-family: "remixicon";
    font-size: 18px;
    font-weight: 400;
}

.remix-icon-sm {
    font-size: 16px;
}

.remix-icon-lg {
    font-size: 22px;
}

window {
    background-color: @window_bg;
    color: @text_primary;
    font-size: 14px;
}

/* M3 Top / Bottom bars */
.top-bar {
    background-color: @header_bg;
    border-bottom: 1px solid @border_color;
    padding: 12px 18px;
}

.footer-bar {
    background-color: @header_bg;
    border-top: 1px solid @border_color;
    padding: 12px 16px;
}

/* Prominent M3 Tonal Pill Back Button */
.back-button {
    background-color: @secondary_container;
    color: @on_secondary_container;
    border: none;
    border-radius: 999px;
    padding: 8px 18px;
    font-size: 14px;
    font-weight: 600;
}

.back-button:hover {
    background-color: @primary_container;
    color: @on_primary_container;
}

.bar-title {
    font-size: 16px;
    font-weight: 600;
    color: @text_primary;
}

/* Main content area */
.content-area {
    background-color: @window_bg;
    padding: 18px 22px 16px 22px;
}

.section-header {
    padding-bottom: 8px;
}

.header-circle {
    background-color: @primary_container;
    color: @on_primary_container;
    border-radius: 999px;
}

.section-heading {
    font-size: 19px;
    font-weight: 700;
    color: @text_primary;
    letter-spacing: -0.2px;
}

.section-sub {
    font-size: 13px;
    color: @text_secondary;
}

/* M3 Surface Container Cards */
.grid-tile {
    background-color: @surface_bg;
    border: 1px solid @border_color;
    border-radius: 16px;
    padding: 13px 16px;
    color: @text_primary;
}

.grid-tile:hover {
    background-color: @hover_bg;
}

/* M3 Pill Action Buttons */
.grid-button {
    background-color: @surface_bg;
    border: 1px solid @border_color;
    border-radius: 16px;
    padding: 12px 16px;
    color: @text_primary;
    font-size: 14.5px;
    font-weight: 500;
}

.grid-button:hover {
    background-color: @hover_bg;
    border-color: @border_strong;
}

.grid-button:disabled {
    opacity: 0.45;
}

.grid-button-primary {
    background-color: @primary_container;
    border: 1px solid transparent;
    border-radius: 16px;
    padding: 12px 16px;
    color: @on_primary_container;
    font-size: 14.5px;
    font-weight: 600;
}

.grid-button-primary:hover {
    background-color: @accent;
    color: @on_accent;
}

.grid-button-primary:disabled {
    opacity: 0.45;
}

.footer-button {
    background-color: @surface_bg;
    border: 1px solid @border_color;
    border-radius: 999px;
    padding: 9px 14px;
    color: @text_primary;
    font-size: 13.5px;
    font-weight: 500;
}

.footer-button:hover {
    background-color: @secondary_container;
    color: @on_secondary_container;
    border-color: transparent;
}

.tile-title {
    font-size: 15px;
    font-weight: 600;
    color: @text_primary;
}

.tile-sub {
    font-size: 12.5px;
    color: @text_secondary;
}

.icon-accent {
    color: @accent;
}

.icon-success {
    color: @success;
}

.icon-warning {
    color: @warning;
}

.icon-danger {
    color: @danger;
}

.badge {
    border-radius: 999px;
    padding: 4px 10px;
    font-size: 11.5px;
    font-weight: 600;
}

.badge-installed {
    background-color: @success_soft;
    color: @success;
}

.badge-missing {
    background-color: @hover_bg;
    color: @text_secondary;
}

/* M3 Inline Pill Buttons */
.inline-btn {
    border-radius: 999px;
    padding: 7px 16px;
    font-size: 13px;
    font-weight: 600;
    border: none;
    background-color: @primary_container;
    color: @on_primary_container;
}

.inline-btn:hover {
    background-color: @accent;
    color: @on_accent;
}

.inline-btn:disabled {
    opacity: 0.45;
}

.inline-btn-danger {
    border-radius: 999px;
    padding: 7px 16px;
    font-size: 13px;
    font-weight: 600;
    border: none;
    background-color: @danger_soft;
    color: @danger;
}

.inline-btn-danger:hover {
    background-color: @danger;
    color: @on_danger;
}

.cmd-box {
    background-color: @code_bg;
    border: 1px solid @border_color;
    border-radius: 12px;
    padding: 10px 14px;
    font-family: "JetBrains Mono", "Fira Code", monospace;
    font-size: 13px;
    color: @text_secondary;
}

.warning-banner {
    background-color: @warning_soft;
    border: 1px solid @warning;
    border-radius: 12px;
    padding: 9px 14px;
    color: @warning;
    font-size: 13px;
    font-weight: 500;
}

/* M3 Controls */
switch {
    background-color: @btn_bg;
    border: 1px solid @border_strong;
    border-radius: 999px;
}

switch:checked {
    background-color: @accent;
    border-color: @accent;
}

switch slider {
    background-color: @text_primary;
    border-radius: 999px;
}

dropdown > button,
menubutton.multi-select > button {
    background-color: @btn_bg;
    border: 1px solid @border_color;
    border-radius: 12px;
    padding: 7px 14px;
    font-size: 13.5px;
    color: @text_primary;
}

dropdown > button:hover,
menubutton.multi-select > button:hover {
    background-color: @hover_bg;
    border-color: @border_strong;
}

.popover-list {
    padding: 8px;
}

entry, searchentry {
    background-color: @code_bg;
    border: 1px solid @border_color;
    border-radius: 12px;
    padding: 8px 14px;
    font-size: 14px;
    color: @text_primary;
}

entry:focus, searchentry:focus-within {
    border-color: @accent;
}

checkbutton check {
    min-width: 19px;
    min-height: 19px;
    border-radius: 6px;
    border: 1.5px solid @border_strong;
    background-color: transparent;
}

checkbutton check:checked {
    background-color: @accent;
    border-color: @accent;
    color: @on_accent;
}

scrollbar slider {
    background-color: @border_strong;
    border-radius: 999px;
    min-width: 6px;
}
"#;

/// Google Material Design 3 — Dark color scheme (tonal Blue palette)
const DARK_VARS: &str = r#"
@define-color window_bg #131314;
@define-color header_bg #1e1f20;
@define-color surface_bg #1e1f20;
@define-color hover_bg #282a2c;
@define-color btn_bg #2b2d30;
@define-color code_bg #0e0e0f;
@define-color border_color #3c4043;
@define-color border_strong #5f6368;

@define-color text_primary #e3e3e3;
@define-color text_secondary #c4c7c5;

@define-color accent #a8c7fa;
@define-color on_accent #062e6f;
@define-color primary_container #0842a0;
@define-color on_primary_container #d3e3fd;
@define-color secondary_container #004a77;
@define-color on_secondary_container #c2e7ff;

@define-color success #81c995;
@define-color success_soft rgba(129, 201, 149, 0.16);
@define-color danger #f2b8b5;
@define-color on_danger #601410;
@define-color danger_soft rgba(242, 184, 181, 0.16);
@define-color warning #fdd663;
@define-color warning_soft rgba(253, 214, 99, 0.14);
"#;

/// Google Material Design 3 — Light color scheme (tonal Blue palette)
const LIGHT_VARS: &str = r#"
@define-color window_bg #f8f9fa;
@define-color header_bg #f0f4f9;
@define-color surface_bg #ffffff;
@define-color hover_bg #e8eef5;
@define-color btn_bg #e9eef6;
@define-color code_bg #f3f6fc;
@define-color border_color #d3d7db;
@define-color border_strong #8e918f;

@define-color text_primary #1f1f1f;
@define-color text_secondary #444746;

@define-color accent #0b57d0;
@define-color on_accent #ffffff;
@define-color primary_container #d3e3fd;
@define-color on_primary_container #041e49;
@define-color secondary_container #c2e7ff;
@define-color on_secondary_container #001d35;

@define-color success #146c2e;
@define-color success_soft #c4eed0;
@define-color danger #b3261e;
@define-color on_danger #ffffff;
@define-color danger_soft #f9dedc;
@define-color warning #9a5700;
@define-color warning_soft #fef7e0;
"#;

pub fn create_provider() -> CssProvider {
    let provider = CssProvider::new();
    if let Some(display) = Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
    provider
}

pub fn apply_theme(provider: &CssProvider, mode: ThemeMode) {
    let vars = match mode {
        ThemeMode::Dark => DARK_VARS,
        ThemeMode::Light => LIGHT_VARS,
    };
    let css = format!("{vars}\n{SHARED_CSS}");
    provider.load_from_data(&css);
}
