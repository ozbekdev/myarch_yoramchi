use crate::config::storage::save_config;
use crate::config::AppConfig;
use crate::core::packages::query_installed_recommended;
use crate::core::updates::UpdateCheckResult;
use crate::ui::views::aur_view::AurUiState;
use crate::ui::views::system_view::MirrorUiState;
use gtk4::{Application, ApplicationWindow, CssProvider, Window};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Apps,
    System,
    Aur,
    AurInstalled,
    Settings,
}

impl Section {
    pub fn default_size(self) -> (i32, i32) {
        match self {
            Self::Apps => (860, 500),
            Self::System => (880, 610),
            Self::Aur | Self::AurInstalled => (860, 560),
            Self::Settings => (780, 490),
        }
    }
}

pub struct AppState {
    pub app: Application,
    pub config: AppConfig,
    pub installed: BTreeSet<String>,
    pub mirror: MirrorUiState,
    pub aur: AurUiState,
    pub home_window: ApplicationWindow,
    pub active_section: Option<(Section, Window)>,
    pub css_provider: CssProvider,
    pub last_notified_updates: Option<UpdateCheckResult>,
}

impl AppState {
    pub fn persist_config(&self) {
        let _ = save_config(&self.config);
    }

    pub fn refresh_installed(&mut self) {
        self.installed = query_installed_recommended();
    }

    pub fn mirror_snapshot(&self) -> MirrorUiState {
        MirrorUiState {
            countries: self.mirror.countries.clone(),
            selected_countries: self.mirror.selected_countries.clone(),
            selected_protocols: self.mirror.selected_protocols.clone(),
            sort: self.mirror.sort,
            searching: self.mirror.searching,
            mirrorlist_preview: self.mirror.mirrorlist_preview.clone(),
            found_count: self.mirror.found_count,
            last_error: self.mirror.last_error.clone(),
        }
    }

    pub fn aur_snapshot(&self) -> AurUiState {
        AurUiState {
            query: self.aur.query.clone(),
            results: self.aur.results.clone(),
        }
    }
}
