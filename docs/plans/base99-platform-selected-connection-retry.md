# Retry a saved connection from Settings

F-H86 and F-H89 cover saved host recovery. Paseo 0.15.4's
`screens/settings/host-page.tsx` displays the selected host's connection
error and route probe states. Its host runtime reconnects automatically.
Vessel adds an explicit retry to the native Connections page for someone
who has just restored access to an offline machine.

The click captures the selected book alias and a per-window request ticket.
The Link rereads the saved entry and uses the same checked binding,
authentication, node pin and session read as automatic refresh. It touches
only that entry. Retiring a closed or replaced selected transport uses the
existing retirement path. The ticket returns the selected snapshot through
the normal fleet update path and never drives host selection. The page
keeps the current connection status and shows a safe refusal if the book
or command queue could not accept the operation.

The usual fleet refresh still owns grouping and local-machine detection.
Using the whole-fleet retry for this button would dial unrelated offline
entries and make its result ambiguous. Adding a connection or changing
saved credentials remains the responsibility of the existing book and
pairing flows. The WASM Link still has no persisted host book, so its demo
fleet offers no retry control.

From `spikes/native`, run the tests filtered by
`selected_connection_retry_shows_refusal_then_restores_same_machine` in App
and `retry_selected_reads_only_the_original_saved_host` in Link through the
shared gate. They cover the selected command, late answers, an unchanged
second host, a framed healthy admission and a pre-network refusal without
a token source. OS mobile hosts and live network access are outside the fixture.
