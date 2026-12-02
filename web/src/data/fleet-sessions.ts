// A machine's sessions as the fleet keeps them (fleet.ts): a list read
// again with the objects of the one before kept where nothing changed,
// and a session the node just answered with put in, or taken out, at
// once. Pure: the fleet's store applies them. Divided from fleet.ts when
// the page's join made it pass its budget (milestone 11).

import type { Bridge, LinkState } from "../bridge/client";
import type { NodeKey, NodeStatus } from "../wire/bridge";
import type { SessionInfo } from "../wire/proto";
import type { FleetState } from "./fleet";
import { entriesOf } from "./records";
import type { Store } from "./store";

/** `next` with the objects of `previous` kept where nothing changed, so
 * React re-renders only the rows that did. */
export function keep(
  previous: readonly SessionInfo[] | undefined,
  next: SessionInfo[],
): readonly SessionInfo[] {
  if (previous === undefined) {
    return next;
  }
  const byId = new Map(previous.map((session) => [session.id, session]));
  const kept = next.map((session) => {
    const old = byId.get(session.id);
    return old !== undefined && JSON.stringify(old) === JSON.stringify(session)
      ? old
      : session;
  });
  const same =
    kept.length === previous.length &&
    kept.every((session, index) => session === previous[index]);
  return same ? previous : kept;
}

/** `state` with `session` in `node`'s list: where it was, or first. A
 * machine whose list was never read is left as it is. */
export function withSession(
  state: FleetState,
  node: NodeKey,
  session: SessionInfo,
): FleetState {
  const before = state.sessions[node];
  if (before === undefined) {
    return state;
  }
  const found = before.some((listed) => listed.id === session.id);
  const after = found
    ? before.map((listed) => (listed.id === session.id ? session : listed))
    : [session, ...before];
  return { ...state, sessions: { ...state.sessions, [node]: after } };
}

/** `state` without the session `id` in `node`'s list. */
export function withoutSession(
  state: FleetState,
  node: NodeKey,
  id: SessionInfo["id"],
): FleetState {
  const before = state.sessions[node];
  if (before === undefined) {
    return state;
  }
  const after = before.filter((listed) => listed.id !== id);
  return { ...state, sessions: { ...state.sessions, [node]: after } };
}

export interface SessionDirectory {
  link: LinkState;
  connection: NodeStatus;
  sessions: readonly SessionInfo[];
}

/** Complete directory from this node key's current admission, if known. */
export function sessionDirectory(
  state: FleetState,
  node: NodeKey,
): readonly SessionInfo[] | undefined {
  const directory = state.sessionDirectories?.[node];
  return state.link.kind === "open" &&
    directory?.link === state.link &&
    directory.connection.state === "connected" &&
    directory.connection === state.statuses[node]
    ? directory.sessions
    : undefined;
}

/** Reuse session.list. Only its newest successful reply on the same
 * admission can establish absence; optimistic row patches provide no proof. */
export class SessionDirectories {
  readonly #bridge: Pick<Bridge, "call">;
  readonly #store: Store<FleetState>;
  readonly #reads = new Map<NodeKey, symbol>();

  constructor(bridge: Pick<Bridge, "call">, store: Store<FleetState>) {
    this.#bridge = bridge;
    this.#store = store;
  }

  async read(node: NodeKey): Promise<SessionInfo[]> {
    const { link, statuses } = this.#store.get();
    const connection = statuses[node];
    const ticket = Symbol();
    this.#reads.set(node, ticket);
    const settle = (sessions?: SessionInfo[]) => {
      if (this.#reads.get(node) !== ticket) return;
      this.#reads.delete(node);
      this.#store.update((state) => {
        if (
          state.link !== link ||
          state.statuses[node] !== connection ||
          state.book?.some(({ key }) => key === node) !== true
        )
          return state;
        const directories = state.sessionDirectories ?? {};
        const previous = directories[node];
        if (sessions === undefined) {
          if (previous === undefined) return state;
          const remaining = Object.fromEntries(
            entriesOf(directories).filter(([key]) => key !== node),
          );
          return { ...state, sessionDirectories: remaining };
        }
        const before = state.sessions[node];
        const after = keep(before, sessions);
        const directory =
          link.kind === "open" && connection?.state === "connected"
            ? previous?.sessions === before
              ? after
              : keep(previous?.sessions, sessions)
            : undefined;
        const nextDirectories =
          directory !== undefined &&
          connection !== undefined &&
          (directory !== previous?.sessions ||
            link !== previous.link ||
            connection !== previous.connection)
            ? {
                ...directories,
                [node]: { link, connection, sessions: directory },
              }
            : directories;
        if (before === after && nextDirectories === directories) return state;
        return {
          ...state,
          sessions:
            before === after
              ? state.sessions
              : { ...state.sessions, [node]: after },
          sessionDirectories: nextDirectories,
        };
      });
    };
    try {
      const sessions = await this.#bridge.call(node, "session.list", null);
      settle(sessions);
      return sessions;
    } catch (error) {
      settle();
      throw error;
    }
  }
}
