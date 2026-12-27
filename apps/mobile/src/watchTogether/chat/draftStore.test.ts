import { describe, expect, it, vi } from "vitest";

vi.mock("react", () => ({ useSyncExternalStore: vi.fn() }));
const { readDraft, writeDraft } = await import("./draftStore");

describe("le message en cours d'écriture", () => {
  it("vit hors de l'écran : le chat remonté ailleurs le retrouve", () => {
    writeDraft("J'ai le pop-c");
    expect(readDraft()).toBe("J'ai le pop-c");
    writeDraft("");
    expect(readDraft()).toBe("");
  });
});
