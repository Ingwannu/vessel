// Vessel fork switches (docs/vessel/adr-0001-fork-paseo.md). They live in one file so an
// upstream merge meets only one-line uses at the call sites; see docs/vessel/FORK-CHANGES.md.

/** Where Vessel users report bugs. Paseo's tracker belongs to upstream, not to Vessel. */
export const VESSEL_ISSUES_URL = "https://github.com/Ingwannu/vessel/issues";

/** Vessel desktop builds and their update feed (docs/vessel/adr-0002-publish-and-updates.md). */
export const VESSEL_RELEASES_URL = "https://github.com/Ingwannu/vessel/releases";

/** Vessel has no Discord, so the Discord entries are hidden. */
export const VESSEL_HAS_DISCORD = false;

/** Vessel ships no phone app, so setup leaves out the phone step and its store links. */
export const VESSEL_HAS_MOBILE_APP = false;
