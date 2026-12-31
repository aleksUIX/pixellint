use pixellint_core::{ArtifactKind, Engine, ExpansionState, ValidationOptions, ValidationRequest};

#[test]
fn callback_selection_respects_route_and_input_boundaries() {
    use ArtifactKind::{NetworkRequest, Url, VastTracker};
    let engine = Engine::default();
    let check = |kind: ArtifactKind, url: &str| {
        let artifact = if kind == NetworkRequest {
            serde_json::json!({"method":"GET","url":url,"headers":{}}).to_string()
        } else {
            url.to_owned()
        };
        engine
            .validate(
                &ValidationRequest {
                    artifact_kind: kind,
                    artifact,
                    claimed_vendor: None,
                    expansion_state: ExpansionState::Unknown,
                },
                &ValidationOptions::default(),
            )
            .unwrap()
    };

    for (pack, url) in [
        (
            "vendor/rtbhouse-impression",
            "https://ams.creativecdn.com/ad/imp-tags?other=one",
        ),
        (
            "vendor/rtbhouse-impression",
            "https://ams.creativecdn.com/ad/imp-tags/extra?tk=",
        ),
        (
            "vendor/rtbhouse-impression",
            "https://ams.creativecdn.com.example.test/ad/imp-tags?tk=",
        ),
        (
            "vendor/google-ads-pcs-view",
            "https://pagead2.googlesyndication.com/pcs/view?xai=one&sig=two",
        ),
        (
            "vendor/google-ads-pcs-view",
            "https://googleads4.g.doubleclick.net/pcs/view?xai=one&sai=two&urlfix=1",
        ),
        (
            "vendor/google-ads-interaction",
            "https://googleads.g.doubleclick.net/pagead/live/interaction/?ai=a&sigh=b",
        ),
        (
            "vendor/google-ads-interaction",
            "https://googleads.g.doubleclick.net/pagead/interaction/?label=test",
        ),
    ] {
        for kind in [Url, VastTracker, NetworkRequest] {
            let summary = check(kind, url);
            assert!(
                summary.reports.iter().all(|r| r.plugin_id != pack),
                "{kind:?} {url}"
            );
        }
    }

    let escaped = "https://2356e.v.fwmrm.net/ad/l/1?s=sample&amp;cn=start&amp;et=video";
    for kind in [Url, NetworkRequest] {
        assert!(
            check(kind, escaped)
                .reports
                .iter()
                .all(|r| r.plugin_id != "vendor/freewheel-vast-escaped-callback")
        );
    }
    let warning = check(VastTracker, escaped);
    assert_eq!(
        warning.coverage().vendor_rulepacks,
        ["vendor/freewheel-vast-escaped-callback"]
    );
    assert_eq!(
        warning
            .reports
            .iter()
            .map(|r| r.violations.len())
            .sum::<usize>(),
        2
    );
    let clean = check(VastTracker, &escaped.replace("&amp;", "&"));
    assert_eq!(
        clean.coverage().vendor_rulepacks,
        ["vendor/freewheel-callback"]
    );
    assert!(clean.reports.iter().all(|r| r.violations.is_empty()));
}
