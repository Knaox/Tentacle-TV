import { beforeEach, describe, expect, it, vi } from "vitest";

const ask = vi.fn();
const toast = vi.fn();
vi.mock("react-native", () => ({ Linking: { openURL: vi.fn() } }));
vi.mock("@tentacle-tv/api-client", () => ({ askOrRefuse: ask }));
vi.mock("@/kit/shell", () => ({ toast }));

const { createBridgeHandler } = await import("./pluginBridge");
const { titleOfMessage } = await import("./openLibraryTitle");

const push = vi.fn();
/** La page envoie son message ; le moteur répond ; on attend la suite. */
async function send(message: Record<string, unknown>): Promise<void> {
  createBridgeHandler({ push } as never)({ nativeEvent: { data: JSON.stringify({ type: "NAVIGATE_MEDIA", ...message }) } });
  await new Promise((resolve) => { setTimeout(resolve, 0); });
}

describe("« Ouvrir ce titre » depuis la page web d'une extension", () => {
  beforeEach(() => { vi.clearAllMocks(); });

  it("le moteur trouve le titre : sa fiche s'ouvre", async () => {
    ask.mockResolvedValue({ mediaType: "movie", tmdbId: 603, itemId: "abc123" });
    await send({ tmdbId: 603, mediaType: "movie" });
    expect(ask).toHaveBeenCalledWith({ domain: "extensions", type: "viewTitle", title: "movie:603" });
    expect(push).toHaveBeenCalledWith("/media/abc123");
    expect(toast).not.toHaveBeenCalled();
  });

  it("absent de la bibliothèque, ou serveur muet : l'app le dit, elle ne reste pas sans réponse", async () => {
    ask.mockResolvedValue({ mediaType: "tv", tmdbId: 1399, itemId: null });
    await send({ tmdbId: 1399, mediaType: "tv" });
    ask.mockRejectedValue(new Error("server_unavailable"));
    await send({ tmdbId: 1399, mediaType: "tv" });
    expect(push).not.toHaveBeenCalled();
    expect(toast).toHaveBeenCalledTimes(2);
  });

  it("un message illisible ne demande rien", async () => {
    await send({ tmdbId: "603&userId=x", mediaType: "movie" });
    await send({ tmdbId: -4, mediaType: "movie" });
    await send({ mediaType: "movie" });
    expect(ask).not.toHaveBeenCalled();
    expect(titleOfMessage({ tmdbId: "1399", mediaType: "series" })).toBe("tv:1399");
  });
});
