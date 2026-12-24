// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;

pub const LANGUAGES: [&str; 4] = ["en", "th", "ja", "zh-CN"];
const MAX_CATALOG_BYTES: u64 = 256 * 1024;
type Messages = BTreeMap<String, String>;

pub struct Catalogs(BTreeMap<String, Messages>);

impl Catalogs {
    pub fn load(ui: &Path) -> Result<Self> {
        let mut catalogs = BTreeMap::new();
        for language in LANGUAGES {
            let mut bytes = Vec::new();
            std::fs::File::open(ui.join("locales").join(format!("{language}.json")))
                .with_context(|| format!("Missing interface language catalog: {language}."))?
                .take(MAX_CATALOG_BYTES + 1)
                .read_to_end(&mut bytes)?;
            ensure!(
                bytes.len() as u64 <= MAX_CATALOG_BYTES,
                "Interface language catalog is too large: {language}."
            );
            let messages: Messages = serde_json::from_slice(&bytes)
                .with_context(|| format!("Invalid interface language catalog: {language}."))?;
            catalogs.insert(language.to_owned(), messages);
        }
        Self::validate(catalogs)
    }

    fn validate(catalogs: BTreeMap<String, Messages>) -> Result<Self> {
        ensure!(
            catalogs.len() == LANGUAGES.len()
                && LANGUAGES
                    .iter()
                    .all(|language| catalogs.contains_key(*language)),
            "Incomplete interface languages."
        );
        let base = &catalogs["th"];
        ensure!(!base.is_empty(), "The default interface language is empty.");
        for (language, messages) in &catalogs {
            ensure!(
                messages.keys().eq(base.keys()),
                "Interface language keys do not match: {language}."
            );
            for (key, text) in messages {
                ensure!(
                    !key.is_empty() && !text.is_empty(),
                    "Empty interface message in {language}."
                );
                ensure!(
                    placeholders(key) == placeholders(text),
                    "Interface message placeholders do not match in {language}: {key}"
                );
            }
        }
        Ok(Self(catalogs))
    }

    #[cfg(any(feature = "desktop", test))]
    pub fn text<'a>(&'a self, language: &str, key: &'a str) -> &'a str {
        self.0
            .get(language)
            .and_then(|messages| messages.get(key))
            .map_or(key, String::as_str)
    }

    pub fn payload(&self, language: &str) -> Result<Value> {
        let messages = self
            .0
            .get(language)
            .context("Choose a supported interface language.")?;
        let mut aliases = BTreeMap::new();
        // Authored UI/backend copy uses Thai and English message identifiers.
        // Include aliases for those sources and the selected language only;
        // the browser never needs the other language catalogs.
        for source in ["th", "en", language] {
            for (key, text) in &self.0[source] {
                if !messages.contains_key(text) {
                    aliases.entry(text).or_insert(key);
                }
            }
        }
        Ok(json!({"language":language,"languages":LANGUAGES,"messages":messages,"aliases":aliases}))
    }
}

fn placeholders(text: &str) -> Vec<&str> {
    let mut names = Vec::new();
    for (start, character) in text.char_indices() {
        if character != '{' {
            continue;
        }
        if let Some((name, _)) = text[start + 1..].split_once('}') {
            if !name.is_empty()
                && name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
            {
                names.push(name);
            }
        }
    }
    names.sort_unstable();
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalogs() -> Catalogs {
        let sources = [
            ("en", include_str!("../ui/locales/en.json")),
            ("th", include_str!("../ui/locales/th.json")),
            ("ja", include_str!("../ui/locales/ja.json")),
            ("zh-CN", include_str!("../ui/locales/zh-CN.json")),
        ];
        Catalogs::validate(
            sources
                .into_iter()
                .map(|(language, text)| (language.into(), serde_json::from_str(text).unwrap()))
                .collect(),
        )
        .unwrap()
    }

    #[test]
    fn payload_contains_only_the_selected_language_and_source_aliases() {
        let catalogs = catalogs();
        for (language, settings) in [
            ("en", "Settings"),
            ("th", "การตั้งค่า"),
            ("ja", "設定"),
            ("zh-CN", "设置"),
        ] {
            let payload = catalogs.payload(language).unwrap();
            assert_eq!(payload["language"], language);
            assert_eq!(payload["messages"]["Settings"], settings);
            assert_eq!(payload["languages"].as_array().unwrap().len(), 4);
            assert!(payload.get("catalogs").is_none());
            assert_eq!(payload["aliases"]["การตั้งค่า"], "Settings");
            assert_eq!(
                payload["aliases"]["Could not connect to the app"],
                "เชื่อมต่อกับแอปไม่สำเร็จ"
            );
        }
    }

    #[test]
    fn unknown_languages_and_paths_are_rejected() {
        let catalogs = catalogs();
        for language in ["unknown", "../en", "en.json", "", "EN"] {
            assert!(catalogs.payload(language).is_err());
        }
    }

    #[test]
    fn every_locale_must_have_the_same_keys_and_placeholders() {
        let mut incomplete = catalogs().0;
        incomplete.get_mut("ja").unwrap().remove("Settings");
        assert!(Catalogs::validate(incomplete).is_err());
        let mut broken = catalogs().0;
        broken
            .get_mut("en")
            .unwrap()
            .insert("Saved {count} images".into(), "Saved images".into());
        assert!(Catalogs::validate(broken).is_err());
        assert_eq!(
            placeholders("{count} {name} {count}"),
            vec!["count", "count", "name"]
        );
    }

    #[test]
    fn missing_language_files_fail_before_the_interface_starts() {
        let absent =
            std::env::temp_dir().join(format!("nuvel-missing-languages-{}", std::process::id()));
        assert!(Catalogs::load(&absent).is_err());
    }
}
