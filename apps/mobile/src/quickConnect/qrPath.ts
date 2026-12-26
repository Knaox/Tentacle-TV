import type { RapidQr } from "@tentacle-tv/core/generated/RapidQr";

/** Les modules noirs d'une ligne, en traits : un rectangle par suite, jamais un par module. */
export function qrPath({ rows, quietZone }: RapidQr): string {
  let path = "";
  rows.forEach((row, y) => {
    for (const run of row.matchAll(/1+/g)) path += `M${run.index + quietZone} ${y + quietZone}h${run[0].length}v1h-${run[0].length}z`;
  });
  return path;
}
