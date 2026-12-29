import { describe, expect, it, vi } from "vitest";

const door = vi.hoisted(() => ({ tell: (_event: unknown): void => undefined }));
vi.mock("@tentacle-tv/api-client", () => ({
  onCoreDoorReady: (ready: (door: { subscribe: (listener: (event: unknown) => void) => void }) => void) => ready({ subscribe: (listener) => { door.tell = listener; } }),
}));

const { clearHeart, heartOf, setHeart } = await import("./hearts");

describe("le cœur montré avant la réponse du serveur", () => {
  it("posé au doigt, défait par le moteur si le serveur refuse", () => {
    setHeart("jf:a", true);
    expect(heartOf("jf:a")).toBe(true);
    door.tell({ domain: "octave", type: "heartChanged", key: "jf:a", on: false });
    expect(heartOf("jf:a")).toBe(false);
  });

  it("annoncé par le serveur, la donnée fait foi", () => {
    setHeart("jf:b", true);
    clearHeart("jf:b");
    expect(heartOf("jf:b")).toBeUndefined();
  });
});
