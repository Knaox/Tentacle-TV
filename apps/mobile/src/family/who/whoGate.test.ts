import { beforeEach, describe, expect, it, vi } from "vitest";
import type { WhoBoard } from "@tentacle-tv/core/generated/WhoBoard";
import type { WhoOpening } from "@tentacle-tv/core/generated/WhoOpening";
import { askWhoGate, closeWhoGate, holdWhoGate, readWhoGate, resetWhoGate, type GateAsks } from "./whoGate";

const board = (name: string): WhoBoard => ({ tiles: [], stay: null, manager: name, canCancel: false, direct: false });
const opening = (over: Partial<WhoOpening>): WhoOpening => ({ known: true, asks: false, board: null, follow: false, leftSession: false, ...over });
const asks = (first: WhoOpening | null, fresh: { board: WhoBoard; imposes: boolean } | null = null): GateAsks => ({
  opening: vi.fn(async () => first), fresh: vi.fn(async () => fresh),
});

beforeEach(resetWhoGate);

describe("« Qui regarde ? » à l'ouverture", () => {
  it("la question se pose : l'écran, puis la liste fraîche le remplace", async () => {
    await askWhoGate(asks(opening({ asks: true, board: board("gardée"), follow: true }), { board: board("fraîche"), imposes: false }), false);
    expect(readWhoGate()).toEqual({ phase: "open", board: board("fraîche") });
  });

  it("jamais sous le doigt : un code se tape, la liste montrée reste", async () => {
    const slow = asks(opening({ asks: true, board: board("gardée"), follow: true }), { board: board("fraîche"), imposes: false });
    slow.fresh = async () => { holdWhoGate(true); return { board: board("fraîche"), imposes: false }; };
    await askWhoGate(slow, false);
    expect(readWhoGate().board?.manager).toBe("gardée");
  });

  it("l'app ouverte, le serveur l'impose encore — sauf si l'on a déjà choisi", async () => {
    await askWhoGate(asks(opening({ follow: true }), { board: board("née depuis"), imposes: true }), false);
    expect(readWhoGate().phase).toBe("open");
    resetWhoGate();
    const late = asks(opening({ follow: true }));
    late.fresh = async () => { closeWhoGate(); return { board: board("née depuis"), imposes: true }; };
    await askWhoGate(late, false);
    expect(readWhoGate().phase).toBe("closed");
  });

  it("sans moteur l'app s'ouvre ; la session pas encore relue, on attend", async () => {
    await askWhoGate(asks(opening({ known: false })), false);
    expect(readWhoGate().phase).toBe("asking");
    await askWhoGate(asks(null), false);
    expect(readWhoGate().phase).toBe("closed");
  });
});
