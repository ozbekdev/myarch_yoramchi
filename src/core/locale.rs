use std::fs;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemLocale {
    Uz,
    Kk,
    Ky,
    En,
    Ru,
    Tr,
}

impl SystemLocale {
    pub const ALL: [Self; 6] = [
        Self::Uz,
        Self::Kk,
        Self::Ky,
        Self::En,
        Self::Ru,
        Self::Tr,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::Uz => "uz_UZ.UTF-8",
            Self::Kk => "kk_KZ.UTF-8",
            Self::Ky => "ky_KG.UTF-8",
            Self::En => "en_US.UTF-8",
            Self::Ru => "ru_RU.UTF-8",
            Self::Tr => "tr_TR.UTF-8",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Uz => "Õzbekça (uz_UZ.UTF-8)",
            Self::Kk => "Қазақша (kk_KZ.UTF-8)",
            Self::Ky => "Кыргызча (ky_KG.UTF-8)",
            Self::En => "English (en_US.UTF-8)",
            Self::Ru => "Русский (ru_RU.UTF-8)",
            Self::Tr => "Türkçe (tr_TR.UTF-8)",
        }
    }

    pub fn index(self) -> u32 {
        match self {
            Self::Uz => 0,
            Self::Kk => 1,
            Self::Ky => 2,
            Self::En => 3,
            Self::Ru => 4,
            Self::Tr => 5,
        }
    }

    pub fn from_index(idx: u32) -> Self {
        Self::ALL.get(idx as usize).copied().unwrap_or(Self::En)
    }

    pub fn from_code(raw: &str) -> Option<Self> {
        let trimmed = raw.trim().trim_matches('"');
        if trimmed.starts_with("uz_") {
            Some(Self::Uz)
        } else if trimmed.starts_with("kk_") {
            Some(Self::Kk)
        } else if trimmed.starts_with("ky_") {
            Some(Self::Ky)
        } else if trimmed.starts_with("en_") {
            Some(Self::En)
        } else if trimmed.starts_with("ru_") {
            Some(Self::Ru)
        } else if trimmed.starts_with("tr_") {
            Some(Self::Tr)
        } else {
            None
        }
    }
}

/// Reads current `LANG` from `/etc/locale.conf`, defaulting to English if unavailable.
pub fn current_system_locale() -> SystemLocale {
    if let Ok(content) = fs::read_to_string("/etc/locale.conf") {
        for line in content.lines() {
            if let Some(value) = line.trim().strip_prefix("LANG=") {
                if let Some(locale) = SystemLocale::from_code(value) {
                    return locale;
                }
            }
        }
    }
    SystemLocale::En
}

/// Builds the Arch Linux command to uncomment/generate the selected locale and apply it.
pub fn build_set_locale_cmd(locale: SystemLocale) -> String {
    let code = locale.code();
    format!(
        "sudo sed -i 's/^#{code} /{code} /' /etc/locale.gen && \
         (grep -q '^{code} ' /etc/locale.gen || echo '{code} UTF-8' | sudo tee -a /etc/locale.gen) && \
         sudo locale-gen && \
         sudo localectl set-locale LANG={code}",
        code = code
    )
}
