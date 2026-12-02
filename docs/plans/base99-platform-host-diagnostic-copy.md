# Copy a machine's diagnostic report

Related catalogue rows F-H117 and F-H118. Paseo's App Diagnostic collects
each host alongside client and desktop facts. Native Vessel already
collected and copied one combined report. The earlier E4 branch has a
larger diagnostics lifecycle and redaction revision. It provides the
pattern for reusing selected admission and weak delivery proof here.

Settings › Diagnostics › App diagnostic › Run collects the existing typed
reports. The finished sheet exposes Copy diagnostic beside each machine
with an available report. It renders that node's allowlisted fields through
the shared protocol renderer. Unavailable reports leave the combined
diagnostic's status visible. The machine-specific export contains the node
report, with client facts and node log output outside that projection.

We kept one collection and reuse its ticket, existing SDK identity check,
and the captured connection admission. A second query on copy could select
a reconnected or replaced machine. Capturing a rendered string alone could
outlive a refresh or a retired socket. Instead, the click resolves the live
run ticket and checks the weak admission proof again before copying.
Copy reuses the collection's requests. Older nodes and snapshots without
an authenticated admission have no per-machine copy action.

From `spikes/native`, run `cargo test -p vessel-app-view --lib diagnostics::run`
and `cargo test -p vessel-app --bin vessel-app per_host_diagnostic_copy` on WSL.
The GPUI test builds a validated typed report for a framed synthetic node
and exercises the fixture clipboard. The App test target can run this check
through the protocol constructors without a JSON fixture dependency. It
checks the exported report bytes and that retirement prevents a stale copy.
