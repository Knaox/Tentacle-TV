/**
 * Parité du gabarit des badges de qualité avec le cœur Rust
 * (`core/crates/tentacle-core/src/library/cards/quality.rs`) : chaque cas est
 * l'intention `library.fitQualityBadges` telle que la porte la reçoit. La
 * lecture des flux (`library.qualityBadges`) ne vit plus que dans le cœur :
 * ses cas (`quality-badges`) restent, figés, relus par le Rust.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { fitQualityBadges, type QualityBadge, type QualityBadgeKind } from "./qualityBadges";

// Les badges tels que le cœur les rend : nom entier, forme courte, accent du 4K.
const FACES: Record<QualityBadgeKind, [string, string]> = {
  "4k": ["4K", "4K"],
  dolbyVision: ["Dolby Vision", "VISION"],
  hdr10Plus: ["HDR10+", "HDR10+"],
  hdr10: ["HDR10", "HDR10"],
  hdr: ["HDR", "HDR"],
  dolbyAtmos: ["Dolby Atmos", "ATMOS"],
};
const badgesOf = (kinds: QualityBadgeKind[]): readonly QualityBadge[] =>
  kinds.map((kind) => ({ kind, label: FACES[kind][0], short: FACES[kind][1], accent: kind === "4k" }));

const ALL: QualityBadgeKind[][] = [
  [], ["4k"], ["4k", "dolbyVision"], ["4k", "dolbyVision", "dolbyAtmos"], ["hdr10Plus", "dolbyAtmos"], ["hdr10"], ["hdr"],
];
const FITS: ParityInput<{ badges: QualityBadgeKind[]; maxWidth: number; prefixWidths: number[] }>[] = ALL.flatMap((badges) =>
  [0, 30, 60, 90, 120, 1000].flatMap((maxWidth) =>
    [[30, 60, 120], [31, 95, 96], [30]].map((prefixWidths) => ({
      name: `${badges.join("+") || "aucun"} dans ${maxWidth} (largeurs ${prefixWidths.join("/")})`,
      input: { badges, maxWidth, prefixWidths },
    })),
  ),
);

describe("gabarit des badges de qualité — parité", () => {
  parityCases("library/fit-quality-badges.cases.json", FITS, ({ badges, maxWidth, prefixWidths }) =>
    fitQualityBadges(badgesOf(badges), maxWidth, (kept) => prefixWidths[kept.length - 1]),
  );
});
