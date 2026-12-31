# Changelog

## Unreleased

## 0.63.0 - 2026-12-30

- Add seven advisory packs covering PubMatic video and display callbacks, Extreme Reach duration and error trackers, Podscribe publisher pixels, Krux ad impressions and EDO Tugboat pixels.
- Check duplicate fields on Google IMA interactions and Campaign Manager PCS views. Check supplied decimal fields and hashes on Innovid progress pixels.
- Limit CM360 VAST event selection to the activity route so activity_ext no longer triggers a missing dc_oe error. Check supplied event fields and validate the player error code only for eid1=200015.

## 0.62.0 - 2026-12-30

- Add `vast_error_code` to the rulepack schema and `ValueFormat::VastErrorCode` to the Rust API. Downstream exhaustive matches on `ValueFormat` need to handle the new variant.
- Check supplied Extreme Reach `companion_id` and Smartclip `net` and `plgid` values after a heuristic VAST match. These fields cannot select a profile.
- Warn when Beeswax, Innovid or The Trade Desk error callbacks use another standard VAST macro in place of `[ERRORCODE]`. Check repeated event fields and optional Innovid identifiers.
- Check DoubleVerify action and identifier assignments, Google Ads interaction and PCS marker fields, native Nativo event numbers and whitespace-only RTB House impression tokens. Keep optional fields optional.
- Catch escaped FreeWheel identifier keys in extracted VAST URLs. Suppress those extra warnings when the callback already has escaped event keys.

## 0.61.1 - 2026-12-30

- Add a VAST-only fallback with 183 profiles across 218 exact hosts. It runs when no selected endpoint contract applies. Findings are heuristic warnings. Report `vendor/observed-vast` separately in coverage metrics or disable it with `--except vendor/observed-vast`.
- Add advisory checks for RTB House impression tokens, Google Ads PCS views and non-live interactions, The Trade Desk video events, DoubleVerify VAST actions, and Innovid and Beeswax VAST error callbacks.
- Flag literal `amp;cn` and `amp;et` keys in extracted FreeWheel VAST trackers. Keep VAST-only packs out of HTTP captures.
- Warn when a Nativo native event supplies `ntv_fl` without a populated `ntv_ui`.

## 0.60.0 - 2026-12-16

- Warn when a Segment or RudderStack call, individual batch member or batch envelope exceeds its published size limit. These checks use conservative binary thresholds where the vendor gives only KB or MB.
- Check Mixpanel Track and Import event sizes separately from the uncompressed request size. Import requests above 10,485,760 bytes produce an error. Track requests above that threshold and events of at least 1,048,576 bytes produce warnings.
- Add `max_json_object_bytes` for scoped JSON checks. NDJSON decoding preserves whitespace and escapes inside each record.
- Rust callers that match every `Assertion` variant must handle `Assertion::MaxJsonObjectBytes`.

## 0.59.20 - 2026-12-14

- **`serde` 1.0.229 → 1.0.230**, **`serde_json` 1.0.154 → 1.0.157**: dependency updates.

## 0.59.19 - 2026-11-25

- Check that Innovid video progress pixels provide a percentage from 0 to 100.
- Warn when Nativo event pixels carry blank generated fields or omit fields from the published native template.
- Recognize the observed Aryel, Aniview, and Gruuv tracking hosts in the vendor directory.
- Update `regex` to 1.13.2 and `url` to 2.5.9 (RUSTSEC-2026-0592).

## 0.59.18 (2026-11-19)

- A Mixpanel batch of 2001 events reaches the vendor contract again. In-range numeric properties no longer fill the SDK body inspection budget.
- segment.prod.bidr.io stays outside the Beeswax conversion pack. The conversion tag remains on cnv.event.prod.bidr.io.
- Mixpanel import no longer adds a Content-Encoding warning on top of the core unsupported-encoding finding.
- An empty AppsFlyer eventValue object is invalid again. An empty string stays valid.

## 0.59.17 (2026-11-19)

- Reject a Branch event that reports revenue without an ISO currency. Revenue with USD stays clean.
- Warn when a Comscore `ns__t` value is not 13 digits, because the SDK stamps epoch milliseconds. A 13-digit value stays clean.
- Warn when a configured Comscore SDK beacon `ns__t` value is not 13 digits. A 13-digit value stays clean, and a non-integer stays the existing type warning.
- Warn when a Pinterest `event_time` has 13 or more digits, because the Conversions API uses Unix seconds. A 10-digit value stays clean, and a millisecond value still errors as a future time.
- Warn when an Adobe Analytics page URL in `g` is longer than 255 bytes. A 255-byte URL stays clean, and a non-URL `g` stays the existing error.
- Warn when an Amazon Ad Tag browser event `ts` is not 13 digits, because the SDK stamps epoch milliseconds. A 13-digit value stays clean. The warning applies only when `eventSource` is `amzn.js`.

## 0.59.16 (2026-11-19)

- Reject an mParticle bulk batch that contains more than 100 events. A batch of exactly 100 stays clean.
- Reject an mParticle historical batch that contains more than 100 events. A batch of exactly 100 stays clean.
- Warn when a Quora conversion timestamp is not 16 digits, because the Conversion API tag sends microseconds. A 16-digit value stays clean.
- Reject a Google Ads click conversion whose time is in the future. A time equal to the check clock stays clean.
- Reject a Google Ads conversion adjustment whose time is in the future. A time equal to the check clock stays clean.
- Warn when an Adform click index is zero or negative. Documented click indexes start at 1, and C=1 stays clean.

## 0.59.15 (2026-11-19)

- Reject a Snap conversion batch with more than 2000 events. A batch of exactly 2000 stays clean.
- Warn when a Snap conversion timestamp is more than 10 minutes in the future. The event is still processed, and a timestamp exactly 10 minutes ahead stays clean.
- Warn when a Reddit conversion is older than two days, because that is the deduplication window. The event can still be accepted inside seven days, and a timestamp exactly two days old stays clean.
- Reject a Meta conversion batch when event_time is more than 7 days before the event is sent. A time exactly 7 days old stays clean. A 13-digit millisecond value stays the existing digit error.
- Reject a Meta conversion request with more than 1000 events in data. A batch of exactly 1000 stays clean.
- Reject an mParticle Events API batch with more than 100 events. A batch of exactly 100 stays clean.

## 0.59.14 (2026-11-19)

- Reject a LinkedIn conversion time that is not from the past 90 days. A time at the check clock stays clean. A 10-digit second value stays the existing digit error.
- Accept SHA256_PHONE as a LinkedIn user id and require a 64-character hex digest.
- Warn when LinkedIn externalIds has more than one value, because only the first is used. A non-array value remains a type error.
- Reject a LinkedIn event object that has no user identifier. An empty userIds list stays valid when a name pair, externalId, or lead URN is present. A non-object batch element does not get this check.
- Warn when a Customer.io track timestamp has 13 or more digits, because the documented unit is Unix seconds. A 10-digit second value stays clean.
- Warn when a Customer.io track timestamp is older than 72 hours, because only events from that window trigger automations. A timestamp exactly 72 hours old stays clean, and the event is still stored.

## 0.59.13 (2026-11-19)

- Warn when a Mixpanel /track event time is older than 5 days or in the future. A time at the check clock stays clean.
- Reject a Mixpanel /import time before 1971-01-01, or more than 1 hour in the future. A future time inside that hour warns because Mixpanel overwrites it.
- Warn when a Mixpanel /import Content-Encoding is not gzip.
- Warn when a Mixpanel /import event name is longer than 255 characters.

## 0.59.12 (2026-11-19)

- Warn when a Mixpanel user profile property written with $set or $set_once is an integer above 2^53. The exact bound and the same digits in a string stay clean.
- Warn when a Mixpanel group profile property written with $set or $set_once is an integer above 2^53. The exact bound and the same digits in a string stay clean.
- Warn when a Mixpanel user or group $add integer is above 2^53. The exact bound and a smaller increment stay clean.

## 0.59.11 (2026-11-19)

- Warn when a Mixpanel event property name is longer than 255 characters. The same limit applies to imported events.
- Warn when a Mixpanel group profile property name longer than 255 characters is written with $remove or listed in $unset.
- Warn when a Mixpanel event property is an integer above 2^53. The same limit applies to imported events. The exact bound and a string of the same digits stay clean.

## 0.59.10 (2026-11-19)

- Warn when a Mixpanel user profile property name longer than 255 characters is written with $append, $remove, or $union, or listed in $unset.
- Warn when a Mixpanel group profile property name longer than 255 characters is written with $add or $union.

## 0.59.9 (2026-11-19)

- Warn when a Pinterest custom event name uses a character other than letters, digits, underscores, or hyphens. TookSurvey stays clean.
- Warn when Pinterest partner_name is not direct and does not start with ss-.
- Warn when a Pinterest event_source_url is not an absolute http or https URL.
- Warn when Pinterest custom_data.value is zero.
- Treat Google Analytics in_app_purchase as an app-only event, along with ad_impression and screen_view.
- Warn when a Mixpanel $add property name is longer than 255 characters.
- Align the Gamesight impression depth fixture with vendor/gamesight-click selection.

## 0.59.8 (2026-11-19)

- Fix Mixpanel SDK batch preflight so the 2000-record track limit still reaches vendor validation after the unknown-fields check in 0.59.6.
- Align the GA4 device.language depth case with the ISO 639-1 format guidance added in 0.59.7.

## 0.59.7 (2026-11-18)

- Warn when a Mixpanel user or group property name is longer than 255 characters. The check covers names written with $set and $set_once.
- Warn when a Google Analytics device language is not a tag such as en or en-US.
- Warn when an Amplitude plan object carries a key other than branch, source, or version.

## 0.59.6 (2026-11-18)

- Reject an Intercom workspace ID that is not numbers and letters. The published example is ecahpwf5.
- Accept a Branch user_data.os_version that is a string or a number. The published commerce example sends 25.
- Accept an AppsFlyer eventValue that is a JSON object or a stringified JSON string. An empty string still means the event has no value.
- Warn when a TikTok Events API currency is outside the SDK's current list. Letter case does not matter.
- Reject a Mixpanel track event that carries a field other than event and properties. Keys inside properties stay open.
- Reject a Mixpanel import event that carries a field other than event and properties. Keys inside properties stay open.

## 0.59.5 (2026-11-18)

- Add Rakuten click links on click.linksynergy.com/fs-bin/click. The affiliate id is 11 characters, offerid includes the link id, and type is a documented link type. A missing subid is accepted.
- Warn when an Awin order reference is longer than 50 characters.
- Warn when an MNTN image pixel sends only part of ga_tracking_id, ga_client_id, and shpt.
- Reject an empty Singular idfa or aifa. Warn when andi is not 16 hex characters.

## 0.59.4 (2026-11-18)

- Add Beeswax conversion tags on cnv.event.prod.bidr.io/log/cnv. buzz_key is alphanumeric.
- Add Gamesight click trackers on gsght.com/c/{tracker}.
- Add Usercentrics preference widgets on preference-api.preference-management.usercentrics.eu/public/widgets/{widgetUuid}. language is a two-letter code when it is present.
- Require d_rd on Adobe Audience Manager clicks, and accept impression calls with d_event=imp.
- Warn when a Yandex Metrica ecommerce action omits pr1id.
- Warn when Account Engagement pdt.js omits aid. The published SPA example loads the script without that query.
- Accept a leading __ADFSEP__ macro on Adform click urlappend.

## 0.59.3 (2026-11-17)

- Check supplied Gamesight hierarchy and reporting tags as nonempty. Campaign, ad, placement, sub1 through sub10, and ad-server ids stay opaque.
- Check captured Partnerize conversion calls as HTTPS GET or POST. Parameters stay on the `/conversion` path.

## 0.59.2 (2026-11-17)

- Check Gamesight impression windows as whole seconds, cost amounts as decimals, and cost currencies as ISO codes. The checks are advisory. Macros stay unresolved.
- Check captured Kochava post-install calls for HTTPS, POST, and a JSON body on `/track/json`.
- Check captured Singular EVENT calls as GET query or POST form on the v1 and v2 routes. A JSON body is not this API.

## 0.59.1 (2026-11-17)

### Changed

- **`flate2` 1.1.10 → 1.1.11**: dependency update.

## 0.59.0 (2026-10-26)

- Deepen eight existing packs with 544 new golden fixtures. The inventory remains 233 packs across 133 vendor IDs.
- Add a combined 75-object budget recommendation for standard Braze tracking. Preserve legacy per-array limits and exclude bulk, synchronous and status endpoints.
- Treat malformed Customer.io event IDs as deduplication warnings and preserve numeric anonymous identifiers emitted by the official sender.
- Add source-scoped transport and credential checks for Yahoo, legacy TikTok, Reddit, Nextdoor and Snapchat conversion captures. Preserve unavailable evidence and documented endpoint boundaries.
- Reconcile Reddit CAPI v3 with its official schema: 1,000-event batches, seven-day event age, metadata bounds, product IDs and optional test, referrer and order fields. Accept all UTF-8 custom names and make the standard-name recommendation advisory.
- Check S2S User-Agent delivery and agreement in AppsFlyer OneLink impression captures. Preserve browser links, macros and repeated values.
- Preserve Snapchat's documented validation route and query-token authentication. Record the syntax and legacy-payload defects in Nextdoor's public integration example.

### Rust API compatibility

- Add the public `Assertion::MaxTotalArrayItems` variant for scoped native-array budgets. Rust consumers exhaustively matching `Assertion` must handle the new variant. This release uses a new minor version for that API change.

## 0.58.2

- Deepen Google Ads click and call conversion uploads with service-specific consent restrictions, resource-name advice, and currency assignment checks. Preserve proto3 implicit zero defaults and null handling.
- Support current official X GTM sender payloads, batch structure and both authentication routes.
- Add Tealium nested-key advice and TAPID override/deletion precedence warnings.
- Check the published Segment consent preference map and RudderStack consent stamp as optional metadata, with per-record type advice and open category IDs.
- Recommend the documented minimum GA4 location fields and honor structured user_location precedence over ip_override.
- Preserve missing metadata, empty objects and arrays, custom provider names and endpoint ownership. Account configuration and actual consent enforcement require external context.

## 0.58.1

- Add 44 endpoint rulepacks across 37 additional vendor IDs. The registry now contains 233 vendor packs across 133 vendor IDs.
- Add scoped coverage for vendor-published tracking templates, public SDK producers, Tealium Collect, Customer.io Track, Teads CAPI and three mParticle Events API profiles.
- Deepen 11 existing packs, including analytics operation maps, consent fields, nested metadata and captured request transport.
- Expand mParticle event branches and per-record crash breadcrumbs. Follow Draft 7 reference semantics when an adjacent enum is ignored by the published schema.
- Check modern PostHog POST requests and event entities. Accept uppercase HTTP schemes in Intercom rich links and add scoped URL and monetary currency advice.
- Keep RudderStack page/screen name advice within its explicit HTTP producer profile. Preserve SDK differences, unavailable captures, legacy variants and open custom fields.
- Add a declared inclusive historical timestamp boundary and keep endpoint ownership and local source limitations explicit.
- Extend the independent selection test for strict captures with availability metadata and keep fixture filenames portable across filesystems.

## 0.58.0

- Deepen Plausible with source-scoped advice for native property aliases, UTF-8 property value bounds, engagement metrics, revenue objects and JSON-encoded long revenue. Preserve alias precedence, signed and scientific amounts, empty referrers and clamped scroll depth.
- Replace three-letter currency shape checks with advisory current ISO 4217 assignment checks. Keep revenue loss distinct from event acceptance.
- Bound each Amplitude Group Identify operation map at the documented 1,024-property request budget. Aggregate counting across operations and rows remains unverified.
- Limit both packs to their published endpoint scope, add 101 source-reviewed fixtures and preserve existing revenue pair finding codes. No receiver completeness is claimed.

## 0.57.0

- Deepen Heap user-property updates with advice for reserved id keys in every letter case, across single and bulk requests. Keep unrelated custom keys open.
- Require HTTPS on Nielsen audit pings and add advice for GET and captured cross-origin Content-Type values that can require preflight. Inspect MIME essence, raw unsafe bytes and the 128-byte safelist bound without claiming complete CORS certification.
- Constrain both packs to exact documented endpoints. Neighboring paths retain explicit coverage diagnostics.
- Add source-reviewed fixtures, browser transport controls and capture-availability regressions. Receiver and vendor completeness remain partial.

## 0.56.0

- Deepen Quora CAPI with advisory checks for POST, JSON transport, Bearer authorization and captured request-body presence, following a pinned official server template.
- Warn on repeated CM360 tracking-ad identifiers and privacy assignments, including empty and unresolved values. Preserve generated empty privacy slots and opaque extension fields.
- Bound both packs to their documented endpoint families. Neighboring routes retain explicit coverage diagnostics.
- Add intercepted server-template controls, cross-artifact and boundary fixtures, and current source reviews. Receiver completeness is not claimed.

## 0.55.0

- Deepen Google Ads conversion and remarketing pixels with scoped async producer advice for privacy flags, numeric metadata, frame and transport markers, language slices, and truncated URL lengths.
- Preserve signed and exponent-form async conversion values and remarketing without a conversion-action label. Keep legacy and future producer profiles separate.
- Check Kevel event multipliers against both documented inclusive ranges using exact decimal comparisons. Keep negative and fractional values within those ranges valid.
- Add reusable numeric interval formats, intercepted producer controls, boundary fixtures, cross-artifact checks and fresh source reviews. Vendor specification completeness is not claimed.

## 0.54.0 (2026-10-21)

- Deepen iSpot conversion pixels with documented general, retail and automotive field limits, amount precision, five-value dashboard custom data and optional IP/time forwarding syntax.
- Preserve the documented web and visit defaults when app or type is omitted. Legacy structured custom data stays opaque. Optional query IPs accept IPv4 and IPv6.
- Validate supplied forwarded IP chains and image GET as advisory contracts. Browser requests do not require server forwarding headers. Add the documented staging conversion host and constrain both iSpot owners to GIF routes.
- Add source-scoped regression fixtures and offline documentation image controls. Configured account mappings, household matching, attribution and delivery remain outside local validation.

## 0.53.0 (2026-10-21)

Deepen CJ, Rakuten and MNTN with 51 additional field contracts and five cross-field assertions. The inventory remains 189 vendor packs across 96 vendors.

- CJ S2S postbacks validate click identity, currency, coupon and discount fields, timestamp syntax and the published 24-hour future bound. Omitted receipt timestamps and functional currency retain the documented defaults.
- Add generic indexed parameter groups for complete, contiguous ITEM/AMT/QTY records through 100, with optional matching DCNT fields. One rule expresses the relationship without duplicating a hundred copies of it. Legacy pixels retain their existing requirements.
- Rakuten validates quantity and amount lists, optional order data and official template transport markers. Zero quantity, signed discount/tax rows, opaque encoded SKU separators and truncated requests remain accepted.
- MNTN validates mapped product prices and image URLs, retaining empty and literal null sentinels. Non-revenue conversions retain omitted order identity and amount.
- Add 130 golden fixtures and six integration tests. Ten executions of the pinned Rakuten template and five instantiated MNTN image templates emitted 15 intercepted requests. New template checks remain advisory.

## 0.52.0 (2026-10-21)

Deepen Quantcast, Taboola and The Trade Desk, adding 60 field contracts and 12 cross-field assertions. The inventory reaches 189 vendor packs across 96 vendors.

- Quantcast covers the denied-consent and Apple-vendor alias hosts, matrix beacon flags, hash sentinels, clocks and GET/POST transport. Signed and exponent revenue values remain valid.
- Taboola checks account paths, event clocks, engagement metrics, subscription markers and SDK logger POST forms and beacons. Custom event names, opaque sessions and literal null referrers remain valid.
- The Trade Desk initialization accepts advertiser or merchant ownership without inheriting legacy pixel requirements. The JSON conversion pack accepts the SDK's unset processing-option null while retaining configured object requirements.
- Add a separate Trade Desk GET fallback pack for scalar conversion fields, identifiers and transport markers. JSON-only containers are outside this fallback contract.
- Add 158 golden fixtures, including 22 intercepted requests from 14 offline SDK executions, plus seven integration tests and CommonJS/ESM checks. New producer checks remain advisory.

## 0.51.0 (2026-10-21)

Deepen four existing browser collectors, with 110 additional field contracts and one activity-state assertion. The inventory remains 188 vendor packs across 96 vendors.

- LinkedIn Insight accepts comma-separated partner IDs and ordinary page fires without conversion IDs. Adds advisory version, clock, conversion-type and GET checks.
- Pinterest checks JSON event, partner, automatic and override data in query and POST form captures. Custom events remain valid. SDK hash arrays preserve supported prehashes, null and empty entries. Noscript fields keep their documented checks.
- Quora adds dwell duration, lifecycle reason, Instant Article marker and GET checks. Lifecycle reasons such as blur and pagehide remain strings.
- Chartbeat adds engagement counters, viewport metrics, capability masks and consistent activity flags. Empty referrers, cached internal paths and case-distinct fields remain valid.
- Exact collector routes leave neighboring protocols recognized without claiming their contracts. LinkedIn Website Actions /wa/ remains outside the /collect profile.
- Add 162 golden fixtures, including 18 requests captured from four unmodified vendor SDKs with every network request intercepted, plus six integration tests and CommonJS/ESM parity checks. New SDK checks are advisory.

## 0.50.0 (2026-10-21)

- Add 6sense external-media image pixels, Piwik PRO tracking, Woopra event and identity collectors, and Yahoo browser image and purchase collectors.
- Check Piwik PRO bulk requests, nullable ecommerce tuples, UTF-8 product limits, visitor identity, custom variables and performance bounds. Keep its API separate from Matomo.
- Add generic encoded-source NDJSON support for Woopra multipart push batches, including later-record failures and original source byte limits.
- Deepen X legacy and OneTag image/form routes, nested event payloads, matching hashes and metadata. Extend Yahoo Dot optional metadata. SDK profile checks remain advisory.
- Add 178 synthetic golden cases and five native tests. Eight offline SDK executions emit 16 intercepted collector requests.

## 0.49.0 (2026-10-21)

- Add Optimizely Event API validation for native visitor, snapshot, decision, attribute and event types, scalar tags and exact signed 64-bit revenue. Personalization null decisions remain valid.
- Add TikTok browser POST events and UTF-8 Base64URL image fallback checks, separate from Events API. Custom events, array properties and plain external identities remain valid.
- Add plaintext Microsoft Clarity collector envelope and event-row checks. The SDK custom gzip transport retains an explicit body-inspection deferral.
- Add a modern Comscore SDK profile that respects disabled page URL collection and request truncation. Retain documented legacy Direct beacon requirements.
- Deepen GA4 browser numeric properties, page metadata, counters and flags. Add StackAdapt server-template header checks. SDK-derived checks remain advisory.
- Add 158 synthetic golden cases and four native integration tests. Seventeen offline producer executions emit 21 intercepted requests, including browser, image, compressed and server-template controls.

## 0.48.0 (2026-10-21)

- Add Amazon Ad Tag main and regional collector packs, AdRoll audience image pixels and the AdRoll legacy browser collector.
- Validate event identity, UTF-16 limits, reporting attributes, item arrays, consent JSON, path identities and populated conversion metadata.
- Extend Reddit to POST forms, matching hashes and product arrays. Accept documented newlines in custom names and numeric strings emitted in products.
- Repair Outbrain browser identity and POST beacon routing while retaining its S2S GET requirement and documented currency list.
- Add 138 synthetic golden cases and four integration tests, including 16 requests from 15 offline producer executions. SDK profile findings remain advisory.

## 0.47.0 (2026-10-20)

- Add Nextdoor browser, Spotify browser batch, Quantcast image, Quantcast Conversions API and MNTN image packs.
- Separate Quantcast matrix and image identity carriers and add 87 synthetic golden cases.

## 0.46.0 (2026-10-20)

- Add Spotify image, StackAdapt pixel, Quora browser pixel, Yandex Adfox simple-link, and Google IMA live PCS rulepacks.
- Validate route-specific identifiers, encoded StackAdapt property objects, Quora SDK email hash shape, Spotify image actions and purchase values, and documented Adfox randomization bounds.
- Keep custom event names, opaque identifiers, runtime Adfox events and unsupported collectors within their verified scope. Producer-only checks remain advisory.
- Add 60 source-based and boundary golden cases, including seven offline producer captures, plus cross-interface coverage and exclusion tests.

## 0.45.0 (2026-10-20)

- Expose endpoint coverage independently of findings through Rust, CLI, MCP,
  WASM and npm, including captured requests and each document artifact.
- Route the unsuffixed DoubleVerify video host and the official Google IMA
  live interaction endpoints to their existing contracts, with exact path
  boundaries and regression fixtures.
- Restrict Amazon DoubleVerify measurement checks to the contracted event and
  proxy paths. Unsupported wrapper telemetry retains core checks and explicit
  directory coverage information.
- Attribute Kimberlite, the observed RTB House tracker host and Yandex Adfox.
  Shared-host Adfox attribution respects normalized path boundaries.
- Add public Rust `coverage` fields to `ValidationSummary` and
  `AggregatedArtifact`, and `path_prefixes` to `VendorEntry`. Rust struct
  literals must supply these fields. Existing directory JSON remains valid.

## 0.44.2 - 2026-10-20

- **`serde_json` 1.0.151 → 1.0.154**: dependency update.

## 0.44.1 - 2026-10-13

- **`base64` 0.22.1 → 0.23.1**: dependency update.

## 0.44.0 (2026-10-10)

- Apply existing Mixpanel Track, Engage and Groups contracts to official SDK plain-text data-form beacon bodies under private built-in owner and endpoint selection.
- Bound the newly supported profile's parsing, path expansion, finding allocation and evaluation work. Ambiguous representations and SDK CESU-8 strings receive local information deferrals.
- Preserve public APIs and custom-plugin authority, and narrow internal JSON descendant traversal while retaining existing path and duplicate-container semantics.

## 0.43.0 (2026-10-10)

- Add separate AppsFlyer web S2S event and visit packs for the documented `events.appsflyer.com` HTTP routes.
- Check every published locally observable request field, including identity alternatives, endpoint-specific required fields, native types, exact int64 bounds, URL/IP formats, hash syntax and length limits.
- Preserve open custom data and capture deferrals. Mobile contracts and external attribution, token validity, app-timezone deadlines and deduplication history remain separate.
- Add 488 source-authored native fixture cases and ten endpoint/capture integration tests.

## 0.42.0 (2026-10-10)

- Check the documented maximum of 2000 event records per Mixpanel Track request.
- Check the documented maximum of 2500 event records per Segment batch request.
  Segment can return HTTP 200 while rejecting an oversized batch.
- Apply the request-level limits across supported decoded representations,
  while retaining individual event checks and existing transport diagnostics.
- Record exact count boundaries separately from unresolved vendor byte quotas,
  destination acceptance and the unchanged private D1 corpus replay.

## 0.41.0 (2026-10-10)

- Add explicit caller-declared ad-session groups over original artifact rows.
  Preserve the existing document report and its ordinary artifact deduplication.
- Add a separate IAS UVP session profile for stable external IDs within an
  ad session and distinct IDs across declared sessions.
- Report relationship findings with original query spans and occurrence
  metadata. Keep unresolved, unavailable and insufficient observations visible
  through typed coverage results.
- Bound input collections, evaluation work and projected session output before
  ordinary validation. Local resource limits remain typed evaluation errors.
- Expose the additive session API through Rust, CLI, WASM, npm and MCP.

## 0.40.0 (2026-10-10)

- Add explicit binary HTTP captures using `body_base64`, preserving the
  existing raw-text request format and public Rust `HttpRequest` literals.
- Decode identity and gzip entities in the shared Rust and WASM engine.
  Verify every gzip member, header and trailer before running payload rules.
- Bound local decoding resources and report incomplete coverage when a
  capture exceeds those limits or lacks decoding context. Observed endpoint,
  method, authentication and query checks remain active.
- Apply existing Mixpanel Import JSON and NDJSON contracts to decoded
  entities and check the documented 2000-event batch limit.

## 0.39.0 (2026-10-10)

- Deepen Matomo bulk tracking with a bounded PHP 8 bracket-tree query model,
  including append indexes, nested fields and scalar/array shadowing.
- Apply the pinned Matomo HTML4 sanitizer to supported field readers and bulk
  credentials. Decode entities once, remove null bytes and preserve deferred
  template macros.
- Map the pinned native browser-plugin and cookie integer readers. Keep
  deployment-dependent, malformed and unsupported plugin forms explicit.
- Verify parsing, sanitization and field defaults against an independent PHP
  runtime executing the pinned upstream Matomo source.

## 0.38.0 (2026-10-10)

- Add source-template packs for Google CM360 `googleads4` PCS view trackers,
  ADCTV root event trackers and 00px counting pixels. Findings remain advisory
  where the sources do not publish a required server contract.
- Warn when IAS UVP external session IDs use the documented cachebuster or
  timestamp macros. Preserve the existing installation-stub error.
- Add host-bound full-path expression selectors, keeping path extraction
  separate from endpoint selection and preserving existing selector behavior.
- Attribute the exact ActiveMetering tracker host to DISQO using official
  partner lists. Keep undocumented video routes and unconfirmed hosts explicit.
- Add source and scope controls for all new packs, preserve core privacy
  checks, and record the documented gaps for every reported tracker family.

All notable changes to Pixellint are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[semantic versioning](https://semver.org/spec/v2.0.0.html).

## 0.37.0 - 2026-10-09

### Added

- Warn on the exact Segment installation tokens `YOUR_WRITE_KEY` and
  `YOUR_WRITEKEY` in body credentials and decoded Basic authentication
  usernames. These are bounded heuristics, with no inferred key length or
  online authentication claims.
- Attribute 12 more observed hosts across Adtelligent, Smadex, Sovrn, Krush
  Media and Beeswax. Three new directory vendors bring the inventory to 132
  entries. These additions retain core checks and establish no tracking
  parameter contracts.

### Fixed

- Accept PostHog's documented null URL redaction and optional null IP property
  values in single and batch events. Populated IP addresses retain format and
  hash checks. Null IP values do not establish that IP collection is disabled.

## 0.36.0 - 2026-10-09

### Added

- Attribute seven observed tracking hosts to Aarki, AdWrap, Adxspace, Beeswax,
  Krush Media and Stredeo. These directory entries retain core checks and
  carry no vendor contract or rulepack claims.

### Fixed

- Reject the literal IAS video installation stub in `xsId`, including its
  percent-encoded form. Real opaque session IDs and supported template macros
  remain accepted by the IAS pack.

## 0.35.0 - 2026-10-09

### Added

- Added local HAR 1.2 request import and replay to the Rust API, CLI, MCP and
  JavaScript package. Requests retain capture times, repeated headers, raw
  body text and provenance. Missing or stripped capture data remains explicit.
- Deepened HubSpot query cardinality, LiveRamp forwarded IP chains and
  Outbrain documented calendar representations with source-backed advisories.
- Added bounded FTrack fingerprint reconstruction and MurmurHash parity from
  executed public SDK producers. Unknown or ambiguous layouts remain unvalidated.
- Added a bounded Matomo PHP 8 scalar query profile, checked against native
  PHP and pinned vendor field readers. Unsupported container and runtime
  dependent query forms retain explicit coverage limits.

### Fixed

- Match Matomo's native float reader when validation normalizes commas but
  casting uses the original value.
- Keep observed request violations active when another captured field is
  unavailable. Explicitly redacted header values do not supply wire bytes.

## 0.34.0 - 2026-10-09

### Added

- Added Cloudflare RUM and Flashtalking FTrack protocol packs from public
  vendor documentation and pinned SDK producers. Source-derived telemetry
  shapes remain advisories and retain explicit private collector gaps.
- Deepened Meta, Pinterest and TikTok conversion APIs with native application,
  identity and event contracts. Complete Meta captures accept published
  Bearer, query and form credential carriers while bare URL checks remain.
- Added the Matomo PHP 8 bulk-map profile and source-defined field readers,
  inheritance and ignored-item behavior. Unmodeled coercions remain explicit.
- Deepened HubSpot tracking with public producer routes and field contracts.
  Added opt-in percent-encoded JSON and nested query-field decoding.
- Added bounded UTF-8 multipart form text decoding for Amplitude Identify.
  File and unsupported charset captures remain informational coverage gaps.

## 0.33.0 - 2026-10-09

### Added

- Added complete HTTP captures linking URL,
  method, headers and raw body. Vendor transport contracts run with endpoint
  binding, normalized MIME, repeated values and decoded Basic metadata.
- Added form fallback and JSON/NDJSON entity checks, preserving original body
  byte limits. Matomo bulk queries reuse per-event rules with envelope token
  precedence and explicit limits for native parameter maps.
- Added cross-field scalar equality and URL path character bounds.
- Deepened 39 existing vendor packs with 406 new source-backed fixture cases.
- Added 22 destination packs found through D1 endpoint review: Adnami,
  Amplified, AdCanvas, XPLN, TripleLift tracking and sync, IAS video and display
  pixels, AppsFlyer impressions, four Google measurement surfaces, Flashtalking
  impression and state collectors, LiveRamp CTvid, Nielsen DAR, two Innovid
  legacy collectors, and three Trade Desk identity and conversion surfaces.
- Deepened Trade Desk browser conversions and covered every statically defined
  Amplified tuple column in the inspected SDK. Producer-only assumptions remain
  warnings, with server, session and version requirements recorded as gaps.
- Added browser Latin-1 Base64 JSON and pipe-delimited JSON decoding, exact
  per-array scalar uniqueness, UTF-16 string bounds, endpoint-bound consent
  aliases, and explicit decoder severity for producer advisories.
- Added 709 independently authored expansion golden cases, including eight
  forced-selection discriminator boundaries. The inventory now contains 159
  vendor packs across 85 vendors, 5,147 field contracts and 526 assertions.

### Fixed

- Preserve opaque Amplitude user agents, exact reserved event names, and
  backwards-compatible AppsFlyer events without an Android OS version.
- Prevent query/form aliases from replacing path identifiers, fragment text
  from supplying query selectors, and Basic-auth spacing from leaking decoded
  credentials in findings.
- Compare native JSON numeric sentinels exactly while preserving literal URL
  values. Validate every canonical or aliased consent carrier, preserving its
  original field and preventing malformed carriers from hiding behind aliases.

Compressed/multipart bodies, native bulk parameter coercions, parser depth,
account state and unavailable source material remain explicit coverage limits.

Local verification passes 442 workspace tests, Clippy with warnings denied,
and npm smoke tests. All 28,104 native/WASM report comparisons pass across the
released, pre-expansion and expanded engines: 27,615 full-corpus comparisons
plus 489 single-entry controls. The 701 automatically selected expansion cases
all satisfy their authored oracles, with 103 gaining error detection, one clearing a prior
error and zero oracle regressions. The eight forced-selection cases pass in the
workspace golden suite. Earlier HTTP-depth fixture results remain recorded in
the audit baseline.

A fresh full D1 replay of 8,504 unchanged stored artifacts increases vendor-pack
selection from 3,055 to 4,365, with no selection losses or engine exceptions.
Released 0.32.0 and pre-expansion 0.33.0 have identical D1 finding and selection
profiles. The candidate adds 25 raw error findings: 24 source-supported empty
IAS session identifiers and one Nielsen finding caused by ingestion redaction.
The redacted case contributes no supported customer-error gain. This snapshot
contains no complete HTTP captures or remote acceptance labels. All 239 initially
uncovered host profiles and one JSON bucket have explicit dispositions; host
triage alone does not establish a completed source review.

## 0.32.0 - 2026-10-08

### Added

- Expanded destination validation to 137 packs across 79 vendors, including
  separate Adobe Audience Manager DCS ID/event and Nielsen configuration packs.
- Added native JSON types, exact numeric and monetary bounds, conditional field
  families, scoped batch and slot rules, identifier alternatives, encoded body
  contracts, fixed-clock timestamp windows, and destination-specific consent checks.
- Added TCF variable-section and policy checks, all 21 published US GPP layouts,
  Google Additional Consent validation, and dated currency/language registries.
- Added per-pack source inventories, explicit remaining coverage limits, frozen
  source-target fixtures, and CI checks for stale review evidence and references.

### Changed

- Vendor manifests now contain 4,205 field contracts and 469 cross-field
  assertions. The prior review baseline contained 1,419 contracts and 213 assertions.
- `BodySpecs::One` contains `Box<BodySpec>`. Rust struct constructors must wrap
  the spec in `Box::new`; JSON manifest representation is unchanged.

### Fixed

- Corrected vendor routing, cross-batch alias leakage, literal JSON member-path
  collisions, malformed Unicode escape panics, privacy-context leakage, and
  false errors caused by unknown macro lengths and values.
- Recognize named `{NAME}` tracking placeholders. D1 replay exposed a false
  literal IP error for `{SA_IP_ADDRESS}` on a OneLink impression template.

## 0.31.12 - 2026-10-04

### Added

- Added visible package ownership metadata and an official MCP Registry manifest
  for the `pixellint-mcp` Cargo server.

## 0.31.11 - 2026-09-30

### Added

- `vast` artifacts check `[TOKEN]` against the IAB VAST macro table:
  `core.macro.vast_unknown`, `core.macro.vast_lowercase`, and
  `core.macro.vast_deprecated` for `[CONTENTPLAYHEAD]` and `[MEDIAPLAYHEAD]`.
- Macro delimiters `%%NAME%%`, `!!NAME!!`, and `[%NAME%]`, so a fired URL and
  the privacy-signal skip see them. `core.macro.broken_delimiter` warns on
  `!!NAME!` and on a bare `FT_NAME` query value.

### Changed

- A `vast` tracker that pairs IAB `[MACRO]` with `${MACRO}` no longer warns
  `core.macro.mixed_syntax`.
- A query value that is already a macro is left raw. Percent-decoding was
  eating `%` plus two hex digits inside `%%CACHEBUSTER%%`, `[%ADID%]`, and
  `%%DEVICEUA%%`, so those `gdpr` values raised `core.privacy.gdpr_invalid`.

## 0.31.10 - 2026-09-22

### Added

- `vendor/heap-account-properties`, covering POST `/api/add_account_properties`:
  required `app_id`, non-empty `account_id` on a single update, and required
  `accounts[].account_id` on bulk rows from the published OpenAPI table. Track
  stays `vendor/heap-track`. Add user properties stays
  `vendor/heap-user-properties`. Quora CAPI now matches `conversion.event_name`
  or `conversion.click_id`, so a Heap `account_id` payload is not claimed.

### Changed

- Pinterest tag type-checks `viewcontent` plus leftover event-data query keys
  from the published table: `ed[order_id]`, `ed[promo_code]`, `ed[property]`,
  `ed[search_query]`, `ed[video_title]`, `ed[lead_type]`, and line-item
  `product_name` / `product_id` / `product_category` / `product_variant_id` /
  `product_variant` / `product_brand`.
- Meta Pixel type-checks leftover object-property query keys from the
  published pixel table: numeric `cd[value]`, `cd[content_name]`,
  `cd[content_category]`, `cd[content_ids]`, `cd[content_type]`
  (`product` / `product_group`), integer `cd[num_items]`,
  `cd[search_string]`, numeric `cd[predicted_ltv]`, and image-tag `eid`.
- Plausible Events API type-checks leftover body fields from the published
  table: non-empty `referrer`, ISO 4217 `revenue.currency` with numeric
  `revenue.amount`, boolean `interactive`, and rejects `data:` page URLs.
- Matomo Tracking API type-checks leftover query keys from the published
  table: absolute `urlref`, non-empty `uid`, `res` as `WIDTHxHEIGHT`, integer
  local time `h` / `m` / `s`, `cookie` / `new_visit` / `ping` as `1`, six-character
  `pv_id`, site-search `search` / `search_count`, and numeric `revenue`.
- `validate_many` groups by borrowed kind and trimmed text, so duplicate rows
  do not allocate a dedupe-key string, and the unique URL moves into
  `validate` instead of cloning first.
- `validate_many` defers dummy occurrences until emit, so a duplicate-heavy
  URL list does not allocate an `ArtifactOccurrence` per row during grouping.
- Matomo Tracking API type-checks leftover plugin flags (`fla`, `java`, `dir`,
  `qt`, `realp`, `pdf`, `wma`, `gears`, `ag` as `1`), content `c_n` / `c_p` /
  `c_t` / `c_i` (an interaction needs a name), JSON `ec_items`, and numeric
  `ec_st` / `ec_tx` / `ec_sh` / `ec_dt`.
- Matomo Tracking API type-checks product-view `_pkc` / `_pks` / `_pkn` /
  numeric `_pkp`, page-performance `pf_*` timings in milliseconds, and
  absolute `link` / `download` URLs.
- Matomo Tracking API type-checks leftover site-search `search_cat`,
  user-agent `ua`, Accept-Language `lang`, charset `cs`, campaign
  `_rcn` / `_rck`, and `ca=1` (forbidden with `ping=1`).
- Matomo Tracking API type-checks leftover JSON `_cvar` / `cvar` /
  `uadata`, `recMode` `1`/`2` (bot-only requires `ua`), `bots=1`
  (forbidden with `recMode`), and integer `http_status` / `bw_bytes`.
- Matomo Tracking API type-checks leftover Crash Analytics query keys from
  the published table: non-empty `cra` (requires `ca=1`), `cra_st` /
  `cra_ct` / `cra_tp` / `cra_ru`, and integer `cra_rl` / `cra_rc`.
- Parse.ly collect type-checks leftover default beacon keys from the
  published tracker table: integer `rand` / `plid` / `sid` / `sts` /
  `slts` / `pvid` / `inc`, absolute or blank `urlref` / `sref`, absolute
  `surl`, `screen` as `WxH|availWxavailH|depth`, JSON `data`, ISO 8601
  `date`, and `action` as `pageview` / `heartbeat` / `videostart` /
  `vheartbeat` / `conversion` / `custom`.

- Body finding field paths and fallback targets are built only when a contract
  fires, so a clean CAPI batch does not allocate one finding string per event.

- Mixpanel `/track` type-checks SDK default properties when present: absolute
  `$current_url` and `$referrer`, non-empty `mp_lib`, `$lib_version`,
  `$device_id`, and `$user_id`, and integer `$screen_height` / `$screen_width`
  from the published default-property table.
- Reddit CAPI v3 type-checks `metadata.item_count`, product `id` / `name` /
  `category` / `quantity` / `item_price`, screen dimensions, Limited Data Use
  `modes` plus required country, and custom event names at most 64 characters.
- LinkedIn CAPI type-checks `userInfo` first and last names (plain or SHA-256
  hex), `companyName`, `title`, two-letter `countryCode`, `externalIds`, and
  `SHA256_IP_ADDRESS` as an `idType`.
- X conversion API type-checks `value`, `number_items`, `description`, and
  contents `content_id`, `content_name`, `content_type`, `content_price`,
  `num_items`, and `content_group_id` from the published conversion object.
- Validate builds finding strings only when a contract fires, sizes the
  parameter vec from the separator count, skips matrix extraction on paths
  with no `=`, and percent-decodes into the existing buffer when the bytes
  are already UTF-8.
- RudderStack Pixel API type-checks page `name`, library name and version,
  platform, locale, user agent, integer screen size, and `context.page` path,
  title, URL, and referrer. HTTP track payloads type-check `name`,
  `context.library.name`, numeric `properties.revenue`, and page
  `properties.path` / `properties.title` from the published samples.
- Amplitude HTTP V2 type-checks purchase `price`, integer `quantity`,
  `productId`, `revenueType`, location, `event_id`, app version, platform,
  country, language, and UUID `idfa` / `idfv` / `adid`. Placeholder
  identifiers Amplitude documents as 400 (`anonymous`, `undefined`,
  `unknown`, `lmy47d`, all-zero UUID) are rejected.
- Nextdoor CAPI type-checks hashed customer PII (`first_name`, `last_name`,
  date of birth, address, `gender`), `external_id`, `custom.order_id`,
  `product_context` id / name / quantity / item_price, app `app_id` /
  `platform` / version / ATT, Limited Data Use country and state codes,
  and `delivery_optimization`. App events require `app.app_id`.
- OpenAI CAPI type-checks `contents[].variant_dict` as a non-empty object of
  string pairs from the published Content table.
- JSON parse borrows unescaped strings, numbers, and literals from the
  artifact, and stores each field path once. Synth CAPI 1000-event batch
  p50 27.2ms to 26.3ms (n=5 protocol).
- Taboola S2S postbacks reject `click_id`. Taboola documents the query key as
  `click-id`, exactly, and says another spelling records no conversion.
- impact.com Conversions API type-checks item extras `ItemText1`–`ItemText10`,
  `ItemNumeric1`–`ItemNumeric10`, `ItemDate1`–`ItemDate10`, and
  `ItemMoney1`–`ItemMoney3` from the published conversion item table.
- Meta Conversions API type-checks `custom_data` product fields (`content_ids`,
  `content_type`, contents `id` / `quantity` / `item_price` /
  `delivery_category`, order-level `delivery_category`, `num_items`,
  `order_id`, `search_string`, `predicted_ltv`, numeric `value`) and
  `referrer_url` from the published Graph events tables.
- Google Ads click conversion uploads type-check `orderId`,
  `conversionEnvironment`, `customerType`, `consent.adUserData`, cart
  `merchantId` / feed codes / item `productId` / `quantity` / `unitPrice`,
  custom variables, and external attribution credit from the published
  ClickConversion table.
- Host-index lookup stores plugin slots instead of cloning rulepack ids per
  host, and directory lookup skips a second lowercase copy when the prepared
  host is already ASCII lowercase.
- Mixpanel `/import` type-checks SDK default properties when present: absolute
  `$current_url` and `$referrer`, non-empty `mp_lib`, `$lib_version`,
  `$device_id`, and `$user_id`, integer `$screen_height` / `$screen_width`,
  GeoIP `$city` / `$region`, and 2-letter `mp_country_code`.
- Heap `/api/track` type-checks top-level `session_id` when present.
- Microsoft UET type-checks custom-event `items` as a JSON array, and
  ecommerce `ecomm_pagetype`, `ecomm_prodid`, `ecomm_totalvalue`, and
  `ecomm_query` from the published event examples.

## 0.31.9 - 2026-09-20

### Added

- `vendor/quora-conversions-api`, covering POST `/ads/v0/conversion`: required
  `account_id` and `conversion.event_name` from the documented PixelCategory
  set, recommended `click_id` (`qclid`), and optional `event_id`, `value`,
  `timestamp`, and device fields from Quora's Conversion API tag. Browser
  pixels on `q.quora.com` stay directory-only. LinkedIn CAPI now matches on
  `conversionHappenedAt` rather than a nested `conversion` object, so the two
  packs do not claim each other's payloads.
- `vendor/criteo-retail-media`, covering GET `/delivery/retailmedia` on
  `d.us.criteo.com` and `d.eu.criteo.com`: required `criteo-partner-id`,
  `retailer-visitor-id`, `page-id`, and `event-type` from the published
  Delivery API table, SHA-256 `email`, organic `addToCart` fields, and
  `trackTransaction` order fields. The OneTag loader stays `vendor/criteo`.

### Changed

- `Engine::default` builds the host index once after every builtin pack is
  registered, instead of rebuilding it on each insert.
- Adform tracking tags type-check click index `C`. Query strings that mix `&`
  and `;` are readable via `param_style: query_semicolon`, so `bn` is the
  banner ID instead of the whole semicolon tail.
- Floodlight activity tags type-check in-app `dc_rdid` as an unhashed IDFA or
  AdID, and COPPA `tag_for_child_directed_treatment` as `0` or `1`. Generated
  empty slots stay allowed.
- LinkedIn image pixels type-check Path to Conversion `oid` and conversion
  match `url` from the published collect query table.
- Reddit Pixel Custom events require `m.customEventName` (the generated query
  spelling of `customEventName`), at most 64 characters. Empty slots on
  standard events stay allowed. `m.value` stays unpublished.
- `validate_many` keeps one copy of an already-trimmed URL in the dedupe group
  and moves strings into the result instead of cloning them again at emit.
- X website tag pixels match `analytics.x.com` and `t.co/i/adsct` as well as
  `analytics.twitter.com`, and type-check click ID `twclid` from the published
  conversion matching table.
- Taboola unip event pixels type-check dynamic `revenue`, `currency`,
  `quantity`, and `orderid` from the published conversion-value table. The
  `tfa.js` loader stays account ID only.
- Outbrain conversion pixels match `/unifiedPixel` as well as `/pixel`, and
  type-check `orderValue`, `orderId`, and `currency` from the published
  dynamic-value table.
- Cheap URL scan covers extra slashes on http(s) pixels (`https:///host/path`)
  and empty ports (`https://host:/path`) without `Url::parse`. Core reuses that
  parse on typical pixels instead of parsing the same URL again.
- Snap Conversions API events type-check unhashed `sc_click_id`, `sc_cookie1`,
  `madid`, and `idfv`, plus optional `event_id` and `custom_data.order_id` from
  the published parameter table.
- TikTok Events API 1.0 track payloads type-check unhashed click ID
  `context.ad.callback` and `_ttp` cookie `context.user.ttp`, and require
  `context.page.url` and `referrer` to be absolute URLs when present.
- TikTok Events API 1.0 type-checks `properties.contents[]` item `content_id`,
  `content_type` (`product` or `product_group`), `quantity`, unit `price`,
  `content_name`, `content_category`, and `status` from the official SDK.
  `content_type` is not contracted on `properties`. `status` has no enumerated
  values.
- Segment HTTP Tracking API calls type-check unhashed `context.userAgent`,
  require `context.page.url` to be an absolute URL when present, and check
  reserved `properties.currency` as a three-letter ISO 4217 code.
- PostHog capture requires `properties.$survey_id` on `survey sent`,
  `survey shown`, and `survey dismissed`, and type-checks `$current_url`,
  `$session_id`, and `$screen_name` when present. `$current_url` may be a path.
- Query and body parameter checks borrow names and values from the artifact
  instead of copying them, and rule checks no longer clone the live param list.
  Directory attribution borrows the prepared host instead of cloning it first.
- Braze `/users/track` type-checks optional `app_id`, requires `alias_name` and
  `alias_label` on a `user_alias` object (at most 236 bytes), and contracts
  `attributes[]` identifiers plus `gender`, `email_subscribe`, `push_subscribe`,
  and `dob` from the published user attributes table.
- Yahoo Conversion API events type-check optional `eventId`, `actionSourceUrl`,
  two-letter `country`, partner `pxid` as `sourceId:value`, unhashed
  `userData.ip_address` and `userAgent`, and numeric `eventData.price`.
- Klaviyo Create Event requires nested `metric` and `profile` resource types,
  type-checks `locale`, `image`, `anonymous_id`, and `_kx`, and rejects hashed
  email and `location.ip`.
- AppsFlyer S2S in-app events type-check `idfv` and `oaid` as UUIDs,
  `fb_login_id` as digits, `customer_user_id`, `bundleIdentifier`, and
  `app_version_name` when present, and boolean flags on
  `consent_data.manual`.
- Branch Events API type-checks `content_items` `$content_schema` and
  `$condition` enums, `$og_image_url`, numeric `shipping` and `tax`,
  two-letter `user_data.country`, `advertising_ids.oaid` as a UUID, and
  boolean DMA and limit-ad-tracking flags. `$product_category` stays
  unformatted because Branch's table and sample payloads disagree.
- Microsoft Advertising CAPI type-checks `referrerUrl`, ecommerce
  `pageType`, `items[]` id/quantity/price, `ecommTotalValue`,
  `transactionId`, hotel check-in dates and prices, and boolean
  `continueOnValidationError`.
- Auto-mode plugin selection looks up the host-index shortlist instead of
  walking every registered pack and hashing candidate ids.
- Core URL checks reuse the prepared macro scan and inspect the http(s)
  scheme prefix instead of lowercasing the whole artifact.
- Adobe Edge Network type-checks `web.webPageDetails` URL, name, site
  section, and home/error flags, `web.webInteraction` type, URL, and
  link-click value, plus query `requestId` and boolean `silent`.
- Segment HTTP Tracking API calls type-check `context.locale`, reserved
  numeric `properties.revenue` and `properties.value`, and page
  `properties.url` as an absolute URL. Currency stays optional; page `name`
  stays unrequired.
- TikTok Events API 2.0 type-checks unhashed `user.ttp`, `page.referrer` as
  an absolute URL, numeric `properties.value`, `properties.content_type`
  (`product` or `product_group`), contents `content_id` and unit `price`,
  and `user.locale`. Contents `quantity` stays off the published table.
- Snap Conversions API Dynamic Ads type-check numeric `custom_data.value`,
  Snap's documented currency subset, `content_type` (`product` or
  `product_group`), `content_ids`, `num_items`, and contents `id`,
  `quantity`, and unit `item_price`. Travel ads type-check `checkin_date`,
  IATA origin and destination airports, and integer `num_adults`,
  `num_children`, and `num_infants`. Dynamic Ads also type-check
  `content_name`, `content_category`, `search_string`, and `predicted_ltv`.
  `extinfo` stays unexpanded.
- Query and matrix parameters are split once per `validate` and reused by
  core privacy checks and the matching vendor pack.
- Adjust S2S events type-check `idfv` as an uppercase UUID, `android_id`
  lowercase without hyphens, MD5/SHA1 Android ID and IMEI hashes, `meid`
  uppercase, and URL-encoded JSON `callback_params` / `partner_params`.
- Kochava post-install events require at least one identifier in
  `device_ids` (`idfa`, `idfv`, `adid`, or `android_id`), type-check
  `event_data.sum` as a number, and check ATT `att_detail` against
  `authorized`, `denied`, `notDetermined`, and `restricted`.
- Singular S2S EVENT type-checks V1 advertising IDs as UUIDs, requires a
  device identifier (`sdid` or a V1 ID), numeric `amt` with `cur`,
  `ll_CC` locale, ATT status 0 to 3, and a country code when `use_ip=true`.
- Cheap-scan borrows scheme, host, and path from the artifact when they are
  already ASCII lowercase, instead of copying them on every typical pixel.
- Pinterest Conversions API type-checks product `custom_data`: `content_ids`,
  `content_name`, `content_category`, `content_brand`, integer `num_items`,
  `order_id`, `search_string`, `opt_out_type` (`ldp`), numeric `value`, and
  contents `id`, `item_name`, `item_category`, `item_brand`, unit `item_price`,
  and integer `quantity`.

## 0.31.8 - 2026-09-19

### Added

- In-process load benchmark (`pixellint-bench`) over the golden corpus,
  D1-shaped synthetic pixels, and huge `validate-many` batches. See
  [bench/README.md](bench/README.md).
- Engine coverage tests that lock plugin selection, host and JSON matching,
  `validate_many` equivalence, and error paths against an independent
  `supports()` scan of every golden fixture.

### Changed

- `Engine::validate` shortlists vendor packs by host (and JSON shape), parses
  the artifact URL or JSON body once, and reuses that work in `supports` and
  `validate`. Matcher hosts are lowercased at compile time. Directory lookup
  uses a host map. Parameter percent-decoding skips allocation when there is
  nothing to decode.

## 0.31.7 - 2026-09-19

### Changed

- Same-hop vendor packs now contract more of their published HTTP tables.
  Microsoft UET type-checks travel `flight_destid`, `flight_originid`,
  `flight_pagetype`, `flight_startdate`, `flight_enddate`, and numeric
  `flight_totalvalue`. Google Ad Manager type-checks `aconp`, `dth`, `hl`,
  `givn`, `omid_p`, and `sdk_apis`. The `items` array stays out until Microsoft
  documents an HTTP encoding.

## 0.31.6 - 2026-09-18

### Changed

- Same-hop vendor packs now contract more of their published HTTP tables.
  Xandr conversion pixels type-check `seg` and `remove` as comma-separated
  integer segment IDs. Xandr SSPX type-checks `other` and the same
  letters-and-numbers `order_id` limit as the browser pixel. Microsoft UET
  type-checks `msclkid`, pageLoad `kl` and `tw`, and custom-event `pagetype`,
  `prodid`, `search_term`, `ecomm_category`, and `transaction_id`.

## 0.31.5 - 2026-09-18

### Added

- `vendor/awin-basket`, covering `www.awin1.com/basket.php` and
  `zenaps.com/basket.php`: required `product_line` in the published `AW:P|...`
  product-row shape.

### Changed

- Same-hop vendor packs now contract more of their published HTTP tables.
  Awin fall-back pixels type-check product-level `bd[n]` rows and custom `pN`
  keys, and accept pipe-delimited commission `parts`. impact.com conversions
  type-check `OrderDiscount` and `ItemSkuN` / `ItemNameN` / `ItemCategoryN` /
  `ItemQuantityN` / `ItemSubTotalN`, and require `EventCode` when `AppPackage`
  is present.

## 0.31.4 - 2026-09-18

### Changed

- Same-hop vendor packs now contract more of their published HTTP tables.
  Partnerize conversion paths read colon-delimited path segments, including
  basket `[category/sku/value/quantity]` containers, and type-check country,
  customertype, fulfilment dates, device, context, and a raw email in any
  segment. Pinterest image tags type-check hashed `pd[em]` and
  `pd[external_id]`, `ed[event_id]`, and line-item price and quantity. Meta
  Pixel Advanced Matching type-checks hashed `ge`, `db`, `ct`, `st`, `zp`,
  and `country`. Adobe Analytics link hits (`pe=lnk_o`, `lnk_d`, or `lnk_e`)
  require `pev1` and `pev2`.
- `param_style: colon_path` reads `/key:value/` path segments, including
  Partnerize basket containers wrapped in `[...]`.

## 0.31.3 - 2026-09-17

### Changed

- Same-hop vendor packs now contract more of their published HTTP tables.
  Kochava post-install events require `kochava_device_id`, a device IP, a
  device user agent, and a `device_ver` key (empty is allowed), accepting those
  device fields at the root or inside `data`. Currency is ISO 4217 when
  present, and a hashed IP or user agent is an error. GA4 Measurement Protocol
  events recommend `session_id` and `engagement_time_msec`, type-check
  `validation_behavior` and `user_location.country_id`, reject a hashed
  `ip_override`, and forbid the reserved `user_properties.user_id` name.
  Awin conversion pixels type-check `amount` as a dot-decimal float and
  `parts` as `{group}:{amount}`, require `cks` when `tt=ss`, and accept
  `customeracquisition` only as `NEW` or `RETURNING`. Mixpanel `/import`
  type-checks `$insert_id` as at most 36 alphanumeric or hyphen characters,
  rejects Mixpanel's published placeholder identifiers, allows an empty
  `distinct_id`, and rejects a hashed `ip`. Branch Events API type-checks
  `event_data.currency` and `event_data.revenue` when present, rejects a
  hashed user agent, and requires DMA consent fields when `dma_eea` is true.
  Adjust S2S events type-check `ip_address` as IPv4, require `revenue` with
  `currency`, and reject a hashed user agent. impact.com conversions require
  `EventDate` (ISO 8601 or `NOW`) and at least one attribution key, reject a
  plaintext email as `CustomerId`, and reject a hashed `IpAddress`. Google Ads
  click uploads require `conversionValue` with `currencyCode` and reject a
  hashed `userIpAddress`. Microsoft Advertising CAPI type-checks `pageLoadId`
  as a UUID and `adStorageConsent` as `G` or `D`, requires `customData.value`
  with `currency`, and rejects a hashed IP or user agent. Amplitude HTTP V2
  rejects reserved `[Amplitude]` event names (`$identify` is allowed),
  type-checks `revenue`, uppercase ISO 4217 `currency`, and `session_id`
  (including `-1`), and rejects a hashed `ip` or `user_agent` (`$remote` is
  allowed). Mixpanel `/track` type-checks query `ip`, `verbose`, and `img` as
  `0` or `1`, and rejects a hashed `properties.ip`. Nextdoor CAPI type-checks
  `custom.order_value` as ISO 4217 then amount, requires a user agent on
  website events, type-checks `delivery_category`, and rejects a hashed IP or
  user agent. Klaviyo Create Event requires `properties`, type-checks metric
  names under 128 characters, ISO 8601 `time`, E.164 phone, and `value` with
  `value_currency`. Braze `/users/track` accepts only one primary identifier
  per object, type-checks purchase `price` and `quantity` (1 through 100), and
  forbids reserved property names such as `time`. PostHog capture accepts
  `distinct_id` at the top level or in `properties`, caps it at 200 characters,
  type-checks `historical_migration`, requires `alias` on `$create_alias` and
  group fields on `$groupidentify`, and rejects a hashed `$ip`. Google Ads
  call uploads require `conversionValue` with `currencyCode` and type-check
  `consent.adUserData`. Heap server-side track caps `event` at 1024 characters
  and `identity` at 255, type-checks numeric `user_id`, and forbids reserved
  keys inside `properties`. AppsFlyer S2S requires `eventValue` (empty is
  allowed), type-checks `att` as 0 through 3, UUID `advertising_id` and `idfa`,
  boolean `aie`, and `app_type` as `app_clip`. Google Ads conversion
  adjustments require `conversionDateTime` with `gclid`, type-check numeric
  `adjustedValue`, and forbid that value on `RETRACTION`. Segment and
  RudderStack batch `group` needs `groupId`, `alias` needs `previousId`, and a
  hashed `context.ip` is an error. Segment also caps `messageId` under 100
  characters. Mixpanel `/engage` type-checks `$time` as seconds since epoch and
  rejects a hashed `$ip`.
- `forbid_value_pattern` now inspects values that look like `[macros]`, so
  reserved Amplitude event names are not skipped.

## 0.31.2 - 2026-09-17

### Changed

- Same-hop vendor packs now contract more of their published HTTP tables.
  Floodlight sales tags type-check `qty` as an integer of 1 or more and `cost`
  as a number, and require the pair together. Chartbeat recommends `p`, `d`,
  and `t` from the QA ping key table. Parse.ly collect requires `url`. Nielsen
  DCR cfg requires `apn` and `sfcode` from the initialize table. FreeWheel
  checks `caid`, `asid`, and `flag` when present. Adobe Analytics warns when a
  beacon has neither `pageName` nor `g`. Yahoo Dot accepts `projectId` as the
  JavaScript twin of `a`.
- `vendor/microsoft-uet` now follows Microsoft's published UET parameter table:
  required `ti`, `ver`, `evt` (`pageLoad` or `custom`), `mid`, and 6-digit
  `rn`; recommended `p` and `msclkid`; `ec`/`ea`/`el`/`ev` forbidden on
  `pageLoad`. Evidence level is `official_vendor`.
- Host-less JSON matching no longer claims SKAd-shaped `{ts, bundle, ver}` as
  ID5, AppsFlyer `{app_id, eventName}` as Heap identify or user-properties, or
  Meta `{event_name, user_data}` as Intercom. Meta CAPI also claims a flat
  event object, not only `data[]`. Yahoo CAPI requires `userData` on the batch
  array.

## 0.31.1 - 2026-09-15

### Changed

- Same-hop vendor packs now contract more of their published HTTP tables.
  Campaign Manager 360 tracking ads check `dc_lat`, `tfua`, and
  `tag_for_child_directed_treatment` as `0` or `1`, and generated empty slots
  stay quiet. Google Ads conversion pixels format-check `value` as a number
  with no currency symbol or comma. Xandr conversion pixels check `order_id`
  as letters and numbers up to 36 characters, `other` up to 20, and `redir`
  as a URL. Quantcast Measure checks `labels`, `orderid`, `revenue`, and
  `url` when present.

## 0.31.0 - 2026-09-15

### Added

- `vendor/doubleverify-event`, covering DoubleVerify video quartile and
  player-event beacons on `tps.doubleverify.com/event.png` and
  `tpsc-video-*.doubleverify.com/event.png`: required `vstevt`, and `dup`
  when present. Impression `visit.jpg` hops stay `vendor/doubleverify`.
  Amazon-hosted `/dv/` hops stay `vendor/amazon-vfw`.

### Changed

- `vendor/google-ad-manager` now contracts the rest of Google's published
  VAST ad tag table on `/gampad/ads`: required `sz`, `output`, `env`,
  `gdfp_req`, and `correlator`, recommended `description_url`, and the
  documented programmatic and player fields when present. `pagead/` and
  `pcs/view` stay directory-only.
- `vendor/amazon-vfw` checks `ctx`, `cmp`, `plc`, and `sid` when present on
  Firefly `/dv/` hops. Generated `/dv/proxy` tags send those names from the
  same `dvparams` Google documents on DoubleVerify wrappers.
- `vendor/doubleverify` checks `vstevt` when present on `visit.jpg`.

## 0.30.3 - 2026-09-13

### Changed

- Same-hop vendor packs now contract more of their published HTTP tables.
  OpenAI image tag and Conversions API check event-to-data-shape pairing,
  `contents`/`plan_id` availability per shape, `custom_event_name` omitted on
  standard events, custom name charset, money fields, `oppref`, and unhashed
  email on the image query. CAPI also checks `opt_out`, `validate_only`, item
  `contents[]`, geographic match keys, empty `user`, GAID (including all-zero),
  `obref`, IP, hashed plaintext on geo/`user_agent`, and lowercase SHA-256 hex.
  `value_when` rules require a present field to carry a documented value.
  `forbidden_when_value` rules reject a present field when another field carries
  a documented value. Adobe Analytics checks `ch`, `pev1`, and `pev2` when
  present. Adobe Web SDK flags an empty `xdm.identityMap`. Matomo flags an
  empty `e_n`. GA4 Measurement Protocol checks `consent.ad_user_data` and
  `consent.ad_personalization` as `GRANTED` or `DENIED`. Alternative JSON
  envelopes pick the first scope that is present, so Adobe collect `events[]`
  is contracted rather than skipped for a missing interact `event` key.

## 0.30.2 - 2026-09-13

### Changed

- Parameter contracts can set `name_pattern` so a family of present keys shares
  one empty/format check. Floodlight covers `u1`–`u100`. Adobe Analytics covers
  `c1`–`c75`, `v1`–`v250`, `l1`–`l3`, and `xact`. Matomo covers `dimension1`–
  `dimension999`. Pinterest tag checkout and add-to-cart expect `ed[value]` and
  `ed[currency]`. Kochava `action` is `event`. GA4 Measurement Protocol checks
  `user_id` when present and requires ecommerce fields on `view_cart` and
  `add_payment_info`.

## 0.30.1 - 2026-09-13

### Changed

- Same-hop vendor packs now contract more of their published HTTP tables.
  Adobe Analytics checks `cc`, `referrer`, `purchaseID`, `vid`, `v0`/`campaign`,
  `pageType`/`gt`, and `server`/`sv` when present. Floodlight checks `npa` and
  `tfua` as `0` or `1`. Google Ads conversion pixels check `currency_code` and
  `ord`. Matomo recommends `rand` and `apiv=1`, and format-checks `e_v` and
  `cid`. Snap CAPI requires value and currency on `PURCHASE`. Pinterest CAPI
  warns when `checkout` omits value or currency. GA4 Measurement Protocol
  requires ecommerce fields on `view_item` and `add_to_wishlist`. Parameter
  contracts can set `allow_empty` so a blank Floodlight `npa`/`tfua` slot is
  not reported.

## 0.30.0 - 2026-09-12

### Added

- `--directory-file` and `Engine::merge_directory`, so a community or private
  overlay can attribute extra hosts without replacing the built-in directory.
  A host the built-in file already claims is rejected. CONTRIBUTING documents
  runtime overlays and first-party PRs to `build-directory.py`.

## 0.29.0 - 2026-09-12

### Added

- `Engine::validate_many` and `pixellint validate-many`, wrapping extracted
  artifacts into the document result in `docs/MULTI_ARTIFACT_SCHEMA.md`.
  Identical URLs validate once. Occurrences stay attached. Core still does not
  parse VAST, HTML, or GTM. A JSON array of URL strings is a `list`. npm
  `validateMany` wraps the same engine. MCP `validate_document` is still later.

## 0.28.0 - 2026-09-12

### Added

- `vendor/freewheel`, covering FreeWheel GET ad requests on
  `*.v.fwmrm.net/ad/g/`: required `nw`, one of `csid` or `ssid`, and
  recommended `prof`. FreeWheel documents `setNetwork` as required and
  `setServer` as `/ad/g/1`. Uplynk documents the constructed GET table.
  Slot sections after a semicolon, `/ad/p/`, StickyAds
  `cdn.stickyadstv.com`, impression hops, and RTB are not contracted.

## 0.27.0 - 2026-09-12

### Added

- `vendor/doubleverify`, covering DoubleVerify impression beacons on
  `tps.doubleverify.com/visit.jpg` and `tpsc-video-*.doubleverify.com/visit.jpg`:
  required `ctx`, `cmp`, `plc`, and `sid`. Google documents those names on the
  generated wrapper as `dvparams`. OMID `dvtp_src.js`, RTB, VAST wrappers,
  and `event.png` quartiles are not contracted. Amazon-hosted `/dv/` hops
  stay `vendor/amazon-vfw`.

## 0.26.0 - 2026-09-12

### Changed

- `html`, `js`, and `gtm` are not validation kinds. CLI exit 2, MCP `-32602`,
  WASM throws. Extract tracking URLs, then `validate url`. Pixellint does
  not parse HTML, JavaScript, or GTM containers.
- `vendor/tiktok` matches only `/i18n/pixel/events.js` on
  `analytics.tiktok.com` and `analytics.us.tiktok.com`. Collect POST
  `/api/v2/pixel` is not contracted.
- `vendor/reddit`: `event` warns unless it is a documented standard name
  (PageVisit, Purchase, Custom, …).
- `vendor/linkedin`: `eventId` when present, from LinkedIn's dedup image URL.
- `vendor/x`: `p_id` expected `Twitter`; `tw_sale_amount` is a number with no
  `$`; `tw_order_quantity` is integer when present.

## 0.25.0 - 2026-09-11

### Added

- `vendor/iqm`, covering IQM Pixel conversion scripts on
  `pxl.iqm.com/i/pixel/{uuid}` and `pxl.stage.iqm.com/i/pixel/{uuid}`:
  required conversion ID in the path. IQM documents that generated
  snippet. Postback conversions are not contracted.
- `vendor/mediamath-mobile`, covering MediaMath mobile pixels on
  `pixel.mathtag.com/event/mob`: required integer `mt_adid` and
  `mt_id`, required `mt_uuid`, and `mt_idt` as `idfa`, `aaid`, or
  `waid`. SHA-256 `mt_exem` when present. Browser `/event/js` and
  `/event/img` stay `vendor/mediamath`. Cookie sync is not contracted.
- `vendor/trustarc-notice`, covering TrustArc CCM Advanced on
  `consent.trustarc.com/notice?domain=`: required `domain`. CCM Pro
  `/v2/notice/{cmId}` stays `vendor/trustarc`. `consent-st.trustarc.com`
  is not contracted.

## 0.24.0 - 2026-09-11

### Added

- `vendor/id5-ctv`, covering ID5 CTV S2S `api.id5-sync.com/gc/v1`:
  required `partner`, `ts`, `appid`, `ver`, `ip`, and `ua`. SHA-256
  `hem` when present. Mobile in-app `/ga/v1` stays `vendor/id5`.
  Cookie sync on `/i/` and `/s/` is not contracted.
- `vendor/nielsen-audit`, covering Nielsen ads audit pings on
  `audit.imrworldwide.com/cgi-bin/gn`: required `prd=audit`, `intid`,
  `sessionid`, `product`, and Unix `createtm`. DCR cfg stays
  `vendor/nielsen`. DCR measurement `/cgi-bin/gn` is not contracted.
- `vendor/flashtalking`, covering Flashtalking OneTag containers on
  `servedby.flashtalking.com/container/{advertiserId};{spotlightId};{spotlightGroupId};`:
  required integer path IDs. Tealium documents that generated snippet
  shape. Other Flashtalking hosts are not contracted.

## 0.23.0 - 2026-09-11

### Added

- `vendor/xandr`, covering Microsoft Monetize conversion pixels on
  `ib.adnxs.com/px` and `secure.adnxs.com/px`: required integer `id`,
  and `t` as `1` (JavaScript) or `2` (image). Numerical `value` when
  present. Cookie sync and RTB on the same hosts are not contracted.
- `vendor/xandr-sspx`, covering server-side conversion
  `sspx-router.adnxs.com/sspx` and `secure.adnxs.com/sspx`: required
  integer `id` and `sspdata`. Browser `/px` stays `vendor/xandr`.
- `vendor/kevel`, covering Kevel `e-{networkId}.adzerk.net/i.gif` and
  `/e.gif`: required shim `e` and signature `s`. Click redirects on
  `/r` are not contracted.
- `vendor/kantar`, covering Kantar
  `secure.insightexpressai.com/adServer/adServerESI.aspx`: required
  integer `bannerID`. ART19 documents the generated tag shape.

## 0.22.0 - 2026-09-11

### Added

- `vendor/google-ad-manager`, covering Ad Manager
  `pubads.g.doubleclick.net/gampad/ads` and
  `securepubads.g.doubleclick.net/gampad/ads`: required `iu` as
  `/network_code/.../ad_unit`. Floodlight stays `vendor/floodlight`.
- `vendor/trustarc`, covering CCM Pro
  `consent.trustarc.com/v2/notice/{cmId}`: required Consent Manager ID in
  the path. CCM Advanced `/notice?domain=` is not contracted.
- `vendor/id5`, covering mobile in-app S2S `api.id5-sync.com/ga/v1`:
  required `partner`, `ts`, `bundle`, `ver`, `ip`, and `ua`. SHA-256
  `hem` when present. Cookie sync on `/i/` and `/s/` is not contracted.
- `vendor/yahoo-conversions-api`, covering Standard CAPI
  `batch.datax.yahoo.com/v1/events/{pixelId}`: required integer pixel ID
  in the path, and `eventTs`, `eventName`, `actionSource`, and `userData`
  in the body, with at least one match key. Dot pixels stay
  `vendor/yahoo-dot`.

## 0.21.0 - 2026-09-11

### Added

- `vendor/didomi`, covering Didomi `sdk.privacy-center.org/{Public API Key}/loader.js`:
  required Public API Key in the path. Core and UI SDK files are not
  contracted.
- `vendor/lotame`, covering Lightning Tag
  `tags.crwdcntrl.net/lt/c/{clientId}/lt.min.js`: required integer client ID
  in the path. `bcp.crwdcntrl.net` stays directory-only.
- `vendor/ias`, covering IAS Signal display
  `pixel.adsafeprotected.com/rjss/st/{advertiserId}/{publisherId}/skeleton.js`:
  required integer advertiser and publisher IDs in the path.
- `vendor/ias-video`, covering IAS Signal video
  `unified.adsafeprotected.com/v2/{advertiserId}/{publisherId}`: the same two
  IDs. Display stays `vendor/ias`.
- `vendor/mediamath`, covering MathTag `pixel.mathtag.com/event/js` and
  `/event/img`: required integer `mt_id` and `mt_adid`. Hashed `mt_exem` /
  `mt_excl` when present. `sync.mathtag.com` stays directory-only.
- `vendor/oracle-bluekai`, covering `tags.bluekai.com/site/{siteId}` and
  `stags.bluekai.com/site/{siteId}`: required integer site ID. SHA-256
  `e_id_s` when present.

## 0.20.0 - 2026-09-11

### Added

- `vendor/adobe-ecid`, covering Adobe Visitor ID Service `dpm.demdex.net/id`:
  required `d_ver=2`, and either `d_orgid` to mint an ECID or `d_mid` to reuse
  one. Audience Manager `/event` stays directory-only.
- `vendor/heap-identify`, covering `heapanalytics.com/api/v1/identify`:
  required `app_id`, numeric SDK `user_id`, and `identity`. Track stays
  `vendor/heap-track`.
- `vendor/heap-user-properties`, covering
  `heapanalytics.com/api/add_user_properties`: required `app_id` and
  `identity`. `properties` is recommended. Bulk `users[]` is not contracted.
- `vendor/cookiebot`, covering `consent.cookiebot.com/uc.js`: recommended
  domain group `cbid` as a UUID. Cookiebot also accepts `data-cbid` on the
  script tag.
- `vendor/cookiebot-declaration`, covering `consent.cookiebot.com/{cbid}/cd.js`:
  required UUID in the path. The banner stays `vendor/cookiebot`.
- `vendor/onetrust`, covering
  `cdn.cookielaw.org/consent/{id}/OtAutoBlock.js`: required domain script ID
  in the path. `otSDKStub.js` with `data-domain-script` is not contracted.
- `vendor/zendesk`, covering `static.zdassets.com/ekr/snippet.js`: required
  widget `key`.
- `vendor/drift`, covering `js.driftt.com/include/{cacheWindow}/{embedId}.js`:
  required cache window and embed ID in the path.
- `vendor/mailchimp`, covering
  `chimpstatic.com/mcjs-connected/js/users/{user}/{site}.js`: required user
  hash and connected-site hash in the path.
- `vendor/pardot`, covering Account Engagement `pdt.js?aid=`: required
  integer account ID. Legacy `pd.js` stays unpacked.
- `vendor/nielsen`, covering DCR `secure-dcr.imrworldwide.com/cgi-bin/cfg`:
  required `apid`. Recommended `apn` and `sfcode` of `dcr` or `dcr-cert`.
- `vendor/ispot-conversion`, covering `pt.ispot.tv/v2/{TC-####-#}.gif`:
  required Site ID in the path. Recommended `type` for the conversion event.
  Impression GIFs stay `vendor/ispot`.

## 0.19.0 - 2026-09-11

### Added

- `vendor/tiktok-events-2`, covering Events API 2.0 `/event/track/`: required
  `event_source`, `event_source_id`, `data[].event`, and 10-digit
  `event_time`. Hashed `user.email`/`phone`/`external_id`. Revenue events
  need value and currency. Events 1.0 stays `vendor/tiktok-events-api`.
- `vendor/heap-track`, covering `heapanalytics.com/api/track`: required
  `app_id`, `event`, and exactly one of `identity` or `user_id`. The Heap.js 5
  loader stays `vendor/heap`.
- `vendor/intercom-events`, covering `api.intercom.io/events`: required
  `event_name`, 10-digit `created_at`, and a contact identifier. The Messenger
  loader stays `vendor/intercom`.
- `vendor/google-ads-call-conversions`, covering `UploadCallConversions`:
  required E.164 `callerId`, `callStartDateTime`, and `conversionDateTime`.
  Click uploads stay `vendor/google-ads-click-conversions`.
- `vendor/impact-conversions`, covering
  `api.impact.com/Advertisers/{AccountSID}/Conversions`: required `CampaignId`
  and one of `ActionTrackerId`/`EventTypeId`/`EventTypeCode`. The UTT loader
  stays `vendor/impact`.
- `vendor/yandex-watch`, covering `mc.yandex.ru/watch/{counter_id}`: required
  numeric tag ID in the path. Measurement Protocol stays
  `vendor/yandex-metrica`.
- `vendor/mixpanel-import`, covering Mixpanel `/import`: required `event`,
  `properties.time`, `properties.distinct_id`, and `$insert_id`. `/track`
  stays `vendor/mixpanel`.
- `vendor/adobe-web-sdk`, covering Edge Network `/interact` and `/collect`:
  required `datastreamId` and ISO 8601 `xdm.timestamp`. AppMeasurement
  `/b/ss/` stays `vendor/adobe-analytics`.
- `vendor/parsely-collect`, covering `p1.parsely.com` collect: required
  `idsite`, recommended `url` and `action`. The loader stays `vendor/parsely`.
- `vendor/awin-mastertag`, covering `www.dwin1.com/{advertiserId}.js`:
  required numeric advertiser ID in the path. Conversion pixels stay
  `vendor/awin`.
- `vendor/heap-classic`, covering `cdn.heapanalytics.com/js/heap-{appId}.js`:
  required numeric environment ID. Heap.js 5 stays `vendor/heap`.
- `vendor/google-ads-conversion-adjustments`, covering
  `UploadConversionAdjustments`: required `adjustmentType`,
  `adjustmentDateTime`, and `orderId` or `gclidDateTimePair.gclid`.
  `RESTATEMENT` needs `restatementValue.adjustedValue`. Click uploads stay
  `vendor/google-ads-click-conversions`.
- `vendor/taboola-s2s`, covering `trc.taboola.com/actions-handler/log/3/s2s-action`:
  required `click-id` and Realize `name`. `currency` is the documented
  three-letter list when present. The loader stays `vendor/taboola`.
- `vendor/taboola-s2s-bulk`, covering
  `trc.taboola.com/{account-id}/log/3/bulk-s2s-action`: required numeric
  account ID in the path, plus `actions[].click-id`, millisecond
  `timestamp`, and `name`. Single postbacks stay `vendor/taboola-s2s`.
- `vendor/cloudflare`, covering `static.cloudflareinsights.com/beacon.min.js`:
  recommended site `token` on the query. Automatic injection puts the token
  in `data-cf-beacon` instead.
- `vendor/mixpanel-engage`, covering Mixpanel `/engage`: required `$token`,
  `$distinct_id`, and one profile operation (`$set` and the rest). `/track`
  stays `vendor/mixpanel`.
- `vendor/mixpanel-groups`, covering Mixpanel `/groups`: required `$token`,
  `$group_key`, `$group_id`, and one group operation (`$set` and the rest).
  `/engage` stays `vendor/mixpanel-engage`.
- `vendor/liveramp-envelope`, covering
  `api.rlcdn.com/api/identity/v2/envelope`: required integer `pid`,
  identifier type `it` (`4` hashed email, `11` hashed phone, `15` custom ID),
  and nonempty `iv`. Cookie sync on `idsync.rlcdn.com` stays directory-only.
- `vendor/liveramp-envelope-refresh`, covering
  `api.rlcdn.com/api/identity/v2/envelope/refresh`: required integer `pid`,
  envelope type `it` (`19` ATS, `24` Meta-scoped), and envelope value `iv`.
  Retrieve stays `vendor/liveramp-envelope`.
- `vendor/amplitude-identify`, covering Amplitude `/identify`: required
  `api_key` and `identification`. HTTP V2 stays `vendor/amplitude`.
- `vendor/amplitude-group-identify`, covering Amplitude `/groupidentify`:
  required `api_key` and `identification`. User identify stays
  `vendor/amplitude-identify`.
- `vendor/taboola-unip`, covering Taboola `/log/3/unip` event pixels:
  required `en`. The `tfa.js` loader stays `vendor/taboola`.

### Changed

- `vendor/adobe-analytics` contracts Adobe's query-parameter table: `g` as
  a URL, nonempty `pageName`/`events`/`products`, `pe` as `lnk_o`/`lnk_d`/
  `lnk_e`/`tnt`, and `AQB` requiring `AQE`.
- `vendor/matomo` recommends `action_name`, `url`, and 16-hex `_id`. An event
  category without an action, or an order without `revenue`, is an error.
- `vendor/chartbeat` format-checks QA ping keys `p`, `d`, `t`, `g0`, `g1`,
  and `i` when they are present.
- `vendor/floodlight` format-checks `qty`, `cost`, `dc_lat`, and custom
  variables `u1`–`u20` when they are present.
- `vendor/meta` format-checks Advanced Matching `em`/`ph`/`fn`/`ln`/
  `external_id` as SHA-256 hex and `fbc`/`fbp` as `fb.N.timestamp.value`.
- `vendor/reddit-conversions-api` requires a match key, `custom_event_name`
  on `CUSTOM`, `event_source_url` on `WEBSITE` (warning), and
  `metadata.value` on `PURCHASE` (warning).
- `vendor/tiktok-events-api` warns when an event has no hashed identifier or
  IP, and errors when `CompletePayment` or `PlaceAnOrder` omits value and
  currency.
- `vendor/mixpanel` recommends `distinct_id` and `$insert_id`, and
  format-checks `time` as an integer. `/import` is now
  `vendor/mixpanel-import`.
- `vendor/google-ads-click-conversions` excludes `conversionAdjustments` so
  an adjustment payload is not also claimed as a click upload.

## 0.18.0 - 2026-09-11

### Added

- `vendor/microsoft-conversions-api`, covering Microsoft Advertising CAPI on
  `capi.uet.microsoft.com` `/v1/{tagId}/events`: required `eventType`,
  `eventTime` in seconds, `userData` with at least one identifier, and
  `eventSourceUrl` on `pageLoad`. Browser UET stays `vendor/microsoft-uet`.
- `vendor/nextdoor-conversions-api`, covering `/v2/api/conversions/track`:
  required `event_name`, `action_source`, `event_id`, `event_time_epoch`,
  `data_source_id`, and a `customer` match key. `action_source_url` on
  website events. `custom.order_value` on purchase.
- `vendor/partnerize`, covering `prf.hn/conversion`: required `campaign`,
  `clickref`, and ISO 4217 `currency` in colon-delimited path segments. The
  Performance Horizon loader stays directory-only.
- `vendor/chartbeat`, covering `ping.chartbeat.net/ping`: required site id
  `h` and numeric account UID `g`. `chartbeat.js` stays directory-only.
- `vendor/heap`, covering Heap.js 5 `heap_config.js` on `cdn.us.heap-api.com`
  and `cdn.eu.heap-api.com`: required numeric environment ID in the path.
  Classic `heap-{id}.js` stays directory-only.
- `vendor/microsoft-clarity`, covering `www.clarity.ms/tag/{projectId}`:
  required project ID in the path. Collect POSTs stay directory-only.
- `vendor/mouseflow`, covering `cdn.mouseflow.com/projects/{website_id}.js`:
  required website ID in the path.
- `vendor/intercom`, covering `widget.intercom.io/widget/{app_id}`: required
  workspace ID in the path. The IAM API host stays directory-only.

### Changed

- Vendor directory splits Microsoft by product: UET on `bat.bing.com`, CAPI
  on `capi.uet.microsoft.com`, and Clarity on `clarity.ms` pointing at
  `vendor/microsoft-clarity`.
- Heap directory row adds `heap-api.com` and points at `vendor/heap`.

## 0.17.2 - 2026-09-04

### Added

- `vendor/cm360-vast-event`, covering Campaign Manager VAST event pixels on
  `googlesyndication.com` `/ddm/activity`: required non-empty `dc_oe`. `eid1`
  is not contracted. Floodlight `src;type;cat;ord` and GAM `pagead` hops stay
  on their own packs or the directory.
- `vendor/amazon-vfw`, covering Amazon DSP Firefly DoubleVerify hops on
  `vfw.amazon-adsystem.com` `/dv/`: required `vstevt`. IAS `/ias/` hops on
  the same host stay directory-only.

### Changed

- Vendor directory splits Google and Amazon by product host group so
  `directory.no_rulepack_coverage` names the pack that actually covers sibling
  endpoints. GTM, Floodlight, Ads, Analytics, and Ad Manager are separate
  Google rows. Amazon Ad Tag, Firefly, and the remaining amazon-adsystem
  hosts are separate Amazon rows. GAM `pubads` / `googlesyndication` rows
  carry no pack pointer.
- Directory hosts for Adzerk, RTB SuperHub, Havas Edge, and Vault DCR.

## 0.17.1 - 2026-09-04

### Fixed

- Macro scanner no longer panics on non-ASCII bytes in a tracking URL
- Consent format rules skip the playground storage sentinel `REDACTED`, so a
  scrubbed `gdpr_consent` or `gpp` is not reported as a malformed TC or GPP
  string. `us_privacy=REDACTED` still warns that the deprecated param was
  present; it no longer claims the sentinel is a malformed USP string.

### Changed

- Vendor directory hosts from the 4 Sep 2026 D1 dump: Celtra, AdCanvas,
  Smartclip, Extreme Reach, XPLN, Connected Stories, IQM, Blis. Host extends
  for DoubleVerify `tpsc-video-as` / `tpsc-video-eu`, Flashtalking `d9` and
  `qa-xre.flashtalking.net`, TripleLift `s.update.3lift.com`, and LinkedIn
  RTB `/lax` hosts. Attribution only; no new rulepacks.

## 0.17.0 - 2026-09-03

### Added

- `vendor/cm360-tracking-ad`, covering Campaign Manager 360 `/ddm/trackimp`
  and `/ddm/trackclk` tags: required `dc_trk_aid` and `dc_trk_cid`
- `vendor/appsflyer-onelink-impression`, covering OneLink impression URLs on
  `impressions.onelink.me`: required template ID in the path and `pid`
- `vendor/ispot`, covering Unified Measurement impression GIFs on
  `pi.ispot.tv/v2`: required `TC-####-#` tracking code in the path

### Changed

- `vendor/adform` now matches video, impression, and click tags on every
  `*.adform.net` host that uses `/videoad`, `/C/`, or `/adfserve`, including
  the Americas domain `a2.adform.net`. Directory hosts add `a1`, `a2`, and
  `asia`.

## 0.16.0 - 2026-08-29

### Added

- `vendor/adform`, covering video, impression, and click tags on
  `track.adform.net`: required banner number `bn`
- `vendor/comscore`, covering Direct collect on `b.scorecardresearch.com/b`
  and `/p`: required `c1=2`, client ID `c2`, and page URL `c7`
- `vendor/quantcast`, covering Measure pixels on `pixel.quantserve.com/pixel`:
  required p-code `a`
- `vendor/plausible`, covering Events API JSON on `plausible.io/api/event`:
  required `name`, `url`, and `domain`
- `vendor/matomo`, covering `matomo.php` on Matomo Cloud: required `idsite`
  and `rec=1`
- `vendor/parsely`, covering the tracker loader on
  `cdn.parsely.com/keys/{site_id}/p.js`
- `vendor/crazyegg`, covering `script.crazyegg.com/pages/scripts/{account_id}/{script_id}.js`

Directory hosts from vastlint.org VAST samples: `ade.googlesyndication.com`,
`unified.adsafeprotected.com`, `vast.doubleverify.com`, plus Flashtalking,
Kantar, Epsilon, and iSpot. IAS skeleton, DV wrappers, and Floodlight `dc_oe`
fires stay attributed; those URLs have no published query contract.

## 0.15.0 - 2026-08-22

### Added

- `vendor/the-trade-desk`, covering universal pixel iframe fires on
  `insight.adsrvr.org/track/up`: required `adv`, `upid`, `ref`, and `upv`
- `vendor/criteo`, covering the OneTag loader on `dynamic.criteo.com` and
  `static.criteo.net` `/js/ld/ld.js`: required partner ID `a`
- `vendor/taboola`, covering the base pixel loader on
  `cdn.taboola.com/libtrc/unip/{account_id}/tfa.js`
- `vendor/hotjar`, covering `static.hotjar.com/c/hotjar-{hjid}.js`: required
  site ID in the path, recommended `sv`
- `vendor/hubspot`, covering `js.hs-scripts.com/{hubId}.js` and
  `js.hs-analytics.net/{hubId}.js`
- `vendor/awin`, covering `/sread.img` and `/sread.php`: required `merchant`,
  `tt`, `tv`, `amount`, `ch`, `parts`, and `ref`
- `vendor/x`, covering website tag image pixels on
  `analytics.twitter.com/i/adsct`: required `txn_id`
- `vendor/amazon-ads`, covering the Ad Tag conversion loader on
  `s.amazon-adsystem.com/iu3/conversion/{id}.js`
- `vendor/outbrain`, covering `tr.outbrain.com/pixel`: `ob_adv_id` or
  `ob_click_id`
- `vendor/baidu`, covering Tongji collect on `hm.baidu.com/hm.gif`: required
  `si`
- `vendor/kwai`, covering Pixel loaders on `s1.kwai.net`: required `sdkid`
- `vendor/hubspot-pixel`, covering `track.hubspot.com/__ptq.gif`: required `a`
- `vendor/cj`, covering `www.emjcd.com/u`: required `CID`
- `vendor/impact`, covering `utt.impactcdn.com/{UUID}.js`
- `vendor/rakuten`, covering `track.linksynergy.com/ep`: required `mid` and
  `ord`
- `vendor/brevo-js`, covering `sibautomation.com/sa.js`: required `key`

Snap Pixel stays directory-only. `scevent.min.js` has no pixel ID on the URL,
and `tr.snapchat.com/p` is a POST without a published query. Snap CAPI remains
`vendor/snapchat`. `trc.taboola.com` stays attributed.

## 0.14.0 - 2026-08-21

### Added

- `vendor/brevo`, covering Marketing Automation `trackEvent` JSON on
  `in-automate.brevo.com`: required `email` and `event`
- `vendor/rudderstack`, covering the Pixel API on hosted data planes
  (`writeKey`, `event`, and `userId` or `anonymousId`) and the HTTP Tracking
  API JSON (Segment-compatible, claimed by `context.library.name`)
- Directory entries for Brevo and RudderStack. Matomo Cloud now matches
  `*.matomo.cloud`, not only `cdn.matomo.cloud`

The Brevo JS tracker, HubSpot `__ptq.gif`, Criteo, Taboola, Outbrain, and The
Trade Desk stay directory-only.

## 0.13.0 - 2026-08-21

### Added

- `vendor/yandex-metrica`, covering Measurement Protocol requests to
  `mc.yandex.ru/collect`: required `tid`, `cid`, and `t`, page fields on
  `pageview`, and transaction fields on `pa=purchase`
- `vendor/yahoo-dot`, covering Yahoo DSP Dot image pixels on
  `sp.analytics.yahoo.com/spp.pl`: required `a` and `.yp`, hashed `he`
- `vendor/openai`, covering the Ads image tag on `bzr.openai.com/v1/sdk/events`:
  required `pid`, `event`, and `data[type]`
- `vendor/openai-conversions-api`, covering `/v1/events`: required event `id`,
  `type`, and `timestamp_ms` in milliseconds, plus `source_url` on web events
- `vendor/kochava`, covering S2S JSON on `control.kochava.com/track/json`:
  required `kochava_app_id`, `action`, `data`, and `data.event_name`
- `vendor/singular`, covering S2S EVENT on `s2s.singular.net`: required SDK key
  `a`, platform `p`, app id `i`, event name `n`, and `ip` or `use_ip`
- `vendor/google-ads-click-conversions`, covering UploadClickConversions JSON:
  required `conversionAction` and `conversionDateTime`, plus a click ID or
  hashed `userIdentifiers`

Snap Pixel, the X website tag, Amazon Ad Tag, Baidu Tongji, and Kwai stay
directory-only. Those vendors document a JS API, not an HTTP parameter contract.

## 0.12.0 - 2026-08-21

### Added

- GitHub Action (`uses: aleksUIX/pixellint@<tag>`) and musl / macOS CLI tarballs
  on GitHub Releases, the same install path RTBlint uses in CI
- `vendor/tiktok-events-api`, covering the Events API track and batch calls on
  `business-api.tiktok.com`: required `pixel_code` and `event`, ISO 8601
  timestamps, SHA-256 customer identifiers, and unhashed IP / user agent
- `vendor/adjust`, covering S2S events on `s2s.adjust.com`: required `app_token`,
  `event_token`, `s2s=1`, and a documented device ID
- `vendor/appsflyer`, covering S2S in-app events on `api3.appsflyer.com`:
  required `appsflyer_id` and `eventName`, UTC `eventTime`, hashed PII, and the
  iOS `id` path prefix
- `vendor/branch`, covering the Events API standard and custom calls: required
  `branch_key`, `name`, `user_data`, and at least one documented identifier
- `vendor/pinterest-conversions-api`, covering `api.pinterest.com` events:
  required `event_name`, `action_source`, `event_id`, `event_time` in seconds,
  and hashed `user_data`
- `vendor/reddit-conversions-api`, covering CAPI v3 on `ads-api.reddit.com`:
  required `event_at` in milliseconds, `action_source`, and `type.tracking_type`
- `vendor/x-conversions-api`, covering measurement conversions on
  `ads-api.x.com` and `ads-api.twitter.com`: required `conversion_time`,
  `event_id`, and at least one of `twclid`, `hashed_email`, or
  `hashed_phone_number`

### Fixed

- The vendor directory now points at the analytics and martech packs that
  already shipped: Amplitude, Mixpanel, PostHog, Segment, Klaviyo, Braze, and
  Adobe Analytics. `list-vendors` and `directory.no_rulepack_coverage` were
  still describing those hosts as uncovered
- ROADMAP, ARCHITECTURE, and STANDARDS caught up with what 0.6.0 through 0.11.0
  actually shipped, including GA4 Measurement Protocol body contracts
- `vendor/posthog` no longer claims TikTok Events API or Amplitude payloads.
  Those share an `event` or `api_key` field; PostHog now rules them out by the
  keys only they use
- Meta and Snap `action_source` matchers now rule out Pinterest's `web`,
  `app_android`, `app_ios`, and `offline`, so a Pinterest CAPI payload is not
  claimed as theirs

## 0.11.0 - 2026-07-26

### Added

- `vendor/segment`, covering the HTTP Tracking API single and batched: the call
  type enum, a `track` with no event name, a call with neither `userId` nor
  `anonymousId`, and a timestamp that is not ISO 8601

### Changed

- `vendor/posthog` no longer claims Segment payloads. Both post a root `event`,
  so each now rules the other out by the keys only it uses

## 0.10.0 - 2026-07-26

### Added

- Consent strings are decoded rather than pattern-matched. Base64 is permissive
  enough that `gdpr_consent=1` and `gdpr_consent=true` both passed an alphabet
  check, so the fields the specs fix are now read: the TC String version, its
  core segment length, the US Privacy version digit, and the GPP header type and
  version
- `core.privacy.tc_string_version`, which separates a TC String from a
  placeholder and reports a TCF v1 string as sunset rather than malformed
- `core.privacy.tc_string_truncated`, for a string too short to hold the fields
  the spec makes mandatory
- `core.privacy.us_privacy_version`, `core.privacy.gpp_header_type`, and
  `core.privacy.gpp_header_version`. The header type catches a TC String pasted
  into `gpp`, which is the commonest way to get this wrong

### Fixed

- Test and fixture consent strings were shortened stand-ins that the new
  truncation rule correctly rejects. They are full-length strings now

## 0.9.0 - 2026-07-26

### Added

- Five packs for the analytics and marketing tier, each contracting the JSON
  body its endpoint actually takes: `vendor/amplitude`, `vendor/posthog`,
  `vendor/mixpanel`, `vendor/klaviyo`, and `vendor/braze`. They were directory
  entries with nothing checking them
- Path patterns can address a bare root array with a leading `[]`, which is the
  shape Mixpanel posts
- The Braze REST endpoints are in the vendor directory, so a URL hitting one is
  attributed even where no pack claims it

### Changed

- Shape matching is stricter where the tier overlaps. Amplitude, Braze, and GA4
  all post an `events` array, and Braze and GA4 both use `events[].name`, so
  each pack now keys on paths that are actually its own: GA4 pairs the envelope
  with a Measurement Protocol field, and Braze keys on the identifier every
  object it accepts has to carry

Every unit here differs from its neighbours: Amplitude wants milliseconds,
PostHog and Braze want ISO 8601, Mixpanel takes either, and the three conversion
APIs from 0.7.0 want seconds, milliseconds, and microseconds respectively.

## 0.8.0 - 2026-07-26

### Added

- `vendor/meta` requires `value` and `currency` on `Purchase`. Meta documents
  both as required, and a Purchase without them reports no revenue. The
  requirement is the vendor's; the wire spelling of custom data is not
  documented, so the rule carries ecosystem evidence
- `vendor/google-analytics` contracts the Measurement Protocol request body at
  two levels: the envelope once, and each event in `events` on its own. It
  catches `timestamp_micros` in milliseconds rather than microseconds, a `value`
  with no `currency`, and the ecommerce fields Google documents as required for
  `purchase`, `refund`, `add_to_cart`, and `begin_checkout`
- A manifest's `body` may be a list of specs, so one pack can contract both the
  envelope and the elements inside it

### Fixed

- The `clean-purchase` fixture was not clean: it fired a Meta `Purchase` with no
  value or currency, which the new rule reports

## 0.7.0 - 2026-07-26

### Added

- JSON request bodies are a first-class artifact. A new `json` artifact kind,
  and an `unknown` artifact that opens like a document is read as one
- Rulepack manifests can contract a JSON body with `body`, addressing fields by
  path with `[]` for "every element". Contracts are written against one element
  of a batch and evaluated per element, so three broken events report three
  findings, each pointing at its own bytes
- `match.json_paths` claims a payload by its shape, since a bare body carries no
  host. Entries can require a path, exclude values that belong to another
  vendor, or accept any of several alternatives
- `vendor/meta-conversions-api` contracts the documented server event:
  `event_name`, `event_time` in seconds rather than milliseconds, the
  `action_source` enum, the hashed customer information fields, and the rules
  that Purchase needs value and currency, that website events need a source URL,
  and that `client_ip_address` must not arrive hashed
- `vendor/snapchat` contracts the Snap Conversions API v3 payload
- `vendor/linkedin-conversions-api`, covering conversion events sent singly or
  batched under `elements`, including the millisecond timestamp LinkedIn
  requires where Meta requires seconds
- `core.json.parse_error`, which reports a body that does not parse and names
  the byte where it stops

### Changed

- Findings about body fields carry `.body.` in their code rather than `.param.`,
  because an endpoint may accept the same field in the query string and in the
  payload under different rules
- A finding about a missing field points at the container it belongs in and
  names the exact path

## 0.6.0 - 2026-07-26

### Added

- `pixellint-wasm`: wasm-bindgen bindings over the same engine, exposing
  validation, the rulepack list, and the vendor directory
- `pixellint` npm package, WASM-backed, with TypeScript types and a
  dependency-free smoke test suite
- Playground at [pixellint.org](https://pixellint.org), served from `site/` in
  this repository. It runs entirely in the browser and sends nothing anywhere
- CI builds the WASM crate and runs the npm package tests against a fresh build,
  so the committed artifacts stay honest

## 0.5.0 - 2026-07-26

### Added

- `path_pattern` in rulepack manifests: a regular expression with named captures
  run against the path, turning path segments into contractable parameters
- `vendor/google-ads-conversion`: Google Ads conversion and view-through
  conversion image pixels, whose conversion ID rides on the path
- `vendor/adobe-analytics`: Adobe Analytics beacons, whose report suite rides on
  the path after `/b/ss/`

## 0.4.0 - 2026-07-26

Consent and privacy signals.

### Added

- Eleven `core` rules for the IAB consent signals, checked against the specs
  that define them: TCF v2 `gdpr` and `gdpr_consent` coherence and format, US
  Privacy string format plus its January 2024 deprecation, GPP string and
  section id format, and the specs' single-occurrence requirement
- Signals are read from Floodlight-style path parameters as well as the query
  string
- Meta Limited Data Use parameters `dpo`, `dpoco`, and `dpost`, with a rule for
  Meta's requirement that a country is sent with a state
- `required_when_value` rule kind for manifests: a requirement that applies only
  when another parameter carries a given value

### Notes

- Values carrying an unexpanded macro and empty values never trigger a privacy
  finding. Both are normal in templates that an ad server fills at serve time

## 0.3.0 - 2026-07-26

### Added

- Vendor endpoint directory: 89 vendors across 217 hosts, covering social,
  search, programmatic, identity, verification, measurement, analytics,
  martech, affiliate, mobile attribution, and consent platforms. An endpoint no
  rulepack covers now reports `directory.no_rulepack_coverage` at info severity
  with the vendor that owns it
- `pixellint list-vendors`, with `--json`
- `list_vendors` MCP tool, filterable by category or resolving a single host
- `Engine::set_directory` and `VendorDirectory::from_path`, so callers can
  supply or disable attribution
- `directory` is togglable like a rulepack through `--rulepack` and `--except`

### Notes

- Directory entries make one claim, that a host belongs to a vendor. They carry
  no parameter contracts, and attribution never changes an exit code

## 0.2.0 - 2026-07-26

Coverage release. Twelve rulepacks, up from six.

### Added

- `vendor/google-tag-manager`: container and tag loader requests, covering
  `gtm.js`, `gtag/js`, and the `ns.html` noscript iframe
- `vendor/google-analytics-collect`: the browser `/g/collect` transport the
  Google tag actually uses, including a check that catches Universal Analytics
  hits still pointed at a dead property
- `vendor/pinterest`: Pinterest tag requests with the documented event set
- `vendor/microsoft-uet`: Microsoft Advertising Universal Event Tracking
- `vendor/reddit`: Reddit Pixel conversion requests
- `vendor/meta-conversions-api`: the Graph API events edge, including a warning
  when `test_event_code` reaches live traffic and a raw-email guard
- `vendor/snapchat`: Snapchat Conversions API events endpoint

### Changed

- The CLI rulepack listing test now derives its expectations from the built-in
  pack list, so adding a pack cannot leave a stale assertion behind

## 0.1.0 - 2026-07-25

First release.

### Added

- `pixellint-core`: validation engine with rulepack plugins, stable rule ids,
  typed severities, evidence levels, documentation citations, and byte-offset
  targets on findings
- `core` rulepack with ten spec-backed and baseline rules covering URL
  validity, transport, credentials, fragments, empty input, and ad-tech macro
  handling
- Declarative rulepack manifests, with load-time validation of matchers,
  parameter contracts, regular expressions, rule codes, cross-references, and
  documentation citations
- First-party vendor packs: `vendor/meta`, `vendor/google-analytics`,
  `vendor/floodlight`, `vendor/tiktok`, `vendor/linkedin`
- Custom rulepack loading from disk via `--rulepack-file` and
  `Engine::register_manifest_path`
- `pixellint` CLI: `validate` and `list-rulepacks`, JSON output, inline, file,
  and stdin input, rulepack selection, vendor hints, and documented exit codes
- `pixellint-mcp`: MCP server over stdio exposing `list_rulepacks` and
  `validate_artifact`, with live rulepack ids in the tool schema and detected
  vendors in every response
- Golden fixture corpus with one directory per rulepack, plus integration tests
  that drive the real CLI binary and the real MCP transport
