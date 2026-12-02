// The trays of this tab, one per composer (a session, or the new-session
// page), and the hand-over of the new-session page's files to the session
// it created.

import { Tray } from "./tray";

/** The trays of this tab, by composer. */
const trays = new Map<string, Tray>();
const retained = new WeakMap<Tray, number>();

/** The most trays kept: a tray for each of the last sessions written in
 * is enough; the oldest is dropped beyond it. */
const TRAYS = 16;

/** The tray of composer `key` (a session id, or the new-session page's
 * `new`), made when first asked. */
export function trayOf(key: string): Tray {
  const found = trays.get(key);
  if (found !== undefined) {
    // Most recent last, so the first is the one to drop.
    trays.delete(key);
    trays.set(key, found);
    return found;
  }
  const made = new Tray();
  trays.set(key, made);
  if (trays.size > TRAYS) {
    const oldest = [...trays].find(
      ([, candidate]) =>
        !retained.has(candidate) &&
        !candidate.takingQueued &&
        candidate.queuedBlocks.get().length === 0,
    )?.[0];
    if (oldest !== undefined) {
      trays.get(oldest)?.dispose();
      trays.delete(oldest);
    }
  }
  return made;
}

/** A mounted editor must not mistake cache eviction for a user removal. */
export function retainTray(tray: Tray): () => void {
  retained.set(tray, (retained.get(tray) ?? 0) + 1);
  return () => {
    const remaining = (retained.get(tray) ?? 1) - 1;
    if (remaining === 0) retained.delete(tray);
    else retained.set(tray, remaining);
  };
}

/** Taking a server row needs a retained tray until the reply and until
 * its carried blocks are sent. A temporary tray has no such slot. */
export function reserveQueueTake(key: string, tray: Tray): boolean {
  if (trays.get(key) !== tray || tray.takingQueued) return false;
  tray.takingQueued = true;
  return true;
}

/** Give the new-session page's files to the session it created: the
 * session's composer uploads them once its agent is ready. */
export function handOver(from: string, to: string): void {
  const tray = trays.get(from);
  if (tray === undefined) {
    return;
  }
  trays.delete(from);
  trays.get(to)?.dispose();
  trays.set(to, tray);
}

/** Sessions the new-session page created with files: their first prompt
 * is sent by the session's composer once the agent can take it. */
const firstSends = new Set<string>();

/** Ask `session`'s composer to send its draft and files once it can. */
export function sendWhenReady(session: string): void {
  firstSends.add(session);
}

/** Whether `session`'s composer was asked to send once it can; the ask
 * is taken (a second composer of the same session does not send again). */
export function takeFirstSend(session: string): boolean {
  return firstSends.delete(session);
}
