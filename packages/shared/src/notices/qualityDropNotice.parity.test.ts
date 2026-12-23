/**
 * Parité du message « Qualité réduite » avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/quality/drop_text.rs`) : quand le
 * dire, et ses constantes.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { QualityDrop } from "../player/qualityDrop";
import { QUALITY_DROP_HINT, QUALITY_DROP_NOTICE_MS, qualityDropNoticeDue } from "./qualityDropNotice";

interface Input {
  drop: QualityDrop | null;
  started: boolean;
  /** `null` : les rappels du compte ne sont pas encore lus (`undefined` côté TypeScript). */
  dismissed: boolean | null;
  /** Le `Set` des baisses déjà dites, à plat. */
  shown: string[];
}

const DROPS: Array<QualityDrop | null> = [
  null,
  { cause: "network", measuredBps: 6_000_000, neededBps: 14_000_000 },
  { cause: "remoteLimit", limitBps: 4_000_000 },
  { cause: "remoteLimit", limitBps: 4_049_999 },
  { cause: "remoteLimit", limitBps: 4_050_000 },
  { cause: "server", conversion: "videoFormat" },
  { cause: "server", conversion: "hdr" },
  { cause: "server", conversion: "subtitles" },
];
const SHOWN: string[][] = [
  [], ["network"], ["remoteLimit:40"], ["remoteLimit:41", "server:hdr"], ["server:videoFormat", "network", "server:subtitles"],
  ["Network"], ["remoteLimit"], ["server:hdr", "server:hdr"],
];
const INPUTS: ParityInput<Input>[] = [];
for (const drop of DROPS) {
  for (const started of [true, false]) {
    for (const dismissed of [false, true, null]) {
      // Lecture commencée et rappel non masqué : chaque liste de baisses déjà dites ; sinon une seule.
      const lists = started && dismissed === false ? SHOWN : [SHOWN[INPUTS.length % SHOWN.length]];
      for (const shown of lists) {
        INPUTS.push({ name: `${JSON.stringify(drop)} · commencée ${started} · masqué ${dismissed} · dites ${JSON.stringify(shown)}`, input: { drop, started, dismissed, shown } });
      }
    }
  }
}

describe("message « Qualité réduite » — parité", () => {
  parityCases("playback/quality.dropNotice.cases.json", INPUTS, ({ drop, started, dismissed, shown }) =>
    qualityDropNoticeDue({ drop, started, dismissed: dismissed ?? undefined, shown: new Set(shown) }));

  parityCases("playback/quality.dropNoticeConstants.cases.json", [{ name: "les constantes du message", input: null }], () => ({
    hint: QUALITY_DROP_HINT, noticeMs: QUALITY_DROP_NOTICE_MS,
  }));
});
