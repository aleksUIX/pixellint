//! Golden corpus for every shipped rulepack.
//!
//! Each directory under `fixtures/` holds artifacts plus a `manifest.json` that
//! states exactly which rulepacks should run and which findings they should
//! emit. Adding a rule without adding a fixture leaves the rule unproven; the
//! `every_builtin_rulepack_has_a_fixture_directory` test catches the pack-level
//! version of that mistake.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use pixellint_core::{
    ArtifactKind, BUILTIN_VENDOR_MANIFESTS, CoreRulePack, Engine, ExpansionState, ManifestRulePack,
    PreparedArtifact, Severity, ValidationOptions, ValidationReport, ValidationRequest,
    ValidationSummary, ValidatorPlugin,
};
use serde::Deserialize;

// The additive text capture format carries the same strict request fields.
// Keep this selection oracle independent of the engine's shortlist and decoder.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CapturedTextForSelection {
    url: String,
    #[serde(rename = "method")]
    _method: String,
    #[serde(rename = "headers")]
    _headers: pixellint_core::HttpHeaders,
    body: Option<String>,
    capture: pixellint_core::HttpCaptureContext,
}

fn captured_text_url(raw: &str) -> Result<String, serde_json::Error> {
    use pixellint_core::HttpBodyAvailability::{Absent, Available};
    let capture: CapturedTextForSelection = serde_json::from_str(raw)?;
    let invalid_body = matches!(capture.capture.body, Some(Available)) && capture.body.is_none()
        || matches!(capture.capture.body, Some(Absent)) && capture.body.is_some();
    let mut names = BTreeSet::new();
    let invalid_headers = capture
        .capture
        .unavailable_headers
        .iter()
        .chain(&capture.capture.redacted_headers)
        .any(|name| {
            name.is_empty()
                || !name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&byte))
                || !names.insert(name.to_ascii_lowercase())
        });
    if invalid_body || invalid_headers {
        return Err(<serde_json::Error as serde::de::Error>::custom(
            "invalid capture availability",
        ));
    }
    Ok(capture.url)
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FixtureCase {
    id: String,
    kind: String,
    fixture: String,
    #[serde(default)]
    reference_time: Option<i64>,
    #[serde(default)]
    expansion_state: Option<String>,
    #[serde(default)]
    claimed_vendor: Option<String>,
    /// Rulepacks to force on for this case, as `--rulepack` does.
    #[serde(default)]
    rulepacks: Vec<String>,
    /// Rulepacks to skip for this case, as `--except` does.
    #[serde(default)]
    except_rulepacks: Vec<String>,
    /// Rulepacks expected to produce a report, in engine order. Omit to accept
    /// whatever the engine selects.
    #[serde(default)]
    expected_plugins: Option<Vec<String>>,
    expected_ok: bool,
    expected_errors: usize,
    expected_warnings: usize,
    expected_infos: usize,
    expected_codes: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ViolationCounts {
    errors: usize,
    warnings: usize,
    infos: usize,
}

#[test]
fn golden_corpus_matches_expected_findings() {
    let engine = Engine::default();
    let mut checked = 0;

    for directory in fixture_directories() {
        let manifest_path = directory.join("manifest.json");
        let manifest = fs::read_to_string(&manifest_path)
            .unwrap_or_else(|error| panic!("read {}: {error}", manifest_path.display()));
        let cases: Vec<FixtureCase> = serde_json::from_str(&manifest)
            .unwrap_or_else(|error| panic!("parse {}: {error}", manifest_path.display()));

        assert!(
            !cases.is_empty(),
            "fixture directory {} has no cases",
            directory.display()
        );

        for case in cases {
            let label = format!("{}/{}", directory_name(&directory), case.id);
            let artifact_path = directory.join(&case.fixture);
            let artifact = fs::read_to_string(&artifact_path).unwrap_or_else(|error| {
                panic!("read fixture {}: {error}", artifact_path.display())
            });

            let request = ValidationRequest {
                artifact_kind: parse_artifact_kind(&case.kind),
                artifact,
                claimed_vendor: case.claimed_vendor.clone(),
                expansion_state: parse_expansion_state(case.expansion_state.as_deref()),
            };

            let options = ValidationOptions {
                only_rulepacks: case.rulepacks.clone(),
                except_rulepacks: case.except_rulepacks.clone(),
            };

            let summary = case
                .reference_time
                .map_or_else(
                    || engine.validate(&request, &options),
                    |time| engine.validate_at(&request, &options, time),
                )
                .unwrap_or_else(|error| panic!("validate fixture {label}: {error}"));

            if let Some(expected_plugins) = &case.expected_plugins {
                let actual: Vec<&str> = summary
                    .reports
                    .iter()
                    .map(|report| report.plugin_id.as_str())
                    .collect();
                assert_eq!(&actual, expected_plugins, "fixture {label} rulepack set");
            }

            let counts = violation_counts(&summary);
            assert_eq!(summary.is_ok(), case.expected_ok, "fixture {label} ok");
            assert_eq!(
                counts.errors, case.expected_errors,
                "fixture {label} errors"
            );
            assert_eq!(
                counts.warnings, case.expected_warnings,
                "fixture {label} warnings"
            );
            assert_eq!(counts.infos, case.expected_infos, "fixture {label} infos");
            assert_eq!(
                violation_codes(&summary),
                case.expected_codes,
                "fixture {label} codes"
            );

            checked += 1;
        }
    }

    assert!(checked > 0, "no fixtures were checked");
}

#[test]
fn auto_mode_matches_independent_plugin_supports_and_reports() {
    let engine = Engine::default();
    let core = CoreRulePack::default();
    let observed = pixellint_core::ObservedVastRulePack::default();
    let mut packs: Vec<(&str, ManifestRulePack)> = BUILTIN_VENDOR_MANIFESTS
        .iter()
        .map(|(id, json)| {
            (
                *id,
                ManifestRulePack::from_json(json)
                    .unwrap_or_else(|error| panic!("compile `{id}` for selection lock: {error}")),
            )
        })
        .collect();
    packs.sort_by_key(|(id, _)| *id);

    let mut checked = 0;

    for directory in fixture_directories() {
        let manifest_path = directory.join("manifest.json");
        let manifest = fs::read_to_string(&manifest_path)
            .unwrap_or_else(|error| panic!("read {}: {error}", manifest_path.display()));
        let cases: Vec<FixtureCase> = serde_json::from_str(&manifest)
            .unwrap_or_else(|error| panic!("parse {}: {error}", manifest_path.display()));

        for case in cases {
            if !case.rulepacks.is_empty() {
                continue;
            }

            let label = format!("{}/{}", directory_name(&directory), case.id);
            let artifact_path = directory.join(&case.fixture);
            let artifact = fs::read_to_string(&artifact_path).unwrap_or_else(|error| {
                panic!("read fixture {}: {error}", artifact_path.display())
            });

            let request = ValidationRequest {
                artifact_kind: parse_artifact_kind(&case.kind),
                artifact,
                claimed_vendor: case.claimed_vendor.clone(),
                expansion_state: parse_expansion_state(case.expansion_state.as_deref()),
            };

            let excluded: BTreeSet<&str> =
                case.except_rulepacks.iter().map(String::as_str).collect();
            let reference_time = case.reference_time.unwrap_or_else(|| {
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs() as i64
            });
            if request.artifact_kind == ArtifactKind::NetworkRequest
                && request.artifact.trim_start().starts_with('{')
            {
                // Complete captures route by their URL. Inspect every pack
                // independently, bypassing the engine's shortlist. Exact
                // transport/body findings have separate golden/source oracles.
                let options = ValidationOptions {
                    only_rulepacks: Vec::new(),
                    except_rulepacks: case.except_rulepacks.clone(),
                };
                let summary = engine
                    .validate_at(&request, &options, reference_time)
                    .unwrap();
                let actual: Vec<_> = summary
                    .reports
                    .iter()
                    .filter(|report| report.plugin_id != pixellint_core::DIRECTORY_ID)
                    .map(|report| report.plugin_id.as_str())
                    .collect();
                let capture_url =
                    serde_json::from_str::<pixellint_core::HttpRequest>(&request.artifact)
                        .map(|capture| capture.url)
                        .or_else(|_| {
                            serde_json::from_str::<pixellint_core::BinaryHttpRequest>(
                                &request.artifact,
                            )
                            .map(|capture| capture.url)
                        })
                        .or_else(|_| captured_text_url(&request.artifact));
                if let Ok(capture_url) = capture_url {
                    let url_request = ValidationRequest {
                        artifact_kind: ArtifactKind::Url,
                        artifact: capture_url,
                        claimed_vendor: request.claimed_vendor.clone(),
                        expansion_state: request.expansion_state,
                    };
                    let url = PreparedArtifact::from_request_at(&url_request, reference_time);
                    let mut expected = Vec::new();
                    if !excluded.contains("core") {
                        expected.push("core");
                    }
                    expected.extend(
                        packs
                            .iter()
                            .filter(|(id, pack)| !excluded.contains(id) && pack.supports_http(&url))
                            .map(|(id, _)| *id),
                    );
                    assert_eq!(
                        actual, expected,
                        "fixture {label} complete-request selection"
                    );
                } else {
                    assert_eq!(
                        actual,
                        ["core"],
                        "fixture {label} malformed capture input invariant"
                    );
                }
                checked += 1;
                continue;
            }
            let mut prepared = PreparedArtifact::from_request_at(&request, reference_time);
            for (id, pack) in &packs {
                if !excluded.contains(id) && pack.supports_prepared(&prepared) {
                    pack.prepare_vendor_context(&mut prepared);
                }
            }
            let client_fragment = packs.iter().any(|(id, pack)| {
                !excluded.contains(id) && pack.accepts_client_fragment(&prepared)
            });

            let mut expected = Vec::new();
            if !excluded.contains("core") && core.supports(&request) {
                let mut core_report = core.validate_prepared(&prepared);
                // Core alone has no destination context. A matching manifest
                // can establish a browser configuration fragment's purpose.
                if client_fragment {
                    core_report
                        .violations
                        .retain(|violation| violation.code != "core.url.fragment_ignored");
                }
                expected.push(core_report);
            }
            for (id, pack) in &packs {
                if excluded.contains(id) {
                    continue;
                }
                if pack.supports(&request) {
                    expected.push(pack.validate_prepared(&prepared));
                }
            }

            if !excluded.contains(pixellint_core::OBSERVED_VAST_ID)
                && expected.iter().all(|report| report.plugin_id == "core")
                && observed.supports(&request)
            {
                let mut report = observed.validate(&request);
                let url = url::Url::parse(&request.artifact).unwrap();
                report.detected_vendor = url
                    .host_str()
                    .and_then(|host| engine.directory().lookup_endpoint(host, url.path()))
                    .map(|e| e.vendor.clone());
                expected.push(report);
            }
            let options = ValidationOptions {
                only_rulepacks: Vec::new(),
                except_rulepacks: case.except_rulepacks.clone(),
            };
            let summary = engine
                .validate_at(&request, &options, reference_time)
                .unwrap_or_else(|error| panic!("validate fixture {label}: {error}"));

            let actual: Vec<&ValidationReport> = summary
                .reports
                .iter()
                .filter(|report| report.plugin_id != pixellint_core::DIRECTORY_ID)
                .collect();

            let actual_ids: Vec<&str> = actual
                .iter()
                .map(|report| report.plugin_id.as_str())
                .collect();
            let expected_ids: Vec<&str> = expected
                .iter()
                .map(|report| report.plugin_id.as_str())
                .collect();
            assert_eq!(
                actual_ids, expected_ids,
                "fixture {label} auto-selected rulepacks"
            );

            for (actual_report, expected_report) in actual.iter().zip(expected.iter()) {
                assert_eq!(
                    *actual_report, expected_report,
                    "fixture {label} report `{}`",
                    expected_report.plugin_id
                );
            }

            checked += 1;
        }
    }

    assert!(
        checked > 100,
        "selection lock walked too few auto-mode fixtures: {checked}"
    );
}

#[test]
fn every_builtin_rulepack_compiles_with_a_matching_id() {
    for (id, json) in BUILTIN_VENDOR_MANIFESTS {
        let pack = ManifestRulePack::from_json(json)
            .unwrap_or_else(|error| panic!("built-in rulepack `{id}` failed to compile: {error}"));
        assert_eq!(
            &pack.metadata().id,
            id,
            "built-in rulepack id does not match its registration entry"
        );
        assert!(
            pack.vendor().is_some(),
            "built-in rulepack `{id}` should name its vendor"
        );
        assert!(
            pack.docs().is_some(),
            "built-in rulepack `{id}` should cite documentation"
        );
    }
}

#[test]
fn every_builtin_rulepack_has_a_fixture_directory() {
    let directories: BTreeSet<String> = fixture_directories()
        .iter()
        .map(|directory| directory_name(directory))
        .collect();

    for (id, _) in BUILTIN_VENDOR_MANIFESTS {
        let expected = id.replace('/', "-");
        assert!(
            directories.contains(&expected),
            "rulepack `{id}` has no fixtures at fixtures/{expected}"
        );
    }
}

#[test]
fn default_engine_registers_core_and_every_builtin_pack() {
    let ids: Vec<String> = Engine::default()
        .list_rulepacks()
        .into_iter()
        .map(|metadata| metadata.id)
        .collect();

    assert!(ids.contains(&"core".to_string()));
    for (id, _) in BUILTIN_VENDOR_MANIFESTS {
        assert!(ids.contains(&(*id).to_string()), "`{id}` is not registered");
    }
    assert!(ids.iter().any(|id| id == pixellint_core::OBSERVED_VAST_ID));
    assert_eq!(ids.len(), BUILTIN_VENDOR_MANIFESTS.len() + 2);
}

fn fixture_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

fn fixture_directories() -> Vec<PathBuf> {
    let mut directories: Vec<PathBuf> = fs::read_dir(fixture_root())
        .expect("read fixtures directory")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.join("manifest.json").is_file())
        .collect();

    directories.sort();
    directories
}

fn directory_name(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .expect("fixture directory name")
        .to_string()
}

fn parse_expansion_state(value: Option<&str>) -> ExpansionState {
    match value.unwrap_or("unknown") {
        "unknown" => ExpansionState::Unknown,
        "template" => ExpansionState::Template,
        "fired" => ExpansionState::Fired,
        other => panic!("unknown expansion state in fixture manifest: {other}"),
    }
}

fn parse_artifact_kind(value: &str) -> ArtifactKind {
    match value {
        "url" => ArtifactKind::Url,
        "html" => ArtifactKind::HtmlSnippet,
        "js" => ArtifactKind::JavaScriptSnippet,
        "gtm" => ArtifactKind::GtmTemplate,
        "request" => ArtifactKind::NetworkRequest,
        "vast" => ArtifactKind::VastTracker,
        "postback" => ArtifactKind::ServerPostback,
        "json" => ArtifactKind::JsonPayload,
        "unknown" => ArtifactKind::Unknown,
        other => panic!("unknown artifact kind in fixture manifest: {other}"),
    }
}

fn violation_codes(summary: &ValidationSummary) -> Vec<String> {
    summary
        .reports
        .iter()
        .flat_map(|report| report.violations.iter())
        .map(|violation| violation.code.clone())
        .collect()
}

fn violation_counts(summary: &ValidationSummary) -> ViolationCounts {
    let mut counts = ViolationCounts {
        errors: 0,
        warnings: 0,
        infos: 0,
    };

    for violation in summary
        .reports
        .iter()
        .flat_map(|report| report.violations.iter())
    {
        match violation.severity {
            Severity::Error => counts.errors += 1,
            Severity::Warning => counts.warnings += 1,
            Severity::Info => counts.infos += 1,
        }
    }

    counts
}
