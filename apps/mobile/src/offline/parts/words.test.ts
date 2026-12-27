import { describe, expect, it } from "vitest";
import type { OfflineQueueHead } from "@tentacle-tv/core/generated/OfflineQueueHead";
import type { OfflineQueueRow } from "@tentacle-tv/core/generated/OfflineQueueRow";
import type { OfflineReadyRow } from "@tentacle-tv/core/generated/OfflineReadyRow";
import { failureText, moodText, queueNote, readyNote, timeText, versionText } from "./words";

const t = (key: string, params?: Record<string, unknown>): string => `${key.split(":")[1]}${params ? `(${Object.values(params).join("|")})` : ""}`;

const row = (over: Partial<OfflineQueueRow> = {}): OfflineQueueRow => ({
  key: "file:1", itemId: "i1", detailId: "i1", series: false, name: { key: null, series: "", season: 0, episode: 0, title: "Vertigo" }, landed: 0, count: 1,
  state: "running", percent: 64, minutesLeft: 6, errorCode: null, retryAt: null, files: [1], canPause: true, canResume: false, titles: [], ...over,
});

describe("les mots d'un transfert", () => {
  it("une durée se dit comme on la lit", () => {
    expect(timeText(0, t)).toBe("timeSoon");
    expect(timeText(9, t)).toBe("timeMinutes(9)");
    expect(timeText(65, t)).toBe("timeHours(1|05)");
  });

  it("en cours : la part, puis le temps ; rien d'inventé sans mesure", () => {
    expect(queueNote(row(), null, t)).toBe("rowRunning(64). rowLeft(timeMinutes(6))");
    expect(queueNote(row({ percent: null, minutesLeft: null }), null, t)).toBe("rowRunningUnknown");
  });

  it("une série dit combien d'épisodes sont arrivés, une relance son compte à rebours", () => {
    expect(queueNote(row({ series: true, landed: 3, count: 8, state: "queued" }), null, t)).toBe("rowLanded(3|8). rowQueued");
    expect(queueNote(row({ state: "failed", errorCode: "unavailable" }), 12, t)).toBe("errorUnavailable. retryIn(12)");
  });

  it("un code d'échec inconnu ne se montre jamais", () => {
    expect(failureText("http_507", t)).toBe("errorUnexpected");
    expect(failureText(null, t)).toBe("errorUnexpected");
  });

  it("ce que la file attend passe avant ce qu'elle fait", () => {
    const head = { mood: "waiting", waits: "wifi", minutesLeft: null, failed: 0 } as unknown as OfflineQueueHead;
    expect(moodText(head, t)).toBe("queueWaitingWifi");
    expect(moodText({ ...head, waits: null, mood: "cut" }, t)).toBe("queueWaitingNetwork");
    expect(moodText({ ...head, waits: null, mood: "running" }, t)).toBe("queueEstimating");
  });
});

describe("les mots d'un titre prêt", () => {
  const ready = { seriesKey: null, variant: "light", preset: "p720", episodes: 0, sizeText: "710 Mo", watched: true } as unknown as OfflineReadyRow;
  it("sa version et sa taille ; une série, ses épisodes", () => {
    expect(readyNote(ready, t)).toBe("versionLight(720), 710 Mo, watched");
    expect(readyNote({ ...ready, seriesKey: "z", episodes: 2, watched: false }, t)).toBe("rowEpisodes(2), 710 Mo");
    expect(versionText("light", "pmax", t)).toBe("variantRemux");
    expect(versionText(null, null, t)).toBe("versionMixed");
  });
});
