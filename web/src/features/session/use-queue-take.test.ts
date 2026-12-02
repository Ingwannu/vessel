import { describe, expect, it } from "vitest";

import { mergeTakenText, supportsQueueTake } from "./use-queue-take";

describe("edit a queued prompt in the composer", () => {
  it("activates only after assignment and for a compatible machine", () => {
    expect(supportsQueueTake(49, null)).toBe(false);
    expect(supportsQueueTake(null, 70)).toBe(false);
    expect(supportsQueueTake(69, 70)).toBe(false);
    expect(supportsQueueTake(70, 70)).toBe(true);
  });

  it("keeps the draft typed during the removal request", () => {
    expect(mergeTakenText("", "queued")).toBe("queued");
    expect(mergeTakenText("typed", "queued")).toBe("typed\n\nqueued");
    expect(mergeTakenText("typed", "")).toBe("typed");
  });
});
