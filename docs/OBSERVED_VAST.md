# Pixellint checks recurring VAST callback formats

The built-in `vendor/observed-vast` pack checks the structure of a tracker
after XML extraction. Its only evidence level is `heuristic`. A warning
means the callback differs from an observed format. The receiver might still
accept it. These checks cannot prove delivery, validate signatures, verify
ownership or establish a vendor requirement.

```bash
pixellint validate vast 'https://ad-events.flashtalking.com/ft.stat?1;2;;4;5;6;sample;event;7'
pixellint validate vast @tracker.txt --except vendor/observed-vast
```

The first example has an empty third position. Compare it with the actual
producer template before editing anything. The second command disables the
heuristic fallback. The default engine gives precedence to applicable selected
vendor and custom packs. Bare URLs, HTTP captures and postbacks never select
this fallback. A directory entry can still provide attribution independently.

## How to report coverage

Count a result whose `coverage.vendor_rulepacks` contains
`vendor/observed-vast` separately, even when there are no warnings.
`vendor_checked` means a matching endpoint check ran. A tracker can receive
a structural check while its owner remains unknown. Use `detected_vendor`
for attribution. Keep your coverage denominator fixed and report all
core-only inputs.

## Where the checks come from

The [profile registry](../crates/pixellint-core/rulepacks/observed-vast.json)
records only exact hosts, path templates, selected field names and structural
checks. The initial review compared recurring patterns in redacted Pixellint
samples through December 30, 2026. The review excluded localhost, placeholders
and generic shared hosting routes without an identifiable callback format.
Sample counts can include several trackers from one creative. The initial
replay used the same sample set as the review, so its coverage is descriptive.

The [earlier evidence review](reviews/verification-collector-gaps-20261020.json)
still applies to claims about vendor requirements. For example, field names
from an IAS video event template cannot establish the contract of a named
pixel payload. No captured field values, tokens or tracking URLs are needed
to run these checks. The registry is static. The engine never learns from an
input at validation time or contacts a collector.

## How matching works

Each registry row lists exact hosts and complete, case-sensitive paths.
A placeholder consumes a single segment. `:id` is an unvalidated nonempty
selector. `:num` checks decimal digits after a leading digit. `:uuid`
checks the hyphenated 8-4-4-4-12 shape on UUID-like segments. `:hex` checks
hexadecimal characters in long identifiers. `:token` checks the character set
of opaque path segments of at least eight characters. `:dotted` checks a long
URL-safe payload after a short prefix and a dot. These selectors intentionally
leave unrelated variants outside the profile. An unfamiliar shape can go
unmatched. A path format warning uses `vendor.observed-vast.path.format`.

For query checks, at least two distinct text or decimal selector keys must be present, or the
sole key in a one-field profile. Named IAS payloads require `a` and at
least one numeric entity identifier. The Amazon DoubleVerify telemetry
profile uses both `tid` and `el`. Text and decimal fields are checked only
when supplied. Duplicate occurrences produce one warning per key. The first
value is checked for emptiness or unexpected nondecimal text. The repeated
Aniview `d9` field is deliberately excluded. Unrecognized keys stay open.
The corresponding code suffixes are `query.empty`, `query.repeated` and
`query.digits`.

Fields in `extra_digits` never contribute to selection. Once selected,
Extreme Reach callbacks check a supplied `companion_id` and Smartclip count
callbacks check `net` and `plgid`. Public examples show decimal values for
[Extreme Reach companion identifiers](https://gist.github.com/priyadp22/ef46117f8f2eba7636fcaa15b6a4042c),
[Smartclip net](https://whogetsmydata.com/website/lonelyplanet.es) and
[Smartclip plgid](https://whogetsmydata.com/website/raiplaysound.it).
These patterns remain heuristic. Leave `percent` open because duration
callbacks include several value formats.

Positional queries require at least five semicolon-delimited slots with two
initial decimal values. Flashtalking and Innovid ft.stat samples had nine
populated positions with decimal values in the first six and last positions.
Smartclip profiles compare slot counts only after selection. A blank fourth
slot is allowed. The code suffixes are `tuple.length`, `tuple.empty` and
`tuple.digits`. Positions in messages start at one.

## Reviewing changes

Preserve the exact route and distinguish alternate producers. Avoid raw
request data in fixtures or docs. Run the synthetic mutation test, golden
corpus and site tests when changing the registry. Record reviewed inputs in
the depth audit. Promote a profile to a separate vendor manifest only with
independent evidence for the matching endpoint.
