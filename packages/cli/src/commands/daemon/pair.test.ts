import { mkdtemp, rm, readFile, writeFile } from "node:fs/promises";
import { existsSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test, expect } from "vitest";
import { resolveLocalPairingOffer } from "./pair.js";

test("offline pairing requires relay consent and saves it in the selected home", async () => {
  const root = await mkdtemp(path.join(tmpdir(), "paseo-offline-pair-"));
  const home = path.join(root, "home");
  try {
    expect(await resolveLocalPairingOffer({ paseoHome: home })).toMatchObject({
      relayEnabled: false,
      url: null,
      relayEndpointRequired: true,
    });
    expect(existsSync(home)).toBe(false);
    // Vessel: consent alone never falls back to Paseo's hosted relay; it needs the user's endpoint.
    expect(await resolveLocalPairingOffer({ paseoHome: home, enableRelay: true })).toMatchObject({
      relayEnabled: false,
      url: null,
      relayEndpointRequired: true,
    });
    const configPath = path.join(home, "config.json");
    const config = JSON.parse(await readFile(configPath, "utf8"));
    config.daemon.relay.endpoint = "relay.example.com:443";
    await writeFile(configPath, JSON.stringify(config, null, 2));
    const offer = await resolveLocalPairingOffer({ paseoHome: home, enableRelay: true });
    expect(offer.relayEnabled).toBe(true);
    expect(offer.relayEndpointRequired).toBeUndefined();
    // No app.baseUrl and no Paseo hosted app: the offer is the bare code the Vessel app reads.
    expect(offer.url).toMatch(/^#offer=/);
    expect(
      JSON.parse(await readFile(path.join(home, "config.json"), "utf8")).daemon.relay.enabled,
    ).toBe(true);
    expect(existsSync(path.join(home, "server-id"))).toBe(true);
    expect(existsSync(path.join(home, "daemon-keypair.json"))).toBe(true);
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});
