import { describe, expect, it } from "vitest";
import { beginLaunch, endLaunch, parseLaunchRecord, reachStage, type LaunchRecord } from "./launchGuard";

/** L'appareil : il garde la note d'un lancement à l'autre, relue comme du stockage. */
function device() {
  let raw: string | null = null;
  let clock = 0;
  const save = (record: LaunchRecord) => {
    raw = JSON.stringify(record);
    return record;
  };
  return {
    launch: (build = "1.30.0") => save(beginLaunch(parseLaunchRecord(raw), build, (clock += 1_000))),
    /** Il tombe à cette étape : la note reste là. */
    fallAt: (record: LaunchRecord, stage: "firstPage" | "alive") => save(reachStage(record, stage)),
    settle: (record: LaunchRecord) => save(endLaunch(reachStage(reachStage(record, "firstPage"), "alive"))),
    read: () => parseLaunchRecord(raw),
  };
}

describe("launchGuard — le lancement sobre", () => {
  it("un appareil neuf, puis des lancements réussis : toujours normaux", () => {
    const tv = device();
    for (let i = 0; i < 3; i++) {
      const launch = tv.launch();
      expect(launch.sober).toBe(false);
      tv.settle(launch);
    }
    expect(tv.read()).toMatchObject({ running: null, failures: 0, totalFailures: 0, lastFailure: null });
  });

  it("tombé pendant l'ouverture : le suivant est sobre, celui d'après redevient normal", () => {
    const tv = device();
    tv.launch();
    const sober = tv.launch();
    expect(sober).toMatchObject({ sober: true, failures: 1, lastFailure: { stage: "opening", sober: false } });
    tv.settle(sober);
    const normal = tv.launch();
    expect(normal.sober).toBe(false);
    tv.settle(normal);
    expect(tv.read()?.failures).toBe(0);
  });

  it("le lancement d'après retombe : la version reste sobre, jamais un coup sur deux", () => {
    const tv = device();
    tv.fallAt(tv.launch(), "alive");
    tv.settle(tv.launch());
    tv.fallAt(tv.launch(), "firstPage");
    for (let i = 0; i < 4; i++) {
      const launch = tv.launch();
      expect(launch.sober).toBe(true);
      tv.settle(launch);
    }
    expect(tv.read()).toMatchObject({ totalFailures: 2, lastFailure: { stage: "firstPage", sober: false } });
  });

  it("sobre, il tombe encore : il reste sobre", () => {
    const tv = device();
    tv.launch();
    expect(tv.launch().sober).toBe(true);
    const third = tv.launch();
    expect(third).toMatchObject({ sober: true, failures: 2, lastFailure: { sober: true } });
  });

  it("deux chutes séparées par un lancement normal réussi ne s'additionnent pas", () => {
    const tv = device();
    tv.launch();
    tv.settle(tv.launch());
    tv.settle(tv.launch());
    tv.launch();
    tv.settle(tv.launch());
    expect(tv.launch().sober).toBe(false);
  });

  it("une nouvelle version a sa chance, et l'on sait encore où l'ancienne est tombée", () => {
    const tv = device();
    tv.fallAt(tv.launch(), "firstPage");
    tv.launch();
    const next = tv.launch("1.30.1");
    expect(next).toMatchObject({ sober: false, failures: 0, totalFailures: 2, lastFailure: { build: "1.30.0" } });
  });

  it("une étape ne revient pas en arrière, et ne se réécrit pas pour rien", () => {
    const alive = reachStage(beginLaunch(null, "1.30.0", 0), "alive");
    expect(reachStage(alive, "firstPage")).toBe(alive);
    expect(reachStage(alive, "alive")).toBe(alive);
    const ended = endLaunch(alive);
    expect(reachStage(ended, "alive")).toBe(ended);
    expect(endLaunch(ended)).toBe(ended);
  });

  it("une note illisible vaut une note absente : lancement normal", () => {
    for (const raw of [null, "", "{", "3", "null", '{"build":"1.30.0"}', '{"build":"1.30.0","running":"ailleurs"}']) {
      expect(parseLaunchRecord(raw)).toBeNull();
      expect(beginLaunch(parseLaunchRecord(raw), "1.30.0", 0).sober).toBe(false);
    }
    expect(parseLaunchRecord('{"build":"1","running":"alive","failures":-4,"lastFailure":{"stage":"?"}}')).toMatchObject({ failures: 0, lastFailure: null });
  });
});
