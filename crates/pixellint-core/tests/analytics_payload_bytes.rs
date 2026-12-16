//! Generate byte boundaries locally so no multi-megabyte samples need to ship.
use std::sync::LazyLock;

use base64::Engine as _;
use pixellint_core::{
    ArtifactKind, Engine, ExpansionState, Severity, ValidationOptions, ValidationRequest, Violation,
};
use serde_json::json;

static ENGINE: LazyLock<Engine> = LazyLock::new(Engine::default);
const TRACK: &str =
    r#"{"event":"café","properties":{"token":"local","distinct_id":"user","$insert_id":"event"}}"#;
const IMPORT: &str = r#"{"event":"café","properties":{"time":1618716477,"distinct_id":"user","$insert_id":"event"}}"#;

fn validate(pack: &str, kind: ArtifactKind, artifact: &str) -> Vec<Violation> {
    ENGINE
        .validate_at(
            &ValidationRequest {
                artifact_kind: kind,
                artifact: artifact.into(),
                claimed_vendor: None,
                expansion_state: ExpansionState::Fired,
            },
            &ValidationOptions {
                only_rulepacks: vec![format!("vendor/{pack}")],
                except_rulepacks: vec![],
            },
            1_791_600_000,
        )
        .unwrap()
        .reports
        .into_iter()
        .flat_map(|report| report.violations)
        .collect()
}

fn padded(object: &str, bytes: usize) -> String {
    // Internal spaces disappear on reserialization. The multibyte é makes
    // character counting fail at the one-byte boundary.
    format!("{{{}{}", " ".repeat(bytes - object.len()), &object[1..])
}

fn check(findings: &[Violation], code: &str, severity: Severity) {
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].code, code);
    assert_eq!(findings[0].severity, severity);
}

#[test]
fn tracking_calls_have_independent_single_member_and_envelope_limits() {
    for (pack, limit, call) in [
        (
            "segment",
            512_000,
            r#"{"type":"track","event":"café","userId":"user"}"#,
        ),
        (
            "rudderstack",
            4_194_304,
            r#"{"type":"track","event":"café","userId":"user","context":{"library":{"name":"http"}}}"#,
        ),
    ] {
        let run = |text: &str| validate(pack, ArtifactKind::JsonPayload, text);
        let at = padded(call, 32_768);
        let over = padded(call, 32_769);
        assert!(run(&at).is_empty());
        check(
            &run(&over),
            &format!("vendor.{pack}.body.call_size"),
            Severity::Warning,
        );

        let batch = format!(r#"{{"batch":[{at},{over},{at},{over}]}}"#);
        let findings = run(&batch);
        assert_eq!(findings.len(), 2, "{findings:?}");
        for (finding, index) in findings.iter().zip([1, 3]) {
            assert_eq!(finding.code, format!("vendor.{pack}.body.event_size"));
            assert_eq!(finding.severity, Severity::Warning);
            assert_eq!(finding.field, Some(format!("body.batch[{index}]")));
            let target = &finding.targets[0];
            assert_eq!(&batch[target.start..target.end], over);
        }

        let envelope = padded(&format!(r#"{{"batch":[{at},{at}]}}"#), limit);
        assert!(run(&envelope).is_empty());
        check(
            &run(&format!("{envelope}\n")),
            &format!("vendor.{pack}.body.batch_size"),
            Severity::Warning,
        );

        let malformed = run(&padded(r#"{"batch":null}"#, 33_000));
        assert!(malformed.iter().any(|v| v.code.ends_with(".batch.invalid")));
        assert!(!malformed.iter().any(|v| v.code.ends_with("_size")));
    }
}

#[test]
fn mixpanel_event_limit_is_exclusive_and_counts_each_uncompressed_object() {
    for (pack, event) in [("mixpanel", TRACK), ("mixpanel-import", IMPORT)] {
        let at = padded(event, 1_048_575);
        let over = padded(event, 1_048_576);
        let batch = format!("[{at},{over}]");
        let findings = validate(pack, ArtifactKind::JsonPayload, &batch);
        check(
            &findings,
            &format!("vendor.{pack}.body.event_size"),
            Severity::Warning,
        );
        assert_eq!(findings[0].field.as_deref(), Some("body.[1]"));
        let target = &findings[0].targets[0];
        assert_eq!(&batch[target.start..target.end], over);
    }
}

#[test]
fn mixpanel_request_bytes_include_whitespace_outside_events() {
    for (pack, event, severity) in [
        ("mixpanel", TRACK, Severity::Warning),
        ("mixpanel-import", IMPORT, Severity::Error),
    ] {
        let run = |text: &str| validate(pack, ArtifactKind::JsonPayload, text);
        let mut batch = format!("[{event}{}]", " ".repeat(10_485_760 - 2 - event.len()));
        assert!(run(&batch).is_empty());
        batch.push('\n');
        check(
            &run(&batch),
            &format!("vendor.{pack}.body.request_size"),
            severity,
        );
    }
}

#[test]
fn import_ndjson_preserves_event_bytes_and_skips_blank_lines() {
    let body = format!(
        "{}\r\n\r\n{}\n",
        padded(IMPORT, 1_048_575),
        padded(IMPORT, 1_048_576)
    );
    let capture = json!({
        "url":"https://api.mixpanel.com/import?strict=1", "method":"POST",
        "headers":{"Content-Type":"application/x-ndjson","Authorization":"Basic bG9jYWw6"},
        "body":body,
    });
    let findings = validate(
        "mixpanel-import",
        ArtifactKind::NetworkRequest,
        &capture.to_string(),
    );
    check(
        &findings,
        "vendor.mixpanel-import.body.event_size",
        Severity::Warning,
    );
    assert_eq!(findings[0].field.as_deref(), Some("body.[1]"));
    assert!(findings[0].targets.is_empty());
}

#[test]
fn track_sdk_counts_json_after_decoding_the_form_and_base64() {
    for (bytes, oversized) in [(1_048_575, false), (1_048_576, true)] {
        let event = padded(TRACK, bytes);
        for data in [
            event.clone(),
            base64::engine::general_purpose::STANDARD.encode(&event),
        ] {
            let body = url::form_urlencoded::Serializer::new(String::new())
                .append_pair("data", &data)
                .finish();
            let capture = json!({
                "url":"https://api-js.mixpanel.com/track", "method":"POST",
                "headers":{"Content-Type":"text/plain;charset=UTF-8"}, "body":body
            });
            let findings = validate(
                "mixpanel",
                ArtifactKind::NetworkRequest,
                &capture.to_string(),
            );
            if oversized {
                check(
                    &findings,
                    "vendor.mixpanel.body.event_size",
                    Severity::Warning,
                );
            } else {
                assert!(findings.is_empty(), "{findings:?}");
            }
        }
    }
}

#[test]
fn segment_checks_uncompressed_http_bytes_and_retains_other_findings() {
    use flate2::{Compression, write::GzEncoder};
    use std::io::Write;

    let event = padded(r#"{"type":"track","userId":"user","event":""}"#, 32_769);
    let batch = padded(&format!(r#"{{"batch":[{event}]}}"#), 512_001);
    let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(batch.as_bytes()).unwrap();
    let wire = encoder.finish().unwrap();
    assert!(wire.len() < 32_768);
    let capture = json!({
        "url":"https://api.segment.io/v1/batch", "method":"POST",
        "headers":{"Content-Type":"application/json","Authorization":"Basic bG9jYWw6","Content-Encoding":"gzip"},
        "body_base64":base64::engine::general_purpose::STANDARD.encode(wire),
    });
    let findings = validate(
        "segment",
        ArtifactKind::NetworkRequest,
        &capture.to_string(),
    );
    let mut codes: Vec<_> = findings.iter().map(|v| v.code.as_str()).collect();
    codes.sort_unstable();
    assert_eq!(
        codes,
        [
            "vendor.segment.body.batch_size",
            "vendor.segment.body.event.empty",
            "vendor.segment.body.event_size",
        ]
    );
    assert!(findings.iter().all(|v| v.targets.is_empty()));
}
