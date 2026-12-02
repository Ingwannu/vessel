import type { SavedPill } from "../bridge/composer-drafts";
import type { DraftFile } from "./tray-item";

export interface DraftReceipt {
  files: readonly string[];
  context: readonly SavedPill[];
}

export interface DraftView {
  text: string;
  files: readonly DraftFile[];
  context: readonly SavedPill[];
  ready: boolean;
  saving: boolean;
  problem: string | null;
}

export const EMPTY: DraftView = {
  text: "",
  files: [],
  context: [],
  ready: false,
  saving: false,
  problem: null,
};
