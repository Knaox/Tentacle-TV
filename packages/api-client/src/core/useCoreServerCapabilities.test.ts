/**
 * Le crochet des capacités, monté pour de vrai (React, sans DOM) : un écran
 * reçoit l'ensemble tout de suite, n'est pas rendu une seconde fois quand le
 * cœur confirme, et l'est une fois — avec l'ensemble du cœur — quand il diffère.
 */
import { act, createElement } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createCoreDoor, type CoreHabit } from "@tentacle-tv/core";
import { resolveServerCapabilities, type ServerCapabilitiesSource } from "@tentacle-tv/shared";
import { settledServerCapabilities, useCoreServerCapabilities } from "./coreCapabilities";
import { provideCoreDoor } from "./coreDoorStore";

const g = globalThis as Record<string, unknown>;
g.IS_REACT_ACT_ENVIRONMENT = true;
g.window ??= globalThis;
const doc: Record<string, unknown> = { nodeType: 9, activeElement: null, addEventListener() {}, removeEventListener() {} };
doc.defaultView = { document: doc, HTMLIFrameElement: class {} };
const container = {
  nodeType: 1, tagName: "DIV", nodeName: "DIV", namespaceURI: "http://www.w3.org/1999/xhtml",
  ownerDocument: doc, addEventListener() {}, removeEventListener() {},
};

/** Un cœur de doublure, qui répond ce que `answer` tire de la configuration. */
function fakeHabit(answer: (source: ServerCapabilitiesSource) => string[]): CoreHabit {
  return {
    start: async () => 0,
    dispatch: async (intentJson) => {
      const { source } = JSON.parse(intentJson) as { source: ServerCapabilitiesSource };
      return JSON.stringify({ status: "ok", domain: "capabilities", type: "resolve", data: { capabilities: answer(source), missing: [], newestMissingSince: null } });
    },
    subscribe: () => {},
  };
}

let roots: Root[] = [];
let renders: string[][] = [];

function Rig({ config }: { config: ServerCapabilitiesSource | undefined }) {
  renders.push([...useCoreServerCapabilities(config)]);
  return null;
}

async function mount(config: ServerCapabilitiesSource | undefined): Promise<void> {
  const root = createRoot(container as never);
  roots.push(root);
  await act(async () => {
    root.render(createElement(Rig, { config }));
  });
}

beforeEach(async () => {
  renders = [];
  await provideCoreDoor(null);
});

afterEach(async () => {
  await act(async () => {
    for (const root of roots) root.unmount();
  });
  roots = [];
  vi.restoreAllMocks();
});

describe("useCoreServerCapabilities, monté", () => {
  it("le cœur confirme : un seul rendu, l'ensemble dès la première image", async () => {
    await provideCoreDoor(createCoreDoor(fakeHabit((source) => [...resolveServerCapabilities(source)])));
    const config = { capabilities: ["trailers.preview", "music.library"] };
    await mount(config);
    await act(async () => {
      await settledServerCapabilities(config);
    });
    expect(renders).toEqual([["trailers.preview", "music.library"]]);
  });

  it("le cœur diffère : l'écran est rendu une fois de plus, avec l'ensemble du cœur", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => {});
    await provideCoreDoor(createCoreDoor(fakeHabit(() => ["trailers.preview"])));
    const config = { capabilities: ["trailers.preview", "music.library"] };
    await mount(config);
    await act(async () => {
      await settledServerCapabilities(config);
    });
    expect(renders).toEqual([["trailers.preview", "music.library"], ["trailers.preview"]]);
  });

  it("pas de configuration : aucune capacité, sans rien demander au cœur", async () => {
    const dispatch = vi.fn(async () => "");
    await provideCoreDoor(createCoreDoor({ start: async () => 0, dispatch, subscribe: () => {} }));
    await mount(undefined);
    expect(renders).toEqual([[]]);
    expect(dispatch).not.toHaveBeenCalled();
  });
});
