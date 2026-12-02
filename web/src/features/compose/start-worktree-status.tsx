// The approval and setup prompts belong to one launcher attempt.

import { Spinner } from "../../ui/kit";
import { ApprovalDialog } from "../projects/approval-dialog";
import { SetupCard } from "../workspace/setup-card";
import type { Step } from "./start-worktree";

export type Approval = "approve" | "skip" | "cancel";
export type Failure = "retry" | "start" | "stop";

export function StartWorktreeStatus({
  step,
  project,
  label,
  approve,
  decide,
}: {
  step: Step;
  project: string | null;
  label: string;
  approve: (choice: Approval) => () => void;
  decide: (choice: Failure) => () => void;
}) {
  return step.kind === "making" ? (
    <p className="new-session-note" role="status">
      <Spinner size={12} /> Making the worktree…
    </p>
  ) : step.kind === "refused" ? (
    <p className="new-session-error" role="alert">
      {step.message}
    </p>
  ) : step.kind === "approval" ? (
    <ApprovalDialog
      commands={step.commands}
      compared={step.compared}
      where={`in a new worktree of ${project ?? "the project"} on ${label}`}
      busy={step.busy}
      onApprove={approve("approve")}
      onSkip={approve("skip")}
      onClose={approve("cancel")}
    />
  ) : step.kind === "setup" ? (
    <SetupCard
      branch={step.branch}
      setup={step.setup}
      log={step.log}
      commands={step.commands}
      {...(step.setup.state === "failed"
        ? {
            onRetry: decide("retry"),
            onStart: decide("start"),
            onStop: decide("stop"),
          }
        : {})}
    />
  ) : null;
}
