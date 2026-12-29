import { describe, expect, it, vi } from "vitest";
import { applyRemoteGesture, type RemoteTarget } from "./remoteGesture";
import { remainingAt } from "./useMessageCountdown";

function player(paused = false) {
  const target = {
    stop: vi.fn(), pause: vi.fn(), play: vi.fn(), isPaused: () => paused, seekTo: vi.fn(), positionSeconds: () => 25,
    next: vi.fn(), previous: vi.fn(), audio: vi.fn(), subtitle: vi.fn(),
  };
  return target satisfies RemoteTarget;
}

describe("la télécommande, sur le lecteur du mobile", () => {
  it("chaque geste a le sien", () => {
    const target = player();
    applyRemoteGesture(target, { kind: "stop" });
    applyRemoteGesture(target, { kind: "togglePause" });
    applyRemoteGesture(target, { kind: "seekTo", seconds: 90.5 });
    applyRemoteGesture(target, { kind: "audioTrack", index: 2 });
    applyRemoteGesture(target, { kind: "subtitleTrack", index: null });
    expect(target.stop).toHaveBeenCalledOnce();
    expect(target.pause).toHaveBeenCalledOnce();
    expect(target.seekTo).toHaveBeenLastCalledWith(90.5);
    expect(target.audio).toHaveBeenCalledWith(2);
    expect(target.subtitle).toHaveBeenCalledWith(null);
  });

  it("« pause / lecture » relance un film arrêté ; un retour rapide ne passe pas sous zéro", () => {
    const target = player(true);
    applyRemoteGesture(target, { kind: "togglePause" });
    expect(target.play).toHaveBeenCalledOnce();
    applyRemoteGesture(target, { kind: "seekBy", seconds: -30 });
    expect(target.seekTo).toHaveBeenLastCalledWith(0);
    applyRemoteGesture(target, { kind: "seekBy", seconds: 30 });
    expect(target.seekTo).toHaveBeenLastCalledWith(55);
  });
});

describe("ce qui reste à un message", () => {
  it("court depuis que le moteur l'a dit, et s'arrête tenu", () => {
    expect(remainingAt({ remainingMs: 10_000, running: true }, 1_000, 4_000)).toBe(7_000);
    expect(remainingAt({ remainingMs: 10_000, running: false }, 1_000, 4_000)).toBe(10_000);
    expect(remainingAt({ remainingMs: 10_000, running: true }, 1_000, 60_000)).toBe(0);
  });
});
