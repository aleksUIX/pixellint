"""Build the Pixellint vendor endpoint directory, keeping only hosts that resolve.

The directory makes one claim per entry: this host belongs to this vendor. It
carries no parameter contracts, so nothing here is invented rule text. Hosts
that do not resolve are dropped rather than shipped on faith.
"""

import json
import pathlib
import socket
from concurrent.futures import ThreadPoolExecutor

# vendor slug -> (display name, category, [hosts], rulepack or None)
VENDORS = {
    'tealium': ('Tealium', 'analytics', ['collect.tealiumiq.com'], 'vendor/tealium-collect'),
    'mparticle': ('mParticle', 'analytics', ['s2s.mparticle.com', 's2s.us1.mparticle.com', 's2s.us2.mparticle.com', 's2s.eu1.mparticle.com', 's2s.au1.mparticle.com'], 'vendor/mparticle-events'),
    'customerio': ('Customer.io', 'analytics', ['track.customer.io', 'track-eu.customer.io'], 'vendor/customerio-track'),
    'teads': ('Teads', 'measurement', ['ca.teads.tv'], 'vendor/teads-conversions-api'),
    "celtra": ("Celtra", "video", ["celtra.com"], "vendor/celtra-json"),
    "exoclick": ("ExoClick", "video", ["s.magsrv.com"], "vendor/exoclick-vast"),
    "mobkoi": ("Mobkoi", "measurement", ["events.mobkoi.com"], "vendor/mobkoi-engagement"),
    "artsai": ("Artsai", "measurement", ["arttrk.com", "data.adxcel-ec2.com"], "vendor/artsai-impression"),
    "extremereach": ("Extreme Reach", "video", ["extremereach.io"], "vendor/extreme-reach-cp-imp"),
    # Public pixel and cookie-matching sources bind these exact host roots.
    "cint-lucid": ("Cint / Lucid", "measurement", ["tracker.samplicio.us"], "vendor/cint-lucid-pixel"),
    "dynata": ("Dynata", "measurement", ["tag.researchnow.com"], "vendor/dynata-pixel"),
    "pixalate": ("Pixalate", "measurement", ["adrta.com"], "vendor/pixalate-analytics"),
    "videoamp": ("VideoAmp", "measurement", ["b.videoamp.com"], "vendor/videoamp-impression"),
    "mediascope": ("Mediascope", "measurement", ["www.tns-counter.ru"], "vendor/mediascope-counter"),
    "kadam": ("Kadam", "identity", ["d.uuidksinc.net", "s.uuidksinc.net"], "vendor/kadam-cookie-sync"),
    # Official event-forwarding and pixel templates bind these exact host roots.
    "remerge": ("Remerge", "mobile", ["remerge.events"], "vendor/remerge-event"),
    "hybrid": ("Hybrid Adtech", "programmatic", ["dss.hybrid.ai"], "vendor/hybrid-dss-pixel"),
    "adnami": ("Adnami", "video", ["functions.adnami.io"], "vendor/adnami-tracker"),
    "amplified": ("Amplified", "video", ["pixel.amplified.co"], "vendor/amplified"),
    "adcanvas": ("AdCanvas", "video", ["adcanvas.com"], "vendor/adcanvas-csc"),
    "xpln": ("XPLN", "video", ["xpln.tech"], "vendor/xpln-video"),
    # Social and platform pixels
    "meta": ("Meta", "social", ["connect.facebook.net", "www.facebook.com", "graph.facebook.com", "business.facebook.com"], "vendor/meta"),
    "tiktok": ("TikTok", "social", ["analytics.tiktok.com", "analytics.us.tiktok.com", "business-api.tiktok.com"], "vendor/tiktok"),
    "snapchat": ("Snapchat", "social", ["tr.snapchat.com", "sc-static.net", "tr6.snapchat.com"], "vendor/snapchat"),
    "pinterest": ("Pinterest", "social", ["ct.pinterest.com", "s.pinimg.com", "api.pinterest.com"], "vendor/pinterest"),
    "linkedin": ("LinkedIn", "social", ["px.ads.linkedin.com", "snap.licdn.com"], "vendor/linkedin"),
    "reddit": ("Reddit", "social", ["alb.reddit.com", "www.redditstatic.com", "pixel-config.reddit.com", "conversions-api.reddit.com", "ads-api.reddit.com"], "vendor/reddit"),
    "x": ("X (Twitter)", "social", ["analytics.twitter.com", "static.ads-twitter.com", "ads-api.twitter.com", "ads-api.x.com", "t.co"], "vendor/x-conversions-api"),
    "quora": ("Quora", "social", ["a.quora.com", "q.quora.com", "api.quora.com"], "vendor/quora-conversions-api"),
    "nextdoor": ("Nextdoor", "social", ["ads.nextdoor.com"], None),
    "kwai": ("Kwai", "social", ["s1.kwai.net"], "vendor/kwai"),

    # Search and large ad platforms
    "google": ("Google", "search", [
        "www.googletagmanager.com", "www.google-analytics.com", "analytics.google.com",
        "region1.google-analytics.com", "www.googleadservices.com",
        "googleads.g.doubleclick.net", "ad.doubleclick.net", "fls.doubleclick.net",
        "stats.g.doubleclick.net", "cm.g.doubleclick.net",
        "pagead2.googlesyndication.com", "www.googletagservices.com",
        "www.google.com", "adservice.google.com",
    ], "vendor/google-tag-manager"),
    "microsoft": ("Microsoft Advertising", "search", ["bat.bing.com", "bat.bing.net", "c.clarity.ms", "www.clarity.ms"], "vendor/microsoft-uet"),
    "yahoo": ("Yahoo", "search", ["sp.analytics.yahoo.com", "s.yimg.com", "ads.yahoo.com", "batch.datax.yahoo.com"], "vendor/yahoo-dot"),
    "yandex": ("Yandex", "search", ["mc.yandex.ru", "mc.yandex.com", "an.yandex.ru"], None),
    "yandex-adfox": ("Yandex Adfox", "video", ["yandex.ru"], None),
    "baidu": ("Baidu", "search", ["hm.baidu.com", "cpro.baidustatic.com"], "vendor/baidu"),
    "naver": ("Naver", "search", ["wcs.naver.net", "wcs.naver.com"], "vendor/naver-wcs-query"),

    # Exact pixel hosts attributed in the 2026-10-09 tester findings.
    "adxspace": ("Adxspace", "video", ["00px.net"], "vendor/adxspace-pixel"),
    "stredeo": ("Stredeo", "video", ["t.stredeo.com"], None),
    "beeswax": ("Beeswax", "programmatic", ["cnv.event.prod.bidr.io", "segment.prod.bidr.io", "us-east-1.event.prod.bidr.io"], "vendor/beeswax-conversion"),
    "aarki": ("Aarki", "mobile", ["rm.aarki.net"], None),
    "adwrap": ("AdWrap", "video", ["track.adwrap.io"], None),
    "krushmedia": ("Krush Media", "video", ["ads106.krushmedia.com", "ads133.krushmedia.com", "ads161.krushmedia.com"], None),
    "adtelligent": ("Adtelligent", "programmatic", ["ads55.adtelligent.com", "ads228.adtelligent.com", "ads283.adtelligent.com"], None),
    "smadex": ("Smadex", "mobile", ["br-trk.smadex.com", "cr-err.smadex.com", "ec-ed.smadex.com", "geo-tracker.smadex.com", "pixel-ed.smadex.com", "va-trk.smadex.com"], None),
    "sovrn": ("Sovrn", "programmatic", ["n.adv.lijit.com"], None),
    # Exact DISQO tracker attribution in official Roku and Edmunds partner lists.
    "disqo": ("DISQO", "measurement", ["track.activemetering.com"], None),
    "adctv": ("ADCTV", "video", ["track.adctv.com"], "vendor/adctv-tracker"),
    "kimberlite": ("Kimberlite", "programmatic", ["kimberlite.io"], None),
    "rtbhouse": ("RTB House", "programmatic", ["ams.creativecdn.com", "us.creativecdn.com", "asia.creativecdn.com"], "vendor/rtbhouse-gtm-tags"),

    # Gamesight publishes the gsght.com impression tracker template.
    "gamesight": ("Gamesight", "measurement", ["gsght.com"], "vendor/gamesight-impression"),

    # Demand and supply side platforms
    "thetradedesk": ("The Trade Desk", "programmatic", ["insight.adsrvr.org", "js.adsrvr.org", "match.adsrvr.org", "enduser.adsrvr.org", "vam-bid.adsrvr.org"], "vendor/the-trade-desk"),
    "amazon": ("Amazon Ads", "programmatic", ["s.amazon-adsystem.com", "aax.amazon-adsystem.com", "c.amazon-adsystem.com", "fls-na.amazon-adsystem.com"], "vendor/amazon-ads"),
    # AdRoll documents x.adroll.com in its first-party pixel CSP guide.
    "adroll": ("AdRoll", "programmatic", ["d.adroll.com", "x.adroll.com"], "vendor/adroll-pixel"),
    "criteo": ("Criteo", "programmatic", ["sslwidget.criteo.com", "static.criteo.net", "gum.criteo.com", "dis.criteo.com", "widget.criteo.com", "dynamic.criteo.com", "d.us.criteo.com", "d.eu.criteo.com"], "vendor/criteo"),
    "adform": ("Adform", "programmatic", ["a1.adform.net", "a2.adform.net", "asia.adform.net", "track.adform.net", "s1.adform.net", "s2.adform.net", "server.adform.net"], "vendor/adform"),
    "xandr": ("Xandr", "programmatic", ["ib.adnxs.com", "secure.adnxs.com", "acdn.adnxs.com", "sspx-router.adnxs.com"], "vendor/xandr"),
    "pubmatic": ("PubMatic", "programmatic", ["ads.pubmatic.com", "image6.pubmatic.com", "simage2.pubmatic.com", "st.pubmatic.com"], "vendor/pubmatic-vpaid-error"),
    "magnite": ("Magnite", "programmatic", ["pixel.rubiconproject.com", "eus.rubiconproject.com", "fastlane.rubiconproject.com"], None),
    "openx": ("OpenX", "programmatic", ["us-ads.openx.net", "rtb.openx.net"], None),
    "indexexchange": ("Index Exchange", "programmatic", ["js-sec.indexww.com", "htlb.casalemedia.com", "a6111.casalemedia.com", "a6124.casalemedia.com", "k8s1-event-tracker-va.lb.indexww.com"], None),
    "tripleLift": ("TripleLift", "programmatic", ["eb2.3lift.com", "tlx.3lift.com"], "vendor/triplelift-sync"),
    "mediamath": ("MediaMath", "programmatic", ["pixel.mathtag.com", "sync.mathtag.com"], "vendor/mediamath"),
    "iqm": ("IQM", "programmatic", ["iqm.com"], "vendor/iqm"),
    "adzerk": ("Adzerk", "programmatic", ["adzerk.net"], "vendor/kevel"),
    "taboola": ("Taboola", "native", ["trc.taboola.com", "cdn.taboola.com", "trc-events.taboola.com"], "vendor/taboola"),
    "outbrain": ("Outbrain", "native", ["tr.outbrain.com", "widgets.outbrain.com", "amplify.outbrain.com"], "vendor/outbrain"),
    "sharethrough": ("Sharethrough", "programmatic", ["btlr.sharethrough.com", "match.sharethrough.com"], None),

    # Identity, data, and onboarding
    "liveramp": ("LiveRamp", "identity", ["idsync.rlcdn.com", "api.rlcdn.com", "ats.rlcdn.com", "p.tvpixel.com"], "vendor/liveramp-envelope"),
    "id5": ("ID5", "identity", ["id5-sync.com", "lb.eu-1-id5-sync.com"], "vendor/id5"),
    "lotame": ("Lotame", "identity", ["tags.crwdcntrl.net", "bcp.crwdcntrl.net"], "vendor/lotame"),
    "oracle": ("Oracle Advertising", "identity", ["tags.bluekai.com", "stags.bluekai.com"], "vendor/oracle-bluekai"),
    "salesforce": ("Salesforce", "identity", ["beacon.krxd.net", "cdn.krxd.net"], "vendor/krux-amp"),
    "neustar": ("TransUnion (Neustar)", "identity", ["aa.agkn.com"], None),
    "tapad": ("Tapad", "identity", ["pixel.tapad.com", "tapestry.tapad.com"], "vendor/tapad-tapestry"),
    "adobe_aam": ("Adobe Audience Manager", "identity", ["cm.everesttech.net"], None),
    "adobe_ecid": ("Adobe Experience Cloud ID Service", "identity", ["dpm.demdex.net"], "vendor/adobe-ecid"),

    # Exact measurement roots in Roku's current approved-partner table.
    "placed": ("Placed", "measurement", ["p.placed.com"], None),
    "samba-tv": ("Samba TV", "measurement", ["pixel.mtrcs.samba.tv"], None),
    "edo": ("EDO", "measurement", ["lighthouse.edoinc.com"], "vendor/edo-tugboat"),

    # Verification and measurement
    "doubleverify": ("DoubleVerify", "verification", ["cdn.doubleverify.com", "tps.doubleverify.com", "tpsc-video.doubleverify.com", "rtb0.doubleverify.com"], "vendor/doubleverify"),
    "ias": ("Integral Ad Science", "verification", ["pixel.adsafeprotected.com", "static.adsafeprotected.com", "dt.adsafeprotected.com", "unified.adsafeprotected.com"], "vendor/ias"),
    "moat": ("Oracle Moat", "verification", ["px.moatads.com", "z.moatads.com", "js.moatads.com"], None),
    "nielsen": ("Nielsen", "measurement", ["audit.imrworldwide.com", "secure-dcr.imrworldwide.com", "secure-gl.imrworldwide.com"], "vendor/nielsen"),
    "kantar": ("Kantar", "measurement", ["secure.insightexpressai.com"], "vendor/kantar"),
    "comscore": ("Comscore", "measurement", ["sb.scorecardresearch.com", "b.scorecardresearch.com"], None),
    "ispot": ("iSpot.tv", "measurement", ["pi.ispot.tv", "pt.ispot.tv"], "vendor/ispot"),
    "quantcast": ("Quantcast", "measurement", ["pixel.quantserve.com", "secure.quantserve.com"], None),
    "innovid": ("Innovid", "video", ["dts.innovid.com", "static.innovid.com", "servedby.innovid.com"], "vendor/innovid-legacy-impression"),
    "freewheel": ("FreeWheel", "video", ["v.fwmrm.net", "cdn.stickyadstv.com"], "vendor/freewheel"),

    # Product and web analytics
    "top-mail": ("Top Mail.ru", "analytics", ["top-fwz1.mail.ru"], "vendor/top-mail-counter"),
    "adobe_analytics": ("Adobe Analytics", "analytics", ["sc.omtrdc.net", "smetrics.adobe.com", "assets.adobedtm.com", "edge.adobedc.net", "server.adobedc.net"], "vendor/adobe-analytics"),
    "amplitude": ("Amplitude", "analytics", ["api.amplitude.com", "api2.amplitude.com", "cdn.amplitude.com"], "vendor/amplitude"),
    "mixpanel": ("Mixpanel", "analytics", ["api.mixpanel.com", "cdn.mxpnl.com", "api-js.mixpanel.com"], "vendor/mixpanel"),
    "segment": ("Segment", "analytics", ["api.segment.io", "cdn.segment.com"], "vendor/segment"),
    "heap": ("Heap", "analytics", ["heapanalytics.com", "cdn.heapanalytics.com"], None),
    "hotjar": ("Hotjar", "analytics", ["script.hotjar.com", "in.hotjar.com", "static.hotjar.com"], "vendor/hotjar"),
    "fullstory": ("FullStory", "analytics", ["edge.fullstory.com", "rs.fullstory.com"], "vendor/fullstory-settings"),
    "crazyegg": ("Crazy Egg", "analytics", ["script.crazyegg.com", "tracking.crazyegg.com"], None),
    "chartbeat": ("Chartbeat", "analytics", ["ping.chartbeat.net", "static.chartbeat.com"], None),
    "parsely": ("Parse.ly", "analytics", ["p1.parsely.com", "p1-irl.parsely.com", "cdn.parsely.com"], None),
    "posthog": ("PostHog", "analytics", ["us.i.posthog.com", "eu.i.posthog.com", "app.posthog.com"], "vendor/posthog"),
    "plausible": ("Plausible", "analytics", ["plausible.io"], None),
    "matomo": ("Matomo", "analytics", ["cdn.matomo.cloud"], None),
    "cloudflare": ("Cloudflare Web Analytics", "analytics", ["static.cloudflareinsights.com"], "vendor/cloudflare"),
    "mouseflow": ("Mouseflow", "analytics", ["cdn.mouseflow.com"], None),
    "statcounter": ("StatCounter", "analytics", ["www.statcounter.com", "c.statcounter.com"], "vendor/statcounter-noscript"),

    # Marketing automation, CRM, and commerce
    "hubspot": ("HubSpot", "martech", ["js.hs-scripts.com", "track.hubspot.com", "js.hs-analytics.net"], "vendor/hubspot"),
    "marketo": ("Adobe Marketo", "martech", ["munchkin.marketo.net", "mktoresp.com"], "vendor/marketo-munchkin-events"),
    "pardot": ("Salesforce Account Engagement", "martech", ["pi.pardot.com", "pi.demand.salesforce.com"], None),
    "klaviyo": ("Klaviyo", "martech", ["static.klaviyo.com", "a.klaviyo.com"], "vendor/klaviyo"),
    "braze": ("Braze", "martech", ["sdk.iad-01.braze.com", "js.appboycdn.com"], "vendor/braze"),
    "mailchimp": ("Mailchimp", "martech", ["chimpstatic.com", "us1.list-manage.com"], None),
    "shopify": ("Shopify", "commerce", ["monorail-edge.shopifysvc.com", "cdn.shopify.com"], "vendor/shopify-monorail"),
    "stripe": ("Stripe", "commerce", ["m.stripe.com", "js.stripe.com"], None),
    "intercom": ("Intercom", "martech", ["api-iam.intercom.io", "widget.intercom.io"], None),
    "drift": ("Drift", "martech", ["js.driftt.com", "event.api.drift.com"], None),
    "zendesk": ("Zendesk", "martech", ["static.zdassets.com", "ekr.zdassets.com"], None),

    # Affiliate and mobile attribution
    "impact": ("impact.com", "affiliate", ["utt.impactcdn.com", "app.impact.com"], "vendor/impact"),
    "cj": ("CJ Affiliate", "affiliate", ["www.emjcd.com", "www.mczbf.com"], "vendor/cj"),
    "rakuten": ("Rakuten Advertising", "affiliate", ["track.linksynergy.com", "click.linksynergy.com"], "vendor/rakuten"),
    "awin": ("Awin", "affiliate", ["www.awin1.com", "www.dwin1.com", "zenaps.com"], "vendor/awin"),
    "shareasale": ("ShareASale", "affiliate", ["www.shareasale.com", "shareasale.com"], "vendor/shareasale-legacy"),
    "partnerize": ("Partnerize", "affiliate", ["prf.hn", "cdn.performancehorizon.com"], None),
    "appsflyer": ("AppsFlyer", "mobile", ["impression.appsflyer.com", "launches.appsflyer.com", "onelink.me", "api3.appsflyer.com"], "vendor/appsflyer"),
    "adjust": ("Adjust", "mobile", ["app.adjust.com", "s2s.adjust.com", "view.adjust.com"], "vendor/adjust"),
    "branch": ("Branch", "mobile", ["api2.branch.io", "cdn.branch.io", "app.link"], "vendor/branch"),
    "kochava": ("Kochava", "mobile", ["control.kochava.com", "imp.control.kochava.com"], None),
    "singular": ("Singular", "mobile", ["sdk-api-v1.singular.net", "i.sng.link"], None),

    # Consent management
    "onetrust": ("OneTrust", "consent", ["cdn.cookielaw.org", "geolocation.onetrust.com"], None),
    "trustarc": ("TrustArc", "consent", ["consent.trustarc.com", "consent-st.trustarc.com"], "vendor/trustarc"),
    "sourcepoint": ("Sourcepoint", "consent", ["cdn.privacy-mgmt.com"], "vendor/sourcepoint-gdpr-choice"),
    "didomi": ("Didomi", "consent", ["sdk.privacy-center.org", "api.privacy-center.org"], "vendor/didomi"),
    "usercentrics": ("Usercentrics", "consent", ["app.usercentrics.eu", "preference-api.preference-management.usercentrics.eu", "web.cmp.usercentrics.eu"], "vendor/usercentrics-widget"),
    "cookiebot": ("Cookiebot", "consent", ["consent.cookiebot.com", "consentcdn.cookiebot.com"], None),
    "audiostack": ("AudioStack", "video", ["vast.audiostack.ai", "track.audiostack.ai"], None),
    "nativo": ("Nativo", "native", ["jadserve.postrelease.com"], "vendor/nativo-event-pixel"),
    "clipflip": ("Clipflip", "video", ["app.clipflip.video"], "vendor/clipflip-vast-tracking"),
    "lemonpi": ("LemonPI", "video", ["content.lemonpi.io"], "vendor/lemonpi-events"),
    "podscribe": ("Podscribe", "measurement", ["verifi.podscribe.com"], "vendor/podscribe-prx-impression"),
    "weborama": ("Weborama", "measurement", ["wcmvideotutorials.solution.weborama.fr"], "vendor/weborama-wcm-js-impression"),
    "adriver": ("AdRiver", "measurement", ["ad.adriver.ru", "ev.adriver.ru"], "vendor/adriver-vast-counter"),
    "aniview": ("Aniview", "video", ["track1.aniview.com", "track4.aniview.com"], "vendor/aniview-default-track"),
    "aryel": ("Aryel", "video", ["staging.video.adv.aryel.io"], None),
    "gruuv": ("Gruuv Interactive", "video", ["tracking-staging.adtags.mobi"], None),
    "adglare": ("AdGlare", "programmatic", ["try.engine.adglare.net"], "vendor/adglare-native-events"),
}


PATH_PREFIXES = {"yandex-adfox": ["/adfox/"]}


def resolves(host: str) -> bool:
    try:
        socket.getaddrinfo(host, 443, proto=socket.IPPROTO_TCP)
        return True
    except OSError:
        return False


def main() -> None:
    hosts = sorted({host for _, _, entry_hosts, _ in VENDORS.values() for host in entry_hosts})

    with ThreadPoolExecutor(max_workers=32) as pool:
        results = dict(zip(hosts, pool.map(resolves, hosts)))

    dropped = sorted(host for host, ok in results.items() if not ok)
    entries = []

    for vendor, (display_name, category, entry_hosts, rulepack) in sorted(VENDORS.items()):
        kept = [host for host in entry_hosts if results[host]]
        if not kept:
            continue
        entry = {
            "vendor": vendor,
            "display_name": display_name,
            "category": category,
            "hosts": sorted(kept),
        }
        if rulepack:
            entry["rulepack"] = rulepack
        if vendor in PATH_PREFIXES:
            entry["path_prefixes"] = PATH_PREFIXES[vendor]
        entries.append(entry)

    directory = {"entries": entries}
    out = pathlib.Path("crates/pixellint-core/rulepacks/directory.json")
    out.write_text(json.dumps(directory, indent=2) + "\n")

    print(f"vendors: {len(entries)}")
    print(f"hosts kept: {sum(len(e['hosts']) for e in entries)}")
    print(f"hosts dropped (no DNS): {dropped}")


if __name__ == "__main__":
    main()
