use serde::{Deserialize, Serialize};

// ------------------------------------------------------------------ //
//  Zone
// ------------------------------------------------------------------ //

/// A single farmable zone/run type (e.g. "Baal Runs", "Chaos Sanctuary").
/// Stored as a plain string in TOML for now. When metadata is introduced
/// later, this struct is ready to be extended and the TOML format can
/// migrate to [[zones]] array of tables at that point.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Zone {
    pub name: String,
}

impl Zone {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }

    /// Returns the sanitized folder name for this zone.
    /// e.g. "Chaos Sanctuary" -> "chaos_sanctuary"
    pub fn sanitized_name(&self) -> String {
        self.name
            .to_lowercase()
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '_' })
            .collect::<String>()
            .split('_')
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("_")
    }
}

// ------------------------------------------------------------------ //
//  ZonesConfig
// ------------------------------------------------------------------ //

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZonesConfig {
    pub zones: Vec<Zone>,
}

impl ZonesConfig {
    pub fn new(zones: Vec<Zone>) -> Result<Self, String> {
        if zones.is_empty() {
            return Err("ZonesConfig requires at least one zone".to_string());
        }
        Ok(Self { zones })
    }

    pub fn default_config() -> Self {
    Self {
        zones: vec![
            // Act 1 - Boss runs
            Zone::new("Andariel"),
            Zone::new("The Countess"),
            // Act 1 - Area farms
            Zone::new("The Pit"),
            Zone::new("Mausoleum"),
            Zone::new("The Crypt"),
            // Act 2 - Area farms
            Zone::new("Ancient Tunnels"),
            Zone::new("Arcane Sanctuary"),
            // Act 3 - Boss & area runs
            Zone::new("Mephisto"),
            Zone::new("Travincal"),
            Zone::new("Lower Kurast"),
            // Act 4 - Boss & area runs
            Zone::new("Diablo"),
            Zone::new("Chaos Sanctuary"),
            // Act 5 - Boss runs
            Zone::new("Baal"),
            Zone::new("Nihlathak"),
            Zone::new("Pindleskin"),
            Zone::new("Eldritch & Shenk"),
            // Act 5 - Area farms
            Zone::new("Worldstone Keep"),
            Zone::new("The Secret Cow Level"),
        ],
    }
}


}
