# Open the selected machine's connection details

F-H86 and F-H89 cover this part of the host connection experience. Paseo
0.15.4's `screens/settings/host-page.tsx` uses `HostConnectionError` on its
host settings pages. It takes the last connection error from the selected
host's runtime snapshot.

In the Rust app, Settings › Overview and Connections use the same offline
alert. The alert now lets a person open Details, including on a compact
screen where the tooltip kit disables hover. The alert reads the same
current `Reach::Unreachable` explanation that the desktop sidebar already
offers. The generic translated hint remains the default. Some errors
include endpoint or transport context, so the full text needs an explicit
action and stays within that alert. The control performs no fresh daemon
request and keeps only the selected alias as disclosure state.

The button checks the selected alias and section before changing that
state, so a retained control from another machine cannot open its
successor's detail. Choosing a host or entering a Settings section closes
the detail. A blank explanation has no toggle.

From `spikes/native`, run `cargo test --locked -p vessel-app --bin vessel-app
areas::settings::overview::reach::tests::compact_host_details_reveal_only_the_selected_offline_machine
-- --exact` in the shared gate. The 390 px GPUI fixture uses two synthetic
offline machines and exercises the actual Overview and Connections buttons.
An installed Android or iOS native shell remains a separate porting task.
