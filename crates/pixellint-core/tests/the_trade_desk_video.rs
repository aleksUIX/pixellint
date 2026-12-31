use pixellint_core::{
    ArtifactKind, EndpointCoverageStatus, Engine, ExpansionState, RuleSourceLevel, Severity,
    ValidationOptions, ValidationRequest,
};

const PACK: &str = "vendor/the-trade-desk-video";
const SOURCE: &str = "https://gist.github.com/HenryCard/f4153639802807019acab76a70b21a32";

#[test]
fn error_callback_advice_keeps_template_provenance() {
    let engine = Engine::default();
    let url = "https://enduser.adsrvr.org/enduser/video/?ve=error&ast=&imp=opaque-id&crid=creative-example&vec=invalid";
    let capture = serde_json::json!({"url": url, "method": "GET", "headers": {}}).to_string();

    for (artifact_kind, artifact) in [
        (ArtifactKind::VastTracker, url),
        (ArtifactKind::NetworkRequest, capture.as_str()),
    ] {
        let report = engine
            .validate(
                &ValidationRequest {
                    artifact_kind,
                    artifact: artifact.to_owned(),
                    claimed_vendor: None,
                    expansion_state: ExpansionState::Unknown,
                },
                &ValidationOptions::default(),
            )
            .unwrap();

        assert_eq!(
            report.coverage().status,
            EndpointCoverageStatus::VendorChecked
        );
        assert_eq!(report.coverage().vendor_rulepacks, [PACK]);
        assert!(report.is_ok());
        let findings = &report
            .reports
            .iter()
            .find(|part| part.plugin_id == PACK)
            .unwrap()
            .violations;
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].code,
            "vendor.the-trade-desk-video.param.vec.invalid"
        );
        assert_eq!(findings[0].severity, Severity::Warning);
        assert_eq!(
            findings[0].source.level,
            RuleSourceLevel::EcosystemReference
        );
        assert_eq!(findings[0].source.reference.as_deref(), Some(SOURCE));
    }
}

#[test]
fn unrelated_routes_and_queries_keep_the_existing_coverage() {
    let engine = Engine::default();
    let cases = [
        "https://enduser.adsrvr.org/enduser/video/?debug=sample",
        "https://enduser.adsrvr.org/enduser/video?ve=error",
        "https://enduser.adsrvr.org/enduser/video/more?ve=error",
        "https://enduser.adsrvr.org/enduser/vast/?ve=error",
        "https://insight.adsrvr.org/enduser/video/?ve=error",
    ];

    for url in cases {
        let report = engine
            .validate(
                &ValidationRequest {
                    artifact_kind: ArtifactKind::VastTracker,
                    artifact: url.to_owned(),
                    claimed_vendor: None,
                    expansion_state: ExpansionState::Template,
                },
                &ValidationOptions::default(),
            )
            .unwrap();

        assert_eq!(
            report.coverage().status,
            EndpointCoverageStatus::RecognizedUncontracted
        );
        assert!(report.coverage().vendor_rulepacks.is_empty());
    }
}
