import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { SocketCarrier } from "./socketCarrier";

const opened = vi.fn();
class NoSocket {
  constructor(url: string) { opened(url); }
}

describe("une connexion portée par le moteur", () => {
  let socket: typeof import("./tentacleSocket");
  let channel: typeof import("./sessionChannel");
  const hold = vi.fn();
  const send = vi.fn();
  const retry = vi.fn();
  const carrier: SocketCarrier = { hold, send, retry };

  beforeEach(async () => {
    vi.resetModules();
    vi.useFakeTimers();
    for (const spy of [opened, hold, send, retry]) spy.mockClear();
    vi.stubGlobal("WebSocket", NoSocket);
    socket = await import("./tentacleSocket");
    channel = await import("./sessionChannel");
    socket.setWsBackendUrl("http://serveur.test");
  });
  afterEach(() => {
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });

  it("n'ouvre aucune connexion d'ici, ne s'annonce pas, ne bat pas", () => {
    const here = socket.carrySocket(carrier);
    channel.configureSessionChannel({ deviceId: () => "appareil" });
    socket.acquireSocket("jeton");
    expect(hold).toHaveBeenLastCalledWith(true);
    here.status("open");
    vi.advanceTimersByTime(120_000);
    expect(opened).not.toHaveBeenCalled();
    // Un seul envoi : la mesure d'horloge de l'ouverture, comme avant.
    expect(send.mock.calls.map(([message]) => message.type)).toEqual(["ping"]);
  });

  it("ses messages et son état arrivent aux mêmes consommateurs, et ce qu'ils disent repart par lui", () => {
    const here = socket.carrySocket(carrier);
    const heard = vi.fn();
    const seen: string[] = [];
    socket.subscribeSocket(heard);
    socket.onSocketStatus((status) => seen.push(status));
    socket.acquireSocket("jeton");
    expect(socket.sendSocketMessage({ type: "wt:syncRequest" })).toBe(false);
    here.status("open");
    here.message({ type: "notifications:update", action: "refresh" });
    expect(heard).toHaveBeenCalledWith({ type: "notifications:update", action: "refresh" });
    expect(socket.sendSocketMessage({ type: "wt:syncRequest" })).toBe(true);
    expect(send).toHaveBeenLastCalledWith({ type: "wt:syncRequest" });
    here.status("closed");
    expect(seen).toEqual(["idle", "open", "closed"]);
    socket.reconnectSocketNow();
    expect(retry).toHaveBeenCalledOnce();
  });

  it("la garde tant que quelqu'un écoute, puis la rend", () => {
    socket.carrySocket(carrier);
    const releases = [socket.acquireSocket("jeton"), socket.acquireSocket("jeton")];
    releases[0]?.();
    vi.advanceTimersByTime(1_000);
    expect(hold).toHaveBeenLastCalledWith(true);
    releases[1]?.();
    vi.advanceTimersByTime(1_000);
    expect(hold).toHaveBeenLastCalledWith(false);
  });

  it("abonnée après l'ouverture, ou de nouveau : elle sait que le serveur suit sa lecture, et redit la sienne", () => {
    const here = socket.carrySocket(carrier);
    channel.configureSessionChannel({ deviceId: () => "appareil" });
    const greeted = () => {
      here.status("open");
      here.message({ type: "session:ready", reporting: true, remoteControl: true });
    };
    const playing = { itemId: "titre" } as never;
    channel.declarePlayback(playing, () => playing);
    socket.acquireSocket("jeton");
    greeted();
    expect(channel.getChannelStatus()).toEqual({ reporting: true, remoteControl: true });
    expect(send).toHaveBeenCalledWith({ type: "playback:declare", state: playing });
    // Un profil quitté : tout se lâche, puis se reprend sur la même connexion.
    socket.resetSocketSession();
    expect(hold).toHaveBeenLastCalledWith(false);
    expect(channel.isChannelReporting()).toBe(false);
    socket.resumeSocketSession("autre");
    expect(hold).toHaveBeenLastCalledWith(true);
    greeted();
    expect(channel.isChannelReporting()).toBe(true);
  });

  it("le moteur absent : la connexion se tient de nouveau ici", () => {
    socket.carrySocket(carrier);
    socket.acquireSocket("jeton");
    expect(opened).not.toHaveBeenCalled();
    socket.carrySocket(null);
    expect(opened).toHaveBeenCalledWith("ws://serveur.test/api/ws");
  });
});
