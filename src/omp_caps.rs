//! Version- and schema-aware omp capabilities.
//!
//! Nyx drives the real omp binary, so UI affordances must follow the installed
//! omp build. Config keys are discovered from `omp config list --json`; new
//! version-gated features are declared here with explicit minimum versions so
//! older omp binaries never receive unsupported flags or config values.

use serde_json::Value;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct OmpVersion {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl OmpVersion {
    /// Parse the first `major.minor.patch` triple from a version string such
    /// as `omp/19.8.16`, `19.8.16-beta.1`, or `omp 19.8.16`.
    pub fn parse(raw: &str) -> Option<Self> {
        let bytes = raw.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if !bytes[i].is_ascii_digit() {
                i += 1;
                continue;
            }
            let start = i;
            let major = parse_component(raw, &mut i)?;
            if bytes.get(i) != Some(&b'.') {
                continue;
            }
            i += 1;
            let minor = match parse_component(raw, &mut i) {
                Some(v) => v,
                None => {
                    let _ = start;
                    continue;
                }
            };
            if bytes.get(i) != Some(&b'.') {
                continue;
            }
            i += 1;
            let patch = match parse_component(raw, &mut i) {
                Some(v) => v,
                None => continue,
            };
            return Some(Self { major, minor, patch });
        }
        None
    }

    pub fn at_least(self, major: u64, minor: u64, patch: u64) -> bool {
        self >= (Self { major, minor, patch })
    }
}

fn parse_component(s: &str, i: &mut usize) -> Option<u64> {
    let bytes = s.as_bytes();
    let start = *i;
    while *i < bytes.len() && bytes[*i].is_ascii_digit() {
        *i += 1;
    }
    if *i == start {
        return None;
    }
    s[start..*i].parse().ok()
}

/// Capabilities derived from the installed omp version and config schema.
#[derive(Clone, Debug, Default)]
pub struct OmpCapabilities {
    pub version: Option<OmpVersion>,
    config_keys: HashSet<String>,
    config_known: bool,
}

impl OmpCapabilities {
    pub fn from_parts(version: Option<&str>, config_keys: &HashSet<String>, config_known: bool) -> Self {
        Self {
            version: version.and_then(OmpVersion::parse),
            config_keys: config_keys.clone(),
            config_known,
        }
    }

    /// True when the key is known to exist, or when the config schema could
    /// not be read at all (keep existing behavior instead of hiding features).
    pub fn supports_config(&self, key: &str) -> bool {
        !self.config_known || self.config_keys.contains(key)
    }

    pub fn at_least(&self, major: u64, minor: u64, patch: u64) -> bool {
        self.version.map(|v| v.at_least(major, minor, patch)).unwrap_or(false)
    }

    /// omp 19.8.15 added `video` to model input modalities and allowed custom
    /// models to declare it in models.yml.
    pub fn custom_model_video_input(&self) -> bool {
        self.at_least(19, 8, 15)
    }

    /// omp 19.8.16 added purchased credit reporting (`UsageReport.credits`).
    pub fn usage_credits(&self) -> bool {
        self.at_least(19, 8, 16)
    }
}

/// Read the key set from an `omp config list --json` document.
pub fn config_keys_from_value(value: &Value) -> HashSet<String> {
    value
        .as_object()
        .map(|o| o.keys().cloned().collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_omp_version_strings() {
        assert_eq!(OmpVersion::parse("omp/19.8.16"), Some(OmpVersion { major: 19, minor: 8, patch: 16 }));
        assert_eq!(OmpVersion::parse("19.8.14-beta.1"), Some(OmpVersion { major: 19, minor: 8, patch: 14 }));
        assert_eq!(OmpVersion::parse("omp 20.0.1"), Some(OmpVersion { major: 20, minor: 0, patch: 1 }));
        assert_eq!(OmpVersion::parse("not a version"), None);
    }

    #[test]
    fn gates_features_by_omp_version() {
        let v14 = OmpCapabilities::from_parts(Some("omp/19.8.14"), &HashSet::new(), false);
        assert!(!v14.custom_model_video_input());
        assert!(!v14.usage_credits());

        let v16 = OmpCapabilities::from_parts(Some("omp/19.8.16"), &HashSet::new(), false);
        assert!(v16.custom_model_video_input());
        assert!(v16.usage_credits());
    }

    #[test]
    fn unknown_schema_keeps_features_and_known_schema_hides_missing() {
        let unknown = OmpCapabilities::from_parts(Some("omp/19.8.16"), &HashSet::new(), false);
        assert!(unknown.supports_config("stt.enabled"));
        let known = OmpCapabilities::from_parts(
            Some("omp/19.8.16"),
            &["stt.enabled".to_string()].into_iter().collect(),
            true,
        );
        assert!(known.supports_config("stt.enabled"));
        assert!(!known.supports_config("providers.cacheWarming"));
    }
}
