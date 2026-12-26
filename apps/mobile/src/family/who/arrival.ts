/**
 * L'ARRIVÉE dans un profil : son portrait finit de s'ouvrir, puis l'app paraît dessous, à son nom. Le bonjour se dit une
 * fois l'écran parti.
 */
import { i18n } from "@tentacle-tv/shared";
import type { WhoTile } from "@tentacle-tv/core/generated/WhoTile";
import { isCalm } from "@/kit/motion";
import { toast } from "@/kit/shell";
import { haptic } from "@/utils/haptics";

/** Le temps que le portrait remplisse l'écran, et que l'accueil se monte derrière lui. */
const OPENING_MS = 460;
const HELLO_MS = 320;

function hello(name: string): string {
  const hour = new Date().getHours();
  return i18n.t(hour >= 18 || hour < 5 ? "familyMobile:who.evening" : "familyMobile:who.day", { name });
}

export function arrived(tile: Pick<WhoTile, "name">, leave: () => void): void {
  haptic("success");
  setTimeout(() => {
    leave();
    setTimeout(() => toast({ text: hello(tile.name), icon: "smiley-regular" }), HELLO_MS);
  }, isCalm() ? 0 : OPENING_MS);
}
