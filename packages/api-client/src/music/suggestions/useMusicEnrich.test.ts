import { describe, expect, it } from "vitest";
import { enrichNotOffered, type MusicEnrichState } from "@tentacle-tv/shared/music";
import { ENRICH_PREPARING_POLL_MS, enrichPollInterval } from "./useMusicEnrich";

/** M-18 — pendant un tirage (`preparing`), un repli de relecture si `music:enrich` se perd ; jamais sinon. */

const state = (preparing: boolean): MusicEnrichState => ({ ...enrichNotOffered("p1"), offered: true, enabled: true, preparing });

describe("relecture de repli d'Enrichir", () => {
  it("TanStack v5 (`refetchInterval(query)`)", () => {
    expect(enrichPollInterval({ state: { data: state(true) } })).toBe(ENRICH_PREPARING_POLL_MS);
    expect(enrichPollInterval({ state: { data: state(false) } })).toBe(false);
    expect(enrichPollInterval({ state: { data: undefined } })).toBe(false);
  });

  it("TanStack v4 (`refetchInterval(data, query)`)", () => {
    expect(enrichPollInterval(state(true), {})).toBe(ENRICH_PREPARING_POLL_MS);
    expect(enrichPollInterval(undefined, {})).toBe(false);
  });
});
