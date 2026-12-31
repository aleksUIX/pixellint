use pixellint_core::{ArtifactKind, Engine, ExpansionState, ValidationOptions, ValidationRequest};

#[test]
fn measurement_routes_require_their_own_markers() {
    use ArtifactKind::{NetworkRequest, Url, VastTracker};
    let engine = Engine::default();
    for (slug, url, selected) in [
        (
            "cm360-vast-event",
            "https://ade.googlesyndication.com/ddm/activity_ext/dc_pubid=2;dc_exteid=3",
            false,
        ),
        (
            "cm360-vast-event",
            "https://ade.googlesyndication.com/ddm/activity-preview/dc_oe=event",
            false,
        ),
        (
            "cm360-vast-event",
            "https://ade.googlesyndication.com/other/ddm/activity/dc_oe=event",
            false,
        ),
        (
            "cm360-vast-event",
            "https://ade.googlesyndication.com/ddm/activity/dc_oe=event",
            true,
        ),
        (
            "podscribe-publisher-pixel",
            "https://verifi.podscribe.com/pxl?plt=prx",
            false,
        ),
        (
            "podscribe-prx-impression",
            "https://verifi.podscribe.com/pxl?plt=prx",
            true,
        ),
        (
            "podscribe-publisher-pixel",
            "https://verifi.podscribe.com/pxl?v=2&pid=episode",
            false,
        ),
        (
            "podscribe-publisher-pixel",
            "https://verifi.podscribe.com/pxl?v=1&plt=art19",
            false,
        ),
        (
            "pubmatic-video-track",
            "https://st.pubmatic.com/track?operId=7&vadsId=-1&impid=sample",
            false,
        ),
        (
            "pubmatic-vpaid-error",
            "https://st.pubmatic.com/track?operId=7&vadsId=-1&impid=sample",
            true,
        ),
        (
            "pubmatic-display-tracker",
            "https://st.pubmatic.com/AdServer/AdDisplayTrackerServlet?impid=sample",
            false,
        ),
        (
            "extreme-reach-duration",
            "https://beacons.extremereach.io/cp-imp?session_id=s&percent=25",
            false,
        ),
        (
            "extreme-reach-error",
            "https://beacons.extremereach.io/error?subid2=abc",
            false,
        ),
        (
            "edo-tugboat",
            "https://lighthouse.edoinc.com.example.test/tugboat.gif?creative_id=",
            false,
        ),
        (
            "edo-tugboat",
            "https://lighthouse.edoinc.com/tugboat.gif?id=1&v=1",
            false,
        ),
        (
            "krux-ad-impression",
            "https://beacon.krxd.net/event.gif?confid=demo",
            false,
        ),
    ] {
        let pack = format!("vendor/{slug}");
        for kind in [Url, VastTracker, NetworkRequest] {
            let artifact = if kind == NetworkRequest {
                serde_json::json!({"method":"GET","url":url,"headers":{}}).to_string()
            } else {
                url.to_owned()
            };
            let summary = engine
                .validate(
                    &ValidationRequest {
                        artifact_kind: kind,
                        artifact,
                        claimed_vendor: None,
                        expansion_state: ExpansionState::Unknown,
                    },
                    &ValidationOptions::default(),
                )
                .unwrap();
            assert_eq!(
                summary.reports.iter().any(|r| r.plugin_id == pack),
                selected,
                "{kind:?} {url} {slug}"
            );
        }
    }
}
