/**
 * Un FLOT de réactions et de GIF ne coupe jamais la socket (06/12, demande de Damien : « on doit
 * pouvoir spam les emojis ou gif sans être déconnecté »). Le chemin entier du serveur — analyse,
 * adhésion par appareil, débit, diffusion — et le battement d'une socket en séance : au-delà du
 * débit, le serveur ignore (le client tient la même règle et retient ce qui dépasse), il ne ferme
 * rien, ne répond aucune erreur, et une socket qui parle n'est jamais tenue pour morte.
 */

import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import type { JellyfinUser } from "../../middleware/auth";
import { startKeepalive, type KeepaliveSocket } from "../../routes/wsKeepalive";

vi.mock("../jellyfinCache", () => ({ invalidateByCarousel: () => undefined }));

type FakeSocket = { readyState: number; send: ReturnType<typeof vi.fn>; close: ReturnType<typeof vi.fn>; terminate: ReturnType<typeof vi.fn> };
const socket = (): FakeSocket => ({ readyState: 1, send: vi.fn(), close: vi.fn(), terminate: vi.fn() });
const sentTypes = (s: FakeSocket): string[] => s.send.mock.calls.map(([raw]) => (JSON.parse(String(raw)) as { type: string }).type);

let ws: typeof import("../wsManager");
let rooms: typeof import("./roomStore");
let gateway: typeof import("./gateway");

beforeAll(async () => {
  vi.useFakeTimers();
  ws = await import("../wsManager");
  rooms = await import("./roomStore");
  gateway = await import("./gateway");
});

const host: JellyfinUser = { userId: "u-hote", username: "Hôte", isAdmin: false };
const guest: JellyfinUser = { userId: "u-invite", username: "Invité", isAdmin: false };

describe("un flot de réactions et de GIF ne coupe rien", () => {
  let hostSocket: FakeSocket;
  let guestSocket: FakeSocket;

  beforeEach(() => {
    hostSocket = socket();
    guestSocket = socket();
    ws.addConnection(host.userId, hostSocket as never, "hash-hote");
    ws.addConnection(guest.userId, guestSocket as never, "hash-invite");
    const room = rooms.createRoom({ ...host, hasAvatar: false }, null);
    if (!room) throw new Error("salle non créée");
    rooms.addMember(room, { ...guest, hasAvatar: false });
  });

  afterEach(() => {
    rooms.removeMember(guest.userId);
    rooms.removeMember(host.userId);
    ws.removeConnection(host.userId, hostSocket as never, "hash-hote");
    ws.removeConnection(guest.userId, guestSocket as never, "hash-invite");
  });

  it("50 emojis en 5 s : tous diffusés, aucune erreur, aucune fermeture", () => {
    for (let i = 0; i < 50; i += 1) {
      gateway.handleWtMessage(host, { type: "wt:reaction", emoji: i % 2 ? "🔥" : "😂" }, hostSocket as never);
      vi.advanceTimersByTime(100);
    }
    // 20 d'un coup, puis 10 par seconde : en 5 s, le seau suffit aux 50.
    expect(sentTypes(guestSocket).filter((type) => type === "wt:reaction")).toHaveLength(50);
    expect(sentTypes(hostSocket)).not.toContain("wt:error");
    expect(hostSocket.close).not.toHaveBeenCalled();
    expect(hostSocket.terminate).not.toHaveBeenCalled();
  });

  it("20 GIF en 5 s : ce qui dépasse le débit est ignoré, la socket reste ouverte", () => {
    const url = "https://static.klipy.com/ii/x/y/z.gif";
    for (let i = 0; i < 20; i += 1) {
      gateway.handleWtMessage(host, { type: "wt:gif", url, w: 200, h: 150 }, hostSocket as never);
      vi.advanceTimersByTime(250);
    }
    const relayed = sentTypes(guestSocket).filter((type) => type === "wt:gif").length;
    // Six d'affilée, puis un par seconde : 6 + ~5 en 5 s ; le reste n'est pas une faute.
    expect(relayed).toBeGreaterThanOrEqual(10);
    expect(relayed).toBeLessThan(20);
    expect(sentTypes(hostSocket)).not.toContain("wt:error");
    expect(hostSocket.close).not.toHaveBeenCalled();
    expect(hostSocket.terminate).not.toHaveBeenCalled();
  });
});

describe("le battement d'une socket en séance pendant un flot", () => {
  /** Une socket factice qui garde ses écouteurs, pour y faire « parler » le client. */
  function talkingSocket() {
    const listeners: Record<string, Array<() => void>> = { pong: [], message: [] };
    const fake = {
      readyState: 1,
      ping: vi.fn(),
      terminate: vi.fn(),
      on: (event: "pong" | "message", listener: () => void) => listeners[event].push(listener),
      off: (event: "pong" | "message", listener: () => void) => {
        listeners[event] = listeners[event].filter((l) => l !== listener);
      },
      say: () => listeners.message.forEach((l) => l()),
    };
    return fake;
  }

  it("un client qui envoie sans cesse n'est jamais tenu pour mort", () => {
    const fake = talkingSocket();
    const stop = startKeepalive(fake as unknown as KeepaliveSocket, () => true);
    // Une minute de flot : un message toutes les 100 ms, aucun pong (le client est occupé à envoyer).
    for (let i = 0; i < 600; i += 1) {
      fake.say();
      vi.advanceTimersByTime(100);
    }
    expect(fake.terminate).not.toHaveBeenCalled();
    stop();
  });
});
