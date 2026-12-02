# Native language review

The nine selectable native catalogs draw on Paseo 0.18.1 at
`57bdc689cc2db3b310e3588cf535137114a317d4`.
Locale source maps identify retained or adapted first-party strings. Where
upstream has English fallback or Vessel has its own workflows, the catalog
uses a translation written for that context. Native language names, counts,
placeholders, state choices and representative plural forms have ordinary
suite witnesses. Product and provider names, shortcut chords, identifiers,
paths and user text retain their original values.

Source review compared typed IDs, direct variables, names in the General
picker, and representative plural cases. The combined writer gate still has
to run the real Fluent validation, App and Link regressions.

All additional catalogs need an independent native-speaker pass in context.
Review the shorter labels and action language in General, Setup,
Appearance, Agents, Board, Archive, Explorer and command palette first. Verify that similar actions
such as restore and unarchive remain distinct. Check longer French and
Russian labels at compact widths. Verify Japanese, Simplified Chinese and
Arabic glyphs with the actual fallback fonts on the supported OS packages.

Arabic has localized numbers, cardinal forms and direction isolation for
inserted values. General's settings rows, picker entries and Setup step
controls use GPUI's horizontal reverse layout and reading-edge alignment.
Arabic's mixed language labels keep the native name in an isolated run.
Normal GPUI fixtures check label and trigger positions through a real
English–Arabic–English keyboard round trip, and check that an open
Explorer editor retains its path, buffer and document identity while its
Back control changes side. Review native glyph shaping,
truncation and multiline punctuation on each target OS. The full shell,
unmigrated controls and independent React page still have separate work.
See the [catalog guide](README.md#remaining-native-text) for the remaining
legacy native regions.
