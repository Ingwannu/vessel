# Vessel 1.0 GPUI desktop preferences

The Paseo Settings page shows local app preferences above the selected
host's settings. The existing native `Prefs` document at
`<config dir>/vessel/app-prefs.json` owns these per-user values. They apply
across host and workspace selections, including when a daemon is offline.
The legacy native desktop can read the same document. Electron's profile
and the daemon's configuration use different stores.

## Decision

Reuse the native typed preference model, storage, palette adapter, translation
catalogs, and composer field. A second preferences file would give the two
native entry points conflicting values and create a new migration path for
existing files. Device-local edits have no session RPC. `Prefs::save_change`
reads the latest typed document under its writer lock, uses the existing
private atomic file replacement, and merges only the changed preference
while preserving unrecognized values. A save on the blocking pool publishes
the resulting preferences to the App global only after disk acknowledgement.
If storage fails, the previous selection remains in use.

The Paseo root installs the global before the first frame, observes its
changes for redraw, and applies the system palette when window appearance
changes. The kit refreshes color, font size, and system-aware animation state.
The language resolver keeps the established effective-locale fallback.
The composer reads the live key and width and changes the localized
placeholder in the retained field. It preserves the draft, attachments,
pending delivery and selection. Compact layout keeps ButtonOnly handling.
The conversation history consumes the same content width preference. The
virtual list recalculates its row measurements after geometry or font changes
and retains the reader's scroll anchor.

The controls cover System and named themes, System and registered locales,
interface and code font sizes, animations, content width presets, and the
composer send key. Named palettes and loaded translations apply to the
surfaces that use kit tokens and bundled strings. Migrating the remaining
English-only host/provider notices and other domain surfaces is still needed.
Settings also has no editors here for custom width, turn delivery, chat
detail modes, custom keybindings, import/restore, and the Electron-specific
preferences and integrations. An untouched legacy custom width remains valid.

## Aggregate acceptance

Use an isolated `VESSEL_CONFIG_DIR` and Vessel 1.0 fixture. Leave
`VESSEL_APP_THEME` and `VESSEL_APP_LANG` unset. Open Settings and switch
from a light starting palette to Dark. Choose Ctrl+Enter on Linux/Windows
or Cmd+Enter on macOS, set Full content width and choose a French interface
last. Wait for each local save acknowledgement. Verify the active shell and
composer before quitting. Then quit all GPUI windows and start a new,
independent process with the same preference directory. Observe the dark
palette, translated controls, width, and send-key label before editing.
Check that Comfortable and Full affect both history and composer on a wide
window. While scrolled away from the latest message, verify that switching
width retains the visible history anchor.
On a mock agent, Enter makes a newline and the configured chord sends once.
Confirm the persisted file and check that the selected daemon's configuration
has the same values it had before the local edits.

Repeat isolated startup with unknown stored theme and locale values to check
System fallbacks and recovery. A failed write must leave the previous live
values. Recheck that the local group is available when its host disconnects
and that the remote settings remain bound to the selected daemon. Test a
switch to another host after saving and verify that the same local choices
remain. The writer owns runtime and broad regression verification.
