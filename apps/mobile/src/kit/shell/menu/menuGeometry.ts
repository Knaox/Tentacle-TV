/** Où se pose un menu, à partir du bouton qui l'ouvre. Pur. */
import type { Rect } from "../../navigation/zoomGeometry";
import type { SheetRoom } from "../sheet/sheetGeometry";

export const MENU = {
  width: 268,
  radius: 26,
  row: 50,
  /** Entre le bouton et le menu, et entre le menu et le bord de l'écran. */
  gap: 8,
  edge: 12,
} as const;

export interface MenuBox extends Rect {
  /** Ses lignes ne tiennent pas toutes : elles défilent dedans. */
  scrolls: boolean;
}

/**
 * Sous le bouton, aligné sur son bord le plus proche de celui de l'écran ; au-dessus quand il n'y a pas la place dessous. Il ne
 * sort jamais de l'écran, ne passe ni sous l'encoche ni sous le clavier.
 */
export function menuBox(anchor: Rect, tall: number, room: SheetRoom): MenuBox {
  const w = Math.min(MENU.width, room.width - 2 * MENU.edge);
  const onRight = anchor.x + anchor.w / 2 > room.width / 2;
  const wanted = onRight ? anchor.x + anchor.w - w : anchor.x;
  const x = Math.min(room.width - MENU.edge - w, Math.max(MENU.edge, wanted));

  const top = Math.max(room.safeTop, MENU.edge);
  const floor = room.height - Math.max(room.safeBottom, room.keyboard, MENU.edge);
  const under = floor - (anchor.y + anchor.h + MENU.gap);
  const over = anchor.y - MENU.gap - top;
  const below = tall <= under || under >= over;
  const h = Math.max(0, Math.min(tall, below ? under : over));
  return { x, y: below ? anchor.y + anchor.h + MENU.gap : anchor.y - MENU.gap - h, w, h, scrolls: h < tall };
}
