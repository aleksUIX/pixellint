//! VAST callback diagnostics inferred from repeated URL structures.
//! These profiles cannot establish vendor ownership, acceptance or requiredness.
use crate::{
    ArtifactKind, ParamStyle, PluginRouting, PreparedArtifact, RulePackMetadata, RuleSource,
    RuleSourceLevel, Severity, ValidationReport, ValidationRequest, ValidatorPlugin,
    detect_macro_spans,
};
use serde::Deserialize;
use std::{collections::BTreeMap, sync::OnceLock};

pub const OBSERVED_VAST_ID: &str = "vendor/observed-vast";

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct Profile {
    hosts: Vec<String>,
    paths: Vec<String>,
    #[serde(default)]
    text: Vec<String>,
    #[serde(default)]
    digits: Vec<String>,
    // Check these fields only after the original profile has matched.
    #[serde(default)]
    extra_digits: Vec<String>,
    tuple: Option<Tuple>,
}

#[derive(Deserialize, Debug, Clone, Copy)]
#[serde(rename_all = "lowercase")]
enum Tuple {
    Ft,
    Smart,
    Smart6,
}

type Profiles = BTreeMap<String, Vec<&'static Profile>>;

fn profiles() -> &'static [Profile] {
    static PROFILES: OnceLock<Vec<Profile>> = OnceLock::new();
    PROFILES.get_or_init(|| {
        serde_json::from_str(include_str!("../rulepacks/observed-vast.json"))
            .expect("invalid built-in VAST profiles")
    })
}

fn index() -> &'static Profiles {
    static INDEX: OnceLock<Profiles> = OnceLock::new();
    INDEX.get_or_init(|| {
        let mut map = Profiles::new();
        for profile in profiles() {
            for host in &profile.hosts {
                map.entry(host.clone()).or_default().push(profile);
            }
        }
        map
    })
}

fn decimal(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn uuid(s: &str) -> bool {
    s.len() == 36
        && s.bytes().enumerate().all(|(i, b)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
}

fn token(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.~=".contains(&b))
}

// Paths never match across a slash. A path-only check needs recognizable
// structure even when it contains a typo, not just the right segment count.
fn matches_path(pattern: &str, path: &str) -> bool {
    let mut parts = path.split('/');
    for part in pattern.split('/') {
        let Some(value) = parts.next() else {
            return false;
        };
        let ok = match part {
            ":id" => !value.is_empty(),
            ":uuid" => value.len() >= 28 && value.contains('-'),
            ":hex" => value.len() >= 10,
            ":token" => value.len() >= 8,
            ":dotted" => value.split_once('.').is_some_and(|(prefix, payload)| {
                token(prefix) && prefix.len() <= 16 && payload.len() >= 64
            }),
            ":num" => value.as_bytes().first().is_some_and(u8::is_ascii_digit),
            literal => literal == value,
        };
        if !ok {
            return false;
        }
    }
    parts.next().is_none()
}

fn query<'a>(prepared: &'a PreparedArtifact<'_>) -> &'a str {
    prepared
        .trimmed()
        .split('#')
        .next()
        .unwrap_or_default()
        .split_once('?')
        .map_or("", |(_, query)| query)
}

impl Profile {
    fn matches(&self, prepared: &PreparedArtifact<'_>) -> bool {
        if self.tuple.is_some() {
            let mut parts = query(prepared).split(';');
            return decimal(parts.next().unwrap_or_default())
                && decimal(parts.next().unwrap_or_default())
                && parts.nth(2).is_some();
        }
        let params = prepared.params(ParamStyle::Query);
        let present = |name: &str| params.iter().any(|p| p.name == name);
        if self.digits.iter().any(|k| k == "advEntityId") {
            // Separate the named IAS envelope from bare or opaque variants.
            return present("a")
                && params.iter().any(|p| {
                    matches!(p.name.as_ref(), "advEntityId" | "pubEntityId") && decimal(&p.value)
                });
        }
        let count = (self.text.len() + self.digits.len()).min(2);
        self.text
            .iter()
            .chain(&self.digits)
            .filter(|key| present(key))
            .take(count)
            .count()
            == count
    }
}

fn select(prepared: &PreparedArtifact<'_>) -> Option<(&'static Profile, &'static str)> {
    if prepared.request().artifact_kind != ArtifactKind::VastTracker {
        return None;
    }
    let url = prepared.url()?;
    if !matches!(url.scheme.as_ref(), "http" | "https") || url.has_userinfo {
        return None;
    }
    for profile in index().get(url.host.as_deref()?)? {
        if let Some(pattern) = profile
            .paths
            .iter()
            .find(|path| matches_path(path, &url.path))
            && profile.matches(prepared)
        {
            return Some((profile, pattern));
        }
    }
    None
}

fn warn(report: &mut ValidationReport, kind: &str, field: &str, description: &str) {
    let hint = "Compare the extracted URL with the original tracker before changing the serializer. Preserve opaque values.";
    report.violations.push(crate::Violation {
        code: format!("vendor.observed-vast.{kind}"),
        severity: Severity::Warning,
        field: Some(field.into()),
        message: format!("{field} {description} in this observed VAST callback format."),
        fix_hint: Some(hint.into()),
        source: RuleSource {
            level: RuleSourceLevel::Heuristic,
            name: "Observed VAST callback structure".into(),
            reference: Some("https://pixellint.org/packs/observed-vast/".into()),
        },
        targets: vec![],
    });
}

fn validate_tuple(tuple: Tuple, raw: &str, report: &mut ValidationReport) {
    let slots = match tuple {
        Tuple::Ft => 9,
        Tuple::Smart => 7,
        Tuple::Smart6 => 6,
    };
    if raw.split(';').count() != slots {
        warn(
            report,
            "tuple.length",
            "query",
            &format!("usually has {slots} semicolon-separated positions"),
        );
        return;
    }
    for (i, value) in raw.split(';').enumerate() {
        // Smartclip allows a blank fourth slot and opaque trailing fields.
        if !matches!(tuple, Tuple::Ft) && i >= 2 {
            continue;
        }
        let field = format!("query[{}]", i + 1);
        if value.trim().is_empty() {
            warn(report, "tuple.empty", &field, "is usually populated");
        } else if (i < 6 || i == 8) && !decimal(value) && detect_macro_spans(value).is_empty() {
            warn(
                report,
                "tuple.digits",
                &field,
                "usually contains decimal digits",
            );
        }
    }
}

/// Structural fallback for extracted VAST callbacks on reviewed routes.
pub struct ObservedVastRulePack {
    metadata: RulePackMetadata,
}

impl Default for ObservedVastRulePack {
    fn default() -> Self {
        let description = "Heuristic checks on extracted VAST tracker URLs. These observations do not establish vendor requirements.";
        Self {
            metadata: RulePackMetadata {
                id: OBSERVED_VAST_ID.into(),
                display_name: "Observed VAST callbacks".into(),
                description: description.into(),
                source_level: RuleSourceLevel::Heuristic,
                version: env!("CARGO_PKG_VERSION").into(),
                vendor: None,
            },
        }
    }
}

impl ValidatorPlugin for ObservedVastRulePack {
    fn metadata(&self) -> &RulePackMetadata {
        &self.metadata
    }
    fn routing(&self) -> PluginRouting {
        PluginRouting::Indexed {
            hosts: index().keys().cloned().collect(),
            suffixes: vec![],
            json: false,
        }
    }
    fn supports(&self, request: &ValidationRequest) -> bool {
        self.supports_prepared(&PreparedArtifact::from_request(request))
    }
    fn supports_prepared(&self, prepared: &PreparedArtifact<'_>) -> bool {
        select(prepared).is_some()
    }
    fn supports_http(&self, _: &PreparedArtifact<'_>) -> bool {
        false
    }
    fn validate(&self, request: &ValidationRequest) -> ValidationReport {
        self.validate_prepared(&PreparedArtifact::from_request(request))
    }
    fn validate_prepared(&self, prepared: &PreparedArtifact<'_>) -> ValidationReport {
        let mut report = ValidationReport {
            plugin_id: OBSERVED_VAST_ID.into(),
            detected_vendor: None,
            violations: vec![],
        };
        let Some((profile, pattern)) = select(prepared) else {
            return report;
        };
        if let Some(tuple) = profile.tuple {
            validate_tuple(tuple, query(prepared), &mut report);
            return report;
        }
        let url = prepared.url().expect("matched VAST URL");
        for (i, (part, value)) in pattern.split('/').zip(url.path.split('/')).enumerate() {
            let valid = match part {
                ":uuid" => uuid(value),
                ":hex" => value.bytes().all(|c| c.is_ascii_hexdigit()),
                ":num" => decimal(value),
                ":token" => token(value),
                ":dotted" => value.split_once('.').is_some_and(|(_, payload)| {
                    payload
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
                }),
                _ => continue,
            };
            let templated = value.contains("macro") && !prepared.macro_spans().is_empty();
            if !valid && !templated {
                warn(
                    &mut report,
                    "path.format",
                    &format!("path[{i}]"),
                    "has an unexpected identifier format",
                );
            }
        }
        let params = prepared.params(ParamStyle::Query);
        let text = profile.text.iter().map(|key| (key, false));
        let numbers = profile
            .digits
            .iter()
            .chain(&profile.extra_digits)
            .map(|key| (key, true));
        for (key, numeric) in text.chain(numbers) {
            let mut values = params.iter().filter(|p| p.name == *key);
            let Some(first) = values.next() else { continue };
            if values.next().is_some() {
                warn(&mut report, "query.repeated", key, "usually appears once");
            }
            if first.value.trim().is_empty() {
                warn(&mut report, "query.empty", key, "is usually populated");
            } else if numeric
                && !decimal(&first.value)
                && detect_macro_spans(&first.value).is_empty()
            {
                warn(
                    &mut report,
                    "query.digits",
                    key,
                    "usually contains decimal digits",
                );
            }
        }
        report
    }
}
