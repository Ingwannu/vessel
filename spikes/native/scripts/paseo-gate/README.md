# Vessel 1.0 GPUI integration gate

The integration writer runs one admitted Linux job with the integrated GPUI
tree built with the `paseo-desktop` feature. The gate verifies the mounted
desktop against a pinned Vessel 1.0 TypeScript daemon and writes an independent
verdict for each of the 17 acceptance flows.

```bash
GATE_NATIVE_BIN="$CARGO_TARGET_DIR/release/vessel-app" \
  bash spikes/native/scripts/paseo-gate/run.sh
```

The admitted runner supplies `OUT`, `ARTIFACTS`, `TMPDIR` and the package
cache. Sync the pinned daemon object `7d74ecb74dc4502b90ad11a9c3a97d4ab9db2302`
into the existing fork bare store with the reviewed seat helper before
starting the native job. `GATE_DAEMON_BARE` defaults to
`$HOME/vessel-fork.git`. The harness borrows local Git objects in a private
scratch checkout and uses the fork's lockfile and server build. It needs the
seat's pinned Node, Xvfb, xauth, ImageMagick, xdotool, and Tesseract with the
English data. Stage missing display tools in job scratch under the admitted
account and expose that tooling through PATH and its normal library/data
variables. The runner's resource limits apply to both desktop and daemon.
Let the seat fetch dependencies directly. Keep binaries and images on the
seat and fetch the compact receipt.

Set `GATE_GPUI_DEB` to the integrated optional Debian package to verify its
own launch and connection. The gate extracts it into scratch, validates the
desktop entry and runs that installed binary without arguments. Cold URI argv
is reported separately from OS registration and forwarding. Windows and
macOS need native-platform evidence. Set `GATE_BUILD_ELECTRON=1` for the
pinned fork's Electron Linux packaging and smoke, or point
`GATE_ELECTRON_RELEASE` at a trusted same-pin build directory with its
AppImage. The default source selection is checked separately.

`OUT/paseo-gate/provenance.tsv` binds the Git trees, desktop binary, service
account and retained artifact directory. `flows.tsv` distinguishes witnessed,
failed and pending rows. `desktop-packaging.tsv` separates platform, launch and
Electron evidence. Screenshot hashes point to captures in the private artifact
directory. Tool and application logs stay there. A fully witnessed matrix is
required for exit 0. A partially witnessed matrix remains evidence for its
individual rows.

## Decision log

- **Purpose**. Exercise OS input, the mounted GPUI shell and the real daemon
  together. A successful handshake or wire replay alone cannot show that a
  desktop control was bound to the selected workspace.
- **Constraints**. The daemon pin, isolated homes, loopback ports and shared
  build-seat limits apply to the entire job. An existing daemon and its files
  are outside the fixture.
- **Alternatives**. Native in-process fixtures and TS-only tests are useful for
  debugging codecs and domain behavior. An external X11 driver can run the
  same built executable supplied for the integrated gate.
- **Decision**. Use the existing fork SDK for fixture arrangement and
  independent outcomes. Only GPUI input and rendered observations admit
  desktop rows. Sustained reconnect also checks the same daemon identity
  after a restart with fresh credentials.
- **Consequences**. OCR assertions are tied to English labels and can fail
  when they are obscured or changed. Such rows require a rerun with corrected
  observation steps. Existing stub gestures, compile success and package
  filenames carry no admission credit.
