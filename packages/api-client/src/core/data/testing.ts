/**
 * Un MOTEUR DE DOUBLURE et un écran monté pour de vrai (React, sans DOM), pour les essais des crochets.
 */
import { act, createElement, type ReactNode } from "react";
import { createRoot, type Root } from "react-dom/client";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { createCoreDoor, type CoreEvent, type Intent } from "@tentacle-tv/core";
import type { FreshnessTable } from "@tentacle-tv/core/generated/FreshnessTable";
import { provideCoreDoor } from "../coreDoorStore";

const g = globalThis as Record<string, unknown>;
g.IS_REACT_ACT_ENVIRONMENT = true;
g.window ??= globalThis;
const doc: Record<string, unknown> = { nodeType: 9, activeElement: null, addEventListener() {}, removeEventListener() {} };
doc.defaultView = { document: doc, HTMLIFrameElement: class {} };
const container = {
  nodeType: 1, tagName: "DIV", nodeName: "DIV", namespaceURI: "http://www.w3.org/1999/xhtml",
  ownerDocument: doc, addEventListener() {}, removeEventListener() {},
};

/** Un extrait du tableau du moteur, à la forme que `core/…/freshness` rend. */
export const TABLE: FreshnessTable = {
  defaultFreshMs: 30_000, keepMs: 1_800_000, settledMs: 3_000, launchPatienceMs: 100,
  splits: [{ key: "library.homeRowCards", field: "row" }, { key: "octave.music", field: "call" }],
  reads: [
    { key: "text", freshMs: null, about: [], titles: "no", launch: false, named: null },
    { key: "library.homeRowCards", freshMs: 30_000, about: [], titles: "ifShown", launch: true, named: null },
    { key: "library.homeRowCards:resume", freshMs: 30_000, about: ["resume"], titles: "ifShown", launch: true, named: null },
    { key: "library.homeRowCards:latest", freshMs: 30_000, about: ["latest"], titles: "ifShown", launch: true, named: null },
    { key: "library.ficheView", freshMs: 30_000, about: [], titles: "any", launch: false, named: null },
    { key: "octave.music:playlist", freshMs: 30_000, about: ["musicPlaylists"], titles: "no", launch: false, named: "id" },
    { key: "octave.listPage", freshMs: 30_000, about: ["musicPlaylists", "musicOrders"], titles: "no", launch: false, named: "key" },
    { key: "octave.music:playlists", freshMs: 60_000, about: ["musicPlaylists"], titles: "no", launch: false, named: null },
    { key: "library.navBar", freshMs: 30_000, about: ["navigation"], titles: "no", launch: true, named: null },
  ],
  rereads: [{ key: "library.navBarPin", read: "navBar", fields: ["core"] }],
};

type Handler = (intent: Record<string, unknown>) => unknown;
/** Ce que rend un `Handler` pour refuser. */
export const refuse = (code: string): unknown => ({ refused: code });

export class FakeCore {
  /** Les questions reçues, `domaine.type`, dans l'ordre — hors celles du cache lui-même. */
  asked: string[] = [];
  kept: { intent: unknown; data: unknown; savedAtMs: number }[] = [];
  private handlers = new Map<string, Handler>();
  private listener: (json: string) => void = () => {};
  readonly client = new QueryClient();
  private roots: Root[] = [];

  on(name: string, handler: Handler): this {
    this.handlers.set(name, handler);
    return this;
  }

  /** `instead` : ce que le moteur répond autrement qu'à l'ordinaire, dès sa première question. */
  async start(instead: Record<string, Handler> = {}): Promise<this> {
    this.on("freshness.table", () => TABLE).on("freshness.launch", () => this.kept);
    this.on("capabilities.features", () => ({ settled: true, features: [] }));
    for (const [name, handler] of Object.entries(instead)) this.on(name, handler);
    await provideCoreDoor(
      createCoreDoor({
        start: async () => 0,
        subscribe: (listener) => {
          this.listener = listener;
        },
        dispatch: async (json) => {
          const intent = JSON.parse(json) as Record<string, unknown>;
          const name = `${String(intent.domain)}.${String(intent.type)}`;
          if (!name.startsWith("freshness.") && !name.startsWith("capabilities.")) this.asked.push(name);
          const data = await this.handlers.get(name)?.(intent);
          if (data === undefined) return JSON.stringify({ status: "refused", code: "invalid_intent" });
          if (typeof data === "object" && data !== null && "refused" in data) return JSON.stringify({ status: "refused", code: data.refused });
          return JSON.stringify({ status: "ok", domain: intent.domain, type: intent.type, data });
        },
      }),
    );
    return this;
  }

  /** Un évènement du moteur, tout de suite (dans un `settle`). */
  say(event: CoreEvent): void {
    this.listener(JSON.stringify(event));
  }

  emit(event: CoreEvent): Promise<void> {
    return this.settle(() => this.say(event));
  }

  /** Laisse passer les réponses et les redessins (et le temps de réunir des nouvelles). */
  async settle(work: () => unknown = () => {}): Promise<void> {
    // Deux temps : React ne monte l'écran (et ne pose sa question) qu'à la fin du premier.
    await act(async () => {
      await work();
    });
    await act(async () => {
      // Des TOURS, pas une durée : sur une machine chargée, une seule longue attente peut n'en laisser passer qu'un.
      for (let turn = 0; turn < 20; turn += 1) await new Promise((resolve) => setTimeout(resolve, 5));
    });
  }

  async mount(screen: ReactNode): Promise<(next: ReactNode) => Promise<void>> {
    const root = createRoot(container as never);
    this.roots.push(root);
    const show = (next: ReactNode): Promise<void> =>
      this.settle(() => root.render(createElement(QueryClientProvider, { client: this.client }, next)));
    await show(screen);
    return show;
  }

  /** Combien de fois cette question a été posée. */
  count(name: string): number {
    return this.asked.filter((asked) => asked === name).length;
  }

  async stop(): Promise<void> {
    await act(async () => {
      for (const root of this.roots) root.unmount();
    });
    this.client.clear();
    await provideCoreDoor(null);
  }
}

export const homeRow = (row: "resume" | "latest"): Extract<Intent, { domain: "library"; type: "homeRowCards" }> => ({ domain: "library", type: "homeRowCards", row });
