pub mod storage;

use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

impl ThemeMode {
    pub fn toggle(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }

    pub fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    pub fn from_str(value: &str) -> Option<Self> {
        match value.trim() {
            "dark" => Some(Self::Dark),
            "light" => Some(Self::Light),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LanguageCode {
    #[default]
    Uz,
    Kk,
    Ky,
    En,
    Ru,
}

impl LanguageCode {
    pub const ALL: [Self; 5] = [Self::Uz, Self::Kk, Self::Ky, Self::En, Self::Ru];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Uz => "uz",
            Self::Kk => "kk",
            Self::Ky => "ky",
            Self::En => "en",
            Self::Ru => "ru",
        }
    }

    pub fn from_str(value: &str) -> Option<Self> {
        match value.trim() {
            "uz" => Some(Self::Uz),
            "kk" => Some(Self::Kk),
            "ky" => Some(Self::Ky),
            "en" => Some(Self::En),
            "ru" => Some(Self::Ru),
            _ => None,
        }
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Self::Uz => "Õzbekça",
            Self::Kk => "Қазақша",
            Self::Ky => "Кыргызча",
            Self::En => "English",
            Self::Ru => "Русский",
        }
    }

    pub fn index(self) -> u32 {
        match self {
            Self::Uz => 0,
            Self::Kk => 1,
            Self::Ky => 2,
            Self::En => 3,
            Self::Ru => 4,
        }
    }

    pub fn from_index(index: u32) -> Self {
        Self::ALL.get(index as usize).copied().unwrap_or(Self::Uz)
    }
}

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub theme: ThemeMode,
    pub language: LanguageCode,
    pub autostart: bool,
    pub managed_packages: BTreeSet<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Dark,
            language: LanguageCode::Uz,
            autostart: true,
            managed_packages: BTreeSet::new(),
        }
    }
}

impl AppConfig {
    pub fn record_managed_package(&mut self, pkg_name: &str) {
        self.managed_packages.insert(pkg_name.to_string());
    }

    pub fn remove_managed_package(&mut self, pkg_name: &str) {
        self.managed_packages.remove(pkg_name);
    }
}
