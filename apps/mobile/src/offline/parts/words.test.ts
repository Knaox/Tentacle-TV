import { describe, expect, it } from "vitest";
import type { OfflinePhrase } from "@tentacle-tv/core/generated/OfflinePhrase";
import type { OfflineQueueRow } from "@tentacle-tv/core/generated/OfflineQueueRow";
import { lineText, nameText, phraseText, queueNote } from "./words";

const t = (key: string, params?: Record<string, unknown>): string => {
  const values = Object.values(params ?? {});
  return `${key.split(":")[1]}${values.length > 0 ? `(${values.join("|")})` : ""}`;
};
const say = (key: string, params: OfflinePhrase["params"] = {}): OfflinePhrase => ({ key: `offline:${key}`, params });

describe("une phrase du moteur", () => {
  it("prend son texte, ses valeurs, et les phrases qu'elle contient", () => {
    expect(phraseText(say("queuePaused"), t)).toBe("queuePaused");
    expect(phraseText(say("again", { reason: say("errorIo"), time: "9 min" }), t)).toBe("again(errorIo|9 min)");
  });

  it("un nombre reste un nombre : il choisit le pluriel", () => {
    const seen: unknown[] = [];
    phraseText(say("rowEpisodes", { count: 2 }), (_key, params) => String(seen.push(params?.count)));
    expect(seen).toEqual([2]);
  });

  it("une ligne se lit morceau par morceau", () => {
    expect(lineText([say("versionLight", { height: "720" }), "710 Mo", say("watched")], t)).toBe("versionLight(720), 710 Mo, watched");
  });
});

describe("un titre en route", () => {
  const row = { note: [say("rowRunning", { percent: 64 }), say("rowLeft", { time: "6 min" })] } as unknown as OfflineQueueRow;
  it("dit ce que le moteur en dit, puis le compte à rebours d'une relance", () => {
    expect(queueNote(row, null, t)).toBe("rowRunning(64). rowLeft(6 min)");
    expect(queueNote({ ...row, note: [say("errorUnavailable")] }, 12, t)).toBe("errorUnavailable. retryIn(12)");
    expect(queueNote({ ...row, note: [] }, 0, t)).toBe("retryNow");
  });

  it("un film porte son titre, un épisode sa place", () => {
    const film = { key: null, series: "", season: 0, episode: 0, title: "Vertigo" };
    expect(nameText(film, t)).toBe("Vertigo");
    expect(nameText({ key: "offline:lineEpisode", series: "Dark", season: 1, episode: 5, title: "Vérités" }, t)).toBe("lineEpisode(Dark|1|5|Vérités)");
  });
});
