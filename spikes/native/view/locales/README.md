# App translations

English defines the typed Rust API. Shipped catalogs must translate every
message with exactly the same variables. Files are embedded at build time. Never edit the
generated Rust: adding a string or language needs only Fluent files and its
normal typed caller.

The generator prepares plain messages in typed cache nodes with at most 64
fields per resolver, including the registry of areas. Larger catalogs recurse
automatically; keep related messages together rather than splitting a domain
to satisfy Rust's function-length check. This changes only private storage:
the same generated getters borrow prepared strings without runtime lookups.
Split nodes use private typed tuple slots; their fixed field projections are
compiler-checked, not collection indexes.

## Add a string

1. Use lowercase words separated by hyphens for the area filename and keys:
   `chat-outline.ftl` has keys starting `chat-outline-`, such as
   `chat-outline-label`; its Rust getter is `catalog.chat_outline().label()`.
   Add the key to `en/<area>.ftl`, with a comment naming its screen, context,
   values, and whether it must stay short. Add its whole message to
   every shipped catalog with the same variables.
2. Use the generated method: `catalog.pairing().title()` for a plain label.
   A value produces a required, typed argument; count selectors receive
   `Number::count(count)`, not a formatted string. Unknown keys and omitted
   arguments do not compile. Check an existing area for the generated enum
   names and the `Result` returned by a message with values.
3. Prepare the catalog before drawing. Plain getters borrow cached strings.
   Format messages with values when the value changes and keep the result;
   handle a formatting error at that boundary, never by printing Display in
   the screen. Run coverage and narrow checks; the complete native gate runs
   once when the feature package closes.

A whole sentence is one message. Use Fluent selectors for a count or a state,
with whole sentences in every branch; do not join translated fragments. A
translator may change the selector and sentence order. Give separate keys to
places with different meanings even if their English words happen to match.
Keep context comments and mark buttons, badges and other short labels.
English context comments become generated Rust documentation. Put Rust
identifiers such as `MAX_ACTIONS` in Markdown backticks; a comment-only typo
can fail the same strict Clippy gate as handwritten documentation.

A Korean particle whose sound depends on a value uses `PARTICLE($value, "topic")`
(or `subject`, `object`, `with`, `direction`). The [grammar table](../src/text/localization/grammar.rs) states the Hangul, digit and Latin rules.
Particles that do not vary, such as 의 and 에, can follow a value directly.

`NUMBER` and `DATETIME` use the language's `formats.ftl`: separators, group
sizes, digits, month/weekday names, h12/h24 and whole date/time patterns.
English is the fallback for absent formatting rules. Dates are typed Gregorian
parts already converted to the viewer's time zone by the caller. Other
calendars and automatic time-zone/numbering-system discovery are not provided.

## Add a language

Prepare `<tag>/` with a short `meta-name` written in that language, then its
area files. No Rust language list or enum is edited. Work in a candidate root
outside this directory, alongside current copies of `en/` and `ko/`, and run
from `spikes/native`:

```bash
scripts/locale-coverage.sh --root CANDIDATE_ROOT
```

The report lists each missing key. A candidate may be partial and missing
messages fall back individually to English, using English plural rules.
A folder in this directory **ships and appears in General's language chooser**
by its own name, after System. Move it here only when the report says
`0 missing`, `complete=true` for every shipped language, with no syntax,
variable or format-rule errors; include the complete native gate at package close.
Coverage covers migrated messages only: until every table moves, remaining
screens still use the English/Korean tables. The partial Japanese fixture in
`view/tests/fixtures/locales/` is separate from the shipped Japanese catalog.

```bash
scripts/locale-coverage.sh                           # shipped catalogs
scripts/locale-coverage.sh --root view/tests/fixtures/locales
```

## Check a screen

With the normal app and your private fake fleet, set `VESSEL_APP_LANG=en-XA`
when starting it. Accented, expanded labels expose tight layouts. The pseudo
language is only a checking override and never appears in the chooser or a
stored preference. `VESSEL_APP_LANG=en` or `ko` also overrides a stored choice;
unset it when checking that General's language change applies immediately.
Use dark/light themes and desktop/phone sizes as described in the native README.


The native app embeds the nine Paseo 0.18.1 Fluent locales: Arabic, English,
Spanish, French, Japanese, Korean, Brazilian Portuguese, Russian and
Simplified Chinese.
Each has every message in the current typed API, including the Settings
navigation and the first-run theme picker. Remaining legacy Rust text tables
use English for the additional locales until those areas migrate. Full Fluent
coverage therefore cannot be used to claim full application localization.
The [Arabic](ar/PASEO-SOURCES.tsv), [Spanish](es/PASEO-SOURCES.tsv),
[French](fr/PASEO-SOURCES.tsv),
[Japanese](ja/PASEO-SOURCES.tsv), [Brazilian Portuguese](pt-BR/PASEO-SOURCES.tsv),
[Russian](ru/PASEO-SOURCES.tsv) and [Simplified Chinese](zh-CN/PASEO-SOURCES.tsv)
folders record the pinned text sources and their
[upstream license](es/PASEO-LICENSE.txt). The language picker also uses the
native and translated language names from the pinned `locales.ts` literals.
See [language review](REVIEW.md) for the remaining platform and linguistic
checks.

### Native entry points using the active catalog

Board and Archive headings, scope, search, empty states, pagination and
action labels use Fluent. General, Appearance, connection status,
idle-agent cleanup and About’s connected-machine rows use the active
language. Diagnostics obtains its launch-only storage reason from the
same prepared message as General.

Explorer tabs, file search modes and results, sort choices, loading,
read and retry captions use Fluent. In Arabic the viewer’s Back control
moves to the reading edge while paths, source and editable text keep
their own layout and values. Command palette results and Settings/theme
captions are prepared in the selected language, and a language change
keeps the search field. Sidebar status headings and badges use one
localized bucket, also included in a session row’s accessible name.

Conversation permission requests localize their built-in prompts and
once actions. An agent’s scoped grants, tool commands and plan content
remain literal.

### Remaining native text

- The board’s card origin and some lifecycle dialog bodies and outcomes.
- [Conversation](../src/text/conversation/) questions, settled responses,
  detailed timeline statuses and other unmigrated messages.
- [Workspace](../src/text/workspace/) actions, operations, counts and
  diagnostic details, including some Explorer menus and editor dialogs.
- [Git](../src/text/git/), [providers](../src/text/agents/),
  [devices](../src/text/devices/) and [Sync](../src/text/sync/) settings
  and operations.
- [Machine-book load faults](../src/text/files.rs), [sidebar](../src/text/sidebar.rs)
  controls and [shared session captions](../src/text/app.rs), including
  the palette’s live session status detail.

The independent React page has its own text resources. The native catalog
work does not extend the page or certify a mobile package.

## Move an area

Audit each string's callers first. Move only that area's own messages; shared
words stay with their owner until that area moves. Copy both languages and
translator context into `<area>.ftl`, retaining whole-sentence tests and all
states. Use the screen's existing prepared `shell.words` catalog for plain
getters; prepare messages with values in view when data changes, retaining
typed data so the existing outcome can be retranslated on a language change.
`view/src/pairing.rs` and its whole-sentence tests are the model.

Delete the old area table and its exports after its callers have moved.
A mixed table such as `text/app.rs` loses only the audited area-only entries.
Capture the same real screen before and after, English/Korean, dark/light,
desktop/phone, long/empty/loading/failed states and the pseudo override.
Inspect each capture against its reference. Change one area per commit and
run narrow checks. Close the feature package with one complete native gate,
coverage report and review submission including its changed screens. Document
shared strings and every other owner's registration seam. Coordinate ownership
before touching an actively edited table.

A field that retains a translated placeholder exposes one refresh method.
Register it in `app/src/language.rs`'s `PLACEHOLDERS` list. Refresh only the
placeholder; retain the typed value, caret, selection, current step and focus.
Test that retention with the actual language-change dispatch and input keys
(the find, question, queued-edit and project-form tests are examples).

At a GPUI boundary, borrow a plain message from the static process catalog with
`SharedString::new_static(shell.words.general().title())`. GPUI's generic
`From<&str>` copies longer values; that also affects expanded pseudo labels.
The static lifetime comes from the prepared Translator cache. Dynamic messages
instead become a retained SharedString at state/language events and are cloned
by renderers. This rule concerns message storage, not widget/tree allocations.

For value messages, retain the input facts and shared prepared text at state and
language events; invalidate cached rows/measurements when that text changes.
`view::updates` and `view::fork::Headers` are examples. A frame reads the
prepared value instead of formatting it again. Evict cache entries with their
source data, and test unchanged refreshes as well as renames/language changes.

Dynamic Fluent values deliberately retain Unicode FSI/PDI direction isolates.
Whole raw sentence goldens include `\u{2068}` and `\u{2069}` around their
placeables, as the existing localization/updates/fork tests do. Keep clipboard,
identifier and API values sourced from the original typed data rather than the
formatted sentence. Formatting controls are not payload data.

Project errors from typed variants/codes into complete recovery messages.
Keep original diagnostics in the host's logs or authoritative state, never in a
translated sentence's argument. Test every variant in both languages. When a
wording-preserving move exposes this old defect, make its typed correction a
separate commit before submitting the screen as complete. Retained global
notices refresh only while they still own the visible notice, preserving any
later message from another area. A language change must not resend a request.

## Package and Korean review

Each feature owner adds its own English/Korean domain and normal typed callers.
Use a unique area name; coordinate before editing another area's catalog. Send
the final key diff and source commit for Korean review once before package close.
Keep translator comments beside both messages. Check that a sentence states the
same outcome/recovery in both languages, uses established machine/session
terminology, has no untranslated diagnostic argument and remains concise where
marked short. Use PARTICLE for a variable ending when the particle can vary.
The coverage report checks shape, not the meaning of the Korean sentence.

System uses the host provider's preferred tags in order: exact then compatible
base or regional catalog, with English only if no embedded language matches.
Paseo's bare Portuguese and Chinese tags map to Brazilian Portuguese and
Simplified Chinese when those catalogs are present. European Portuguese and
Traditional Chinese do not select those catalogs. An explicit choice wins;
VESSEL_APP_LANG remains the checking override. Selection and catalog preparation
happen before drawing or at a preference event, never per frame. This is local
state; no host language request is sent.

Plugin text belongs to the plugin's resolver/namespace. A contribution receives
the validated active Locale (serialized to its tag only at the plugin boundary)
and refreshes its own prepared labels at a language event;
it never loads resources or arbitrary keys into the core Fluent registry.
