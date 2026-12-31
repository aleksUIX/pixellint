use pixellint_core::{
    ArtifactKind, Engine, ExpansionState, OBSERVED_VAST_ID, ObservedVastRulePack, RuleSourceLevel,
    Severity, ValidationOptions, ValidationRequest, ValidatorPlugin,
};
use serde_json::Value;
use std::collections::BTreeSet;

fn tracker(url: &str) -> ValidationRequest {
    ValidationRequest {
        artifact: url.into(),
        artifact_kind: ArtifactKind::VastTracker,
        expansion_state: ExpansionState::Unknown,
        claimed_vendor: None,
    }
}

fn strings(value: &Value) -> Vec<&str> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .map(|x| x.as_str().unwrap())
        .collect()
}

fn path(template: &str) -> String {
    template
        .replace(":uuid", "12345678-1234-4123-8123-123456789abc")
        .replace(":hex", "abcdef1234567890")
        .replace(":token", "syntheticToken")
        .replace(":num", "1234")
        .replace(":id", "start")
        .replace(":dotted", &format!("evt.{}", "a".repeat(80)))
}

#[test]
fn every_reviewed_route_checks_a_real_mutation_and_ignores_unrelated_inputs() {
    let pack = ObservedVastRulePack::default();
    let profiles: Vec<Value> =
        serde_json::from_str(include_str!("../rulepacks/observed-vast.json")).unwrap();
    let mut routes = BTreeSet::new();
    for row in &profiles {
        let keys = strings(&row["text"]);
        let digits = strings(&row["digits"]);
        let query = match row["tuple"].as_str() {
            Some("ft") => "1;2;3;4;5;6;start;sample;7".to_string(),
            Some("smart") => "1;2;three;four;5;extra;end".to_string(),
            Some("smart6") => "1;2;three;four;5;extra".to_string(),
            None => keys
                .iter()
                .chain(&digits)
                .map(|k| format!("{k}=23"))
                .collect::<Vec<_>>()
                .join("&"),
            _ => panic!("unreviewed tuple format"),
        };
        for host in strings(&row["hosts"]) {
            assert!(host.contains('.') && !host.contains('*') && !host.ends_with(".example.com"));
            for template in strings(&row["paths"]) {
                assert!(
                    routes.insert((host, template)),
                    "duplicate {host}{template}"
                );
                let base = format!("https://{host}{}", path(template));
                let clean = if query.is_empty() {
                    base.clone()
                } else {
                    format!("{base}?{query}")
                };
                let request = tracker(&clean);
                assert!(pack.supports(&request), "{clean}");
                assert!(pack.validate(&request).violations.is_empty(), "{clean}");
                assert!(!pack.supports(&tracker(&clean.replacen(
                    host,
                    &format!("{host}.example.test"),
                    1
                ))));
                for kind in [
                    ArtifactKind::NetworkRequest,
                    ArtifactKind::Url,
                    ArtifactKind::ServerPostback,
                    ArtifactKind::Unknown,
                ] {
                    assert!(!pack.supports(&ValidationRequest {
                        artifact_kind: kind,
                        ..request.clone()
                    }));
                }
                let check = |s: String, suffix: &str| {
                    let result = pack.validate(&tracker(&s));
                    assert!(
                        result
                            .violations
                            .iter()
                            .any(|v| v.code == format!("vendor.observed-vast.{suffix}")),
                        "{s}"
                    );
                    assert!(
                        result
                            .violations
                            .iter()
                            .all(|v| v.source.level == RuleSourceLevel::Heuristic
                                && v.severity == Severity::Warning)
                    );
                };
                if row["tuple"].is_string() {
                    check(format!("{clean};extra"), "tuple.length");
                } else if query.is_empty() {
                    let (from, to) = [
                        ("syntheticToken", "synthetic!Token"),
                        ("abcdef1234567890", "abcdef123456789g"),
                        ("12345678-", "z2345678-"),
                        ("1234", "123x"),
                        ("evt.a", "evt.!"),
                    ]
                    .into_iter()
                    .find(|(from, _)| base.contains(from))
                    .unwrap();
                    check(base.replacen(from, to, 1), "path.format");
                } else {
                    for key in keys.iter().chain(&digits) {
                        check(format!("{clean}&{key}=24"), "query.repeated");
                    }
                    let key = keys.first().or(digits.first()).unwrap();
                    check(
                        format!(
                            "{base}?{}",
                            query.replacen(&format!("{key}=23"), &format!("{key}="), 1)
                        ),
                        "query.empty",
                    );
                }
            }
        }
    }
    assert!(routes.len() >= 300);
}

#[test]
fn auto_selection_respects_stronger_rules_and_exclusions() {
    let mut engine = Engine::default();
    let req = tracker(
        "https://unified.adsafeprotected.com/pixel.png?a=one&advEntityId=12&pubEntityId=wrong",
    );
    let result = engine
        .validate(&req, &ValidationOptions::default())
        .unwrap();
    assert_eq!(result.coverage.vendor_rulepacks, [OBSERVED_VAST_ID]);
    let report = result
        .reports
        .iter()
        .find(|p| p.plugin_id == OBSERVED_VAST_ID)
        .unwrap();
    assert_eq!(report.detected_vendor.as_deref(), Some("ias"));
    assert_eq!(
        report.violations[0].code,
        "vendor.observed-vast.query.digits"
    );
    let excluded = ValidationOptions {
        except_rulepacks: vec![OBSERVED_VAST_ID.into()],
        ..Default::default()
    };
    assert!(
        engine
            .validate(&req, &excluded)
            .unwrap()
            .coverage
            .vendor_rulepacks
            .is_empty()
    );
    engine.register_manifest_json(r#"{"id":"custom/ias","display_name":"IAS override","source_level":"heuristic","description":"Synthetic test","match":{"hosts":["unified.adsafeprotected.com"],"paths":["/pixel.png"]},"params":[{"name":"a","requirement":"required"}]}"#).unwrap();
    let selected = engine.validate(&req, &Default::default()).unwrap();
    assert_eq!(selected.coverage.vendor_rulepacks, ["custom/ias"]);
    assert!(
        selected
            .reports
            .iter()
            .all(|p| p.plugin_id != OBSERVED_VAST_ID)
    );
}

#[test]
fn optional_decimal_fields_never_select_a_callback() {
    let pack = ObservedVastRulePack::default();
    for (route, key, markers) in [
        (
            "beacons.extremereach.io/duration",
            "companion_id",
            "cid=2&creative_id=1",
        ),
        (
            "stats.sxp.smartclip.net/count",
            "net",
            "type=start&iid=test",
        ),
        (
            "stats.sxp.smartclip.net/count",
            "plgid",
            "type=start&iid=test",
        ),
    ] {
        let base = format!("https://{route}?");
        let first = markers.split_once('&').unwrap().0;
        assert!(!pack.supports(&tracker(&format!("{base}{first}&{key}=bad"))));
        for value in ["0", "238", "[CACHEBUSTING]"] {
            let url = tracker(&format!("{base}{markers}&{key}={value}"));
            assert!(pack.supports(&url));
            assert!(pack.validate(&url).violations.is_empty());
        }
        for (tail, suffix) in [
            ("letter".to_string(), "digits"),
            (String::new(), "empty"),
            (format!("2&{key}=1"), "repeated"),
        ] {
            let url = tracker(&format!("{base}{markers}&{key}={tail}"));
            let report = pack.validate(&url);
            assert_eq!(report.violations.len(), 1);
            let v = &report.violations[0];
            assert_eq!(v.code, format!("vendor.observed-vast.query.{suffix}"));
            assert_eq!(v.source.level, RuleSourceLevel::Heuristic);
            assert_eq!(v.severity, Severity::Warning);
        }
    }
}
