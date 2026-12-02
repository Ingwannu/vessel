# Keep the Settings machine picker bound to saved hosts

Related catalogue rows F-H29–33 and F-H88. The pinned Paseo HostPicker
renders the host label and status separately from the server ID carried by
each action. Its HostChooser also exposes the server ID where labels can
coincide. Vessel displays the saved book alias, which is distinct for each
entry even if both nodes report the same name. Offline entries keep that
alias and can still be selected.

The native combobox already validates which opening owns a callback. Within
one opening, Settings formerly resolved the callback's rendered index against
the latest fleet. A reorder could redirect it. Removing the last saved row
could reinterpret a stale click as Add machine. We carry the saved key from
the rendered row and check that the current fleet still contains it.
When both snapshots know the node ID, a different ID refuses the choice.
Offline snapshots without a node ID continue to use the saved book alias.

Picking by node ID alone would leave disconnected entries without a usable
target. Caching a separate registry would duplicate the book's identity and
edit rules. The captured callback data lives only with the existing picker.
Later book read and edit answers use the existing selection rules, so a
late edit to one alias leaves a different selected alias in place.

From `spikes/native`, run `cargo test -p vessel-app --bin vessel-app
machine_picker_` on WSL. The synthetic GPUI fixtures use two nodes with the
same reported name. They exercise reorder during reconnect, a late book read
and rename, and rejection of removed or replaced rows.
