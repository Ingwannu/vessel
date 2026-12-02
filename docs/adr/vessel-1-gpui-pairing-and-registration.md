# Vessel 1 GPUI host registration and device invitations

## Context

Vessel 1's GPUI application uses the authenticated Paseo session transport.
The pinned TypeScript daemon owns connected-host registrations, their
credentials, OpenSSH and WebSocket lifecycles, relay E2EE, and the daemon
keypair used for device invitations. The desktop e2e suite opens the device
pairing page on local and remote hosts, handles relay consent, and checks
that a runtime configuration change refreshes a mounted offer.

## Decision

The Hosts directory sends `hosts.add.request` to the authenticated manager
after a masked edit, safe authority preview and explicit confirmation. The
manager stores and dials the transport through its existing registry. A V2
invitation shows its daemon ID and SHA-256 public-key fingerprint before
confirmation. The expected ID is stored as registry metadata so the native
host picker rejects a mismatching identity after registration and reload.
Registry metadata is a client-side selection guard. The existing relay
handshake at the manager authenticates the invitation's public key. SSH
continues using the manager's existing OpenSSH host verification. Network
WebSocket setup requires TLS. Loopback TCP is limited to numeric loopback.
For direct and SSH enrollment, the manager pins its first authenticated
daemon ID. No registration changes an existing identity pin. The readiness
stream uses the daemon's owned host subscription, and shell activation
requires a separate authenticated route to the displayed server ID.

The device invitation view asks the selected host for its own V2 offer after
admission, and only while its advertised API supports pairing. For a
configured but disabled relay, enabling it is an explicit action against
that host's live config API. The daemon's response is checked before the
offer is displayed. A missing relay endpoint requires user configuration.
The existing QR encoder and kit canvas render only validated offer data.
The raw link can leave the process through explicit clipboard copy. Host
disconnect and config pushes retire current offer state. Reconnection
reopens observation on the new authenticated generation. No app restart,
parallel SSH owner, relay implementation, or local credential store is
introduced.

Opening independent local/SSH sockets in the desktop would duplicate host
configuration and shift identity pinning out of the daemon. Taking a
daemon-generated QR as an opaque image would hide its decoded identity and
require accepting untrusted markup. The chosen flow keeps network setup
in the manager and uses the QR implementation already in the application.
The resulting setup depends on the manager's host configuration and its
current authorization.

## Verification

The writer gate uses the native `paseo-desktop` feature and isolated
TypeScript daemons, including a private test relay. Exercise Add host,
Review, Trust and register; prove a different authenticated daemon is
selected and survives manager and destination reconnect. Measure mismatch
rejection against an invitation with a mismatching daemon ID. For local
and routed Pair device, cover decline, security docs, enabled relay,
endpoint-required, live enable and reload, override/startup refusal with
retry, config disable from a second client, unsupported feature and
disconnect whilst mounted. Export separate evidence for scanning the QR
on a second device, native cold-launch URL dispatch, and parity of all
entry points. Electron remains the shipped default.
