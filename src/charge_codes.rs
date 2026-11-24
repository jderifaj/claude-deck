//! Saved charge codes, grouped under titled sections:
//! ~/.claude-deck/charge-codes.json

use std::{fs, path::PathBuf};

use serde::{Deserialize, Serialize};

use crate::catalog::deck_dir;

#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Debug)]
pub struct ChargeSection {
    pub title: String,
    pub codes: Vec<String>,
    /// Whether the section's accordion is open. Sections saved before
    /// there was an accordion load closed, so a long list starts tidy.
    #[serde(default)]
    pub open: bool,
    /// Shown in the side bar, below Recent Projects, instead of in the
    /// Charge Codes panel (for things that aren't charge codes).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub in_sidebar: bool,
}

fn path() -> PathBuf {
    deck_dir().join("charge-codes.json")
}

pub fn load() -> Vec<ChargeSection> {
    fs::read_to_string(path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

pub fn save(sections: &[ChargeSection]) {
    let _ = fs::create_dir_all(deck_dir());
    if let Ok(json) = serde_json::to_string_pretty(sections) {
        let _ = fs::write(path(), json);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sections_saved_without_open_load_closed() {
        let s: Vec<ChargeSection> = serde_json::from_str(r#"[{"title":"A","codes":["1"]}]"#).unwrap();
        assert!(!s[0].open);
        let s: Vec<ChargeSection> = serde_json::from_str(r#"[{"title":"A","codes":[],"open":true}]"#).unwrap();
        assert!(s[0].open);
    }
}
