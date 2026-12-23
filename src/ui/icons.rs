use crate::core::packages::AppIcon;
use gtk4::prelude::{BoxExt, WidgetExt};
use gtk4::{Align, Box as GtkBox, Label, Orientation};

/// Verified Remix Icon v4 codepoints (`ea01`–`f69d`).
pub mod code {
    pub const APPS: &str = "\u{ea42}";
    pub const REFRESH: &str = "\u{f064}";
    pub const SETTINGS: &str = "\u{f0e6}";
    pub const MOON: &str = "\u{ef75}";
    pub const SUN: &str = "\u{f1bf}";
    pub const DOWNLOAD: &str = "\u{ec54}";
    pub const CHECK_CIRCLE_FILL: &str = "\u{eb80}";
    pub const TERMINAL_BOX: &str = "\u{f1f6}";
    pub const GLOBAL: &str = "\u{edcf}";
    pub const SHIELD_CHECK: &str = "\u{f100}";
    pub const ROCKET: &str = "\u{f096}";
    pub const INFO: &str = "\u{ee59}";
    pub const ARROW_LEFT: &str = "\u{ea60}";

    // App brand / category icons
    pub const CHROME: &str = "\u{eb8d}";
    pub const CODE: &str = "\u{ebad}";
    pub const OPENAI: &str = "\u{f34b}";
    pub const ROBOT: &str = "\u{f3d8}";
    pub const TELEGRAM: &str = "\u{f1f0}";
    pub const MUSIC: &str = "\u{ef83}";
    pub const SPARKLING: &str = "\u{f36d}";
}

pub fn app_icon_glyph(icon: AppIcon) -> &'static str {
    match icon {
        AppIcon::Chrome => code::CHROME,
        AppIcon::Code => code::CODE,
        AppIcon::ChatGpt => code::OPENAI,
        AppIcon::Claude => code::ROBOT,
        AppIcon::Telegram => code::TELEGRAM,
        AppIcon::Music => code::MUSIC,
        AppIcon::Antigravity => code::SPARKLING,
        AppIcon::Docker => code::TERMINAL_BOX,
    }
}

pub fn icon_label(glyph: &str, css_class: &str) -> Label {
    let label = Label::new(Some(glyph));
    label.add_css_class("remix-icon");
    if !css_class.is_empty() {
        label.add_css_class(css_class);
    }
    label.set_halign(Align::Center);
    label.set_valign(Align::Center);
    label
}

/// Fixed-size, non-expanding square icon tile so icons never stretch on window resize.
pub fn icon_tile(glyph: &str, tile_class: &str, icon_class: &str, size: i32) -> GtkBox {
    let tile = GtkBox::new(Orientation::Horizontal, 0);
    tile.add_css_class(tile_class);
    tile.set_size_request(size, size);
    tile.set_hexpand(false);
    tile.set_vexpand(false);
    tile.set_halign(Align::Center);
    tile.set_valign(Align::Center);

    let label = icon_label(glyph, icon_class);
    label.set_size_request(size, size);
    tile.append(&label);
    tile
}
