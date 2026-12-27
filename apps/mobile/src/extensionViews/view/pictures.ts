/**
 * Les images qu'une extension sert elle-même (`auth`) deviennent affichables : le moteur rend leur adresse entière, avec le
 * jeton du compte. Fait une fois par vue, avant de la montrer : aucun nœud n'a à y penser. Ces adresses ne s'écrivent
 * nulle part.
 */
import { askOrRefuse, subscribeCoreSession } from "@tentacle-tv/api-client";
import type { ViewImage } from "../types";

const known = new Map<string, string>();
let watching = false;

/** Un autre compte, un autre serveur : les adresses d'avant portaient son jeton. */
function forgetWithSession(): void {
  if (watching) return;
  watching = true;
  subscribeCoreSession(() => known.clear());
}

const isPicture = (value: object): value is ViewImage => "auth" in value && value.auth === true && "url" in value && typeof value.url === "string";

/** Toutes les images à résoudre d'une réponse, à n'importe quelle profondeur. */
export function picturesOf(value: unknown, into: ViewImage[] = []): ViewImage[] {
  if (Array.isArray(value)) value.forEach((one) => picturesOf(one, into));
  else if (value && typeof value === "object") {
    if (isPicture(value)) into.push(value);
    else Object.values(value).forEach((one) => picturesOf(one, into));
  }
  return into;
}

/** La même réponse, ses images affichables. Refusé : elles manquent, et le nom s'écrit à leur place. */
export async function withPictures<T>(answer: T): Promise<T> {
  forgetWithSession();
  const pictures = picturesOf(answer);
  const unknown = [...new Set(pictures.map(({ url }) => url))].filter((url) => !known.has(url));
  if (unknown.length > 0) {
    const shown = await askOrRefuse({ domain: "extensions", type: "viewImages", urls: unknown }).catch(() => null);
    shown?.forEach((url, rank) => { if (unknown[rank]) known.set(unknown[rank], url); });
  }
  for (const picture of pictures) {
    picture.url = known.get(picture.url) ?? "";
    picture.auth = false;
  }
  return answer;
}
