/**
 * Parité du parcours de l'assistant et de son aide avec le cœur Rust
 * (`core/crates/tentacle-core/src/setup/`) — cas communs `core/parity/setup/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { setupDocUrl, type SetupDocTopic, SETUP_DOC_PATHS } from "./setupDocLinks";
import {
  nextStep, previousStep, setupActionAllowed, setupFlowLength, setupFlowSteps, setupStage,
  type SetupAction, type SetupFlowShape, type SetupFlowState, type SetupPath, type SetupStep,
} from "./setupFlowContract";
import { SETUP_HELP, setupHelpTopic } from "./setupHelp";

const STEPS = Object.keys(SETUP_HELP) as SetupStep[];
const PATHS: Array<SetupPath | null> = [null, "fresh", "configured"];

const SHAPES: ParityInput<SetupFlowShape>[] = PATHS.flatMap((path) =>
  [false, true].flatMap((needsCode) => [false, true].flatMap((noLibraries) => [false, true].map((asksTmdb) => ({
    name: `${path ?? "sans choix"}, code ${needsCode}, vide ${noLibraries}, TMDB ${asksTmdb}`,
    input: { needsCode, path, noLibraries, asksTmdb },
  })))));

const selection = (path: SetupPath) => ({ url: "http://jf:8096", serverId: "s", serverName: "Salon", version: "10.11.0", inStack: false, path });
const FLOWS: Array<[string, SetupFlowState]> = [
  ["base fermée", { databasePending: true, selection: selection("fresh"), linked: true }],
  ["rien de choisi", { databasePending: false, selection: null, linked: false }],
  ["neuf, pas relié", { databasePending: false, selection: selection("fresh"), linked: false }],
  ["neuf, relié", { databasePending: false, selection: selection("fresh"), linked: true }],
  ["configuré, pas relié", { databasePending: false, selection: selection("configured"), linked: false }],
  ["configuré, relié", { databasePending: false, selection: selection("configured"), linked: true }],
  ["configuré vide, relié", { databasePending: false, selection: selection("configured"), linked: true, noLibraries: true }],
  ["configuré vide, pas relié", { databasePending: false, selection: selection("configured"), linked: false, noLibraries: true }],
];
const ACTIONS: SetupAction[] = [
  "select", "initialize", "connect", "verify", "browse", "createLibraries", "readLibraries", "advice", "segments", "tmdb", "complete",
  "detectJellyfin", "installJellyfin", "startJellyfin", "pickFolder",
];

describe("parcours de l'assistant — parité", () => {
  parityCases("setup/flow.cases.json", SHAPES, (shape) => {
    const steps = setupFlowSteps(shape);
    return {
      steps,
      length: setupFlowLength(shape),
      moves: STEPS.map((step) => ({ step, previous: previousStep(steps, step), next: nextStep(steps, step) })),
    };
  });
  parityCases("setup/stage.cases.json", FLOWS.map(([name, input]) => ({ name, input })), (flow) => ({
    stage: setupStage(flow),
    allowed: ACTIONS.filter((action) => setupActionAllowed(action, flow)),
  }));
  const HELP = STEPS.flatMap((step) => [false, true].flatMap((noLibraries) => [null, "windows-app"].flatMap((packaging) =>
    ["fr-FR", "en", "FR", "de"].map((language) => ({
      name: `${step}, vide ${noLibraries}, ${packaging ?? "image"}, ${language}`,
      input: { step, noLibraries, packaging, language },
    })))));
  parityCases("setup/help.cases.json", HELP, ({ step, noLibraries, packaging, language }) => {
    const topic = setupHelpTopic(step, noLibraries, packaging as "windows-app" | null);
    return { questions: SETUP_HELP[step], topic, url: topic ? setupDocUrl(topic, language) : null };
  });
  const TOPICS = (Object.keys(SETUP_DOC_PATHS) as SetupDocTopic[]).map((topic) => ({ name: topic, input: { topic } }));
  parityCases("setup/docs.cases.json", TOPICS, ({ topic }) => ({ fr: setupDocUrl(topic, "fr"), en: setupDocUrl(topic, "en-GB") }));
});
