import { configure, onReactionError } from "mobx";

configure({
  enforceActions: "always",
  computedRequiresReaction: true,
  reactionRequiresObservable: true,
  observableRequiresReaction: true,
});

onReactionError((error: unknown, derivation) =>
  console.error(`mobx reaction failed, runId: ${derivation.runId_}`, error),
);
