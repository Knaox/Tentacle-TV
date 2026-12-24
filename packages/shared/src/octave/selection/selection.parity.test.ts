/**
 * Parité de la SÉLECTION MULTIPLE d'Octave avec le cœur Rust (`core/crates/tentacle-core/src/octave/selection/`) —
 * cas communs `core/parity/octave/selection.cases.json` (suites de gestes) et `selection-actions.cases.json`
 * (gestes offerts, cœur groupé).
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { seededRandom } from "../octaveParityKit.parity.test";
import { bulkLikePlan } from "./bulkRules";
import { isDestructiveSelectionAction, selectionActions, SELECTION_ACTION_LABEL, type SelectionActionContext } from "./selectionActions";
import {
  applyGesture, clickGesture, EMPTY_SELECTION, isSelecting, openSelection, orderedKeys, pruneSelection, selectAll, type SelectionState,
} from "./selectionRules";

type Step =
  | { op: "click"; meta: boolean; ctrl: boolean; shift: boolean; selecting: boolean }
  | { op: "apply"; owner: string; order: string[]; key: string; gesture: "toggle" | "range" }
  | { op: "open"; owner: string }
  | { op: "selectAll"; owner: string; order: string[]; open: boolean }
  | { op: "prune"; owner: string; order: string[] }
  | { op: "ordered"; order: string[] };

const view = (state: SelectionState) => ({ owner: state.owner, keys: [...state.keys], anchor: state.anchor, open: state.open === true });

function randomSuites(): ParityInput<Step[]>[] {
  const out: ParityInput<Step[]>[] = [];
  for (let seed = 1; seed <= 120; seed += 1) {
    const rand = seededRandom(seed * 7_919);
    const pick = <T,>(list: readonly T[]): T => list[Math.floor(rand() * list.length)] as T;
    const lists: Record<string, string[]> = {
      a: Array.from({ length: 1 + Math.floor(rand() * 9) }, (_, i) => `t${i}`),
      b: Array.from({ length: Math.floor(rand() * 6) }, (_, i) => `u${i}`),
    };
    const steps: Step[] = [];
    for (let n = 0; n < 24; n += 1) {
      const owner = rand() < 0.8 ? "a" : "b";
      const order = lists[owner] as string[];
      const roll = rand();
      if (roll < 0.15) steps.push({ op: "click", meta: rand() < 0.3, ctrl: rand() < 0.2, shift: rand() < 0.3, selecting: rand() < 0.5 });
      else if (roll < 0.65 && order.length > 0) steps.push({ op: "apply", owner, order, key: rand() < 0.9 ? pick(order) : "absent", gesture: rand() < 0.6 ? "toggle" : "range" });
      else if (roll < 0.72) steps.push({ op: "open", owner });
      else if (roll < 0.8) steps.push({ op: "selectAll", owner, order, open: rand() < 0.3 });
      else if (roll < 0.92) {
        const shorter = order.filter(() => rand() > 0.3);
        if (rand() < 0.3) shorter.push(`n${n}`);
        lists[owner] = shorter;
        steps.push({ op: "prune", owner, order: shorter });
      } else steps.push({ op: "ordered", order });
    }
    out.push({ name: `suite tirée au sort n° ${seed}`, input: steps });
  }
  return out;
}

type ActionsInput = { context: SelectionActionContext; tracks: { key: string; liked: boolean; canLike: boolean }[] };

function randomActions(): ParityInput<ActionsInput>[] {
  const out: ParityInput<ActionsInput>[] = [];
  for (let seed = 1; seed <= 64; seed += 1) {
    const rand = seededRandom(seed * 104_729);
    const like = rand() < 0.3 ? null : { liked: rand() < 0.5 };
    const context: SelectionActionContext = {
      count: Math.floor(rand() * 4),
      canAddToPlaylist: rand() < 0.5,
      canQueue: rand() < 0.6,
      ...(rand() < 0.5 && { inQueue: rand() < 0.5 }),
      like,
      canRemove: rand() < 0.4,
    };
    const tracks = Array.from({ length: Math.floor(rand() * 5) }, (_, i) => ({ key: `t${i}`, liked: rand() < 0.5, canLike: rand() < 0.8 }));
    out.push({ name: `barre tirée au sort n° ${seed}`, input: { context, tracks } });
  }
  return out;
}

describe("parité — sélection multiple d'Octave", () => {
  parityCases("octave/selection.cases.json", randomSuites(), (steps) => {
    let state: SelectionState = EMPTY_SELECTION;
    return steps.map((step) => {
      switch (step.op) {
        case "click":
          return { gesture: clickGesture({ metaKey: step.meta, ctrlKey: step.ctrl, shiftKey: step.shift }, step.selecting) };
        case "apply":
          state = applyGesture(state, step.owner, step.order, step.key, step.gesture);
          return { state: view(state), selecting: isSelecting(state, step.owner) };
        case "open":
          state = openSelection(step.owner);
          return { state: view(state), selecting: isSelecting(state, step.owner) };
        case "selectAll":
          state = selectAll(step.owner, step.order, step.open);
          return { state: view(state), selecting: isSelecting(state, step.owner) };
        case "prune":
          state = pruneSelection(state, step.owner, step.order);
          return { state: view(state), selecting: isSelecting(state, step.owner) };
        case "ordered":
          return { keys: orderedKeys(step.order, state.keys) };
      }
    });
  });

  parityCases("octave/selection-actions.cases.json", randomActions(), ({ context, tracks }) => {
    const actions = selectionActions(context);
    type Row = { key: string; liked: boolean; canLike: boolean };
    const row = (t: unknown) => t as Row;
    const plan = bulkLikePlan(tracks as never, (t) => row(t).liked, (t) => row(t).canLike);
    return {
      actions: actions.map((id) => ({ id, label: SELECTION_ACTION_LABEL[id], destructive: isDestructiveSelectionAction(id) })),
      like: { liked: plan.liked, keys: plan.tracks.map((t) => (t as unknown as { key: string }).key) },
    };
  });
});
