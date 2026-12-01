// Vessel: the single switch for desktop auto-update. On: the feed is the GitHub Releases of the
// public Vessel repository (`publish` in electron-builder.yml, docs/vessel/adr-0002). Kept as its
// own module so a build can turn updates off in one line and tests can mock it.
export const APP_UPDATES_ENABLED = true;
