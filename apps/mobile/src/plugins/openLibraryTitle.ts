/**
 * « OUVRIR CE TITRE », demandé par la page web d'une extension (`NAVIGATE_MEDIA`) : le moteur dit où est ce titre dans la
 * bibliothèque du compte, l'app ouvre sa fiche. La page ne reçoit rien en retour : ni identifiant, ni jeton.
 */
import type { Router } from "expo-router";
import i18n from "i18next";
import { askOrRefuse } from "@tentacle-tv/api-client";
import { toast } from "@/kit/shell";

/** « movie:603 », « tv:1399 » ; ce que la page envoie n'est pas une source de confiance : illisible, rien. */
export function titleOfMessage({ tmdbId, mediaType }: { tmdbId?: unknown; mediaType?: unknown }): string | null {
  const id = typeof tmdbId === "string" && /^\d+$/.test(tmdbId) ? Number(tmdbId) : tmdbId;
  if (typeof id !== "number" || !Number.isSafeInteger(id) || id <= 0) return null;
  // Tout ce qui n'est pas un film est une série : la page d'avant dit « tv », « series » ou « show ».
  return `${mediaType === "movie" ? "movie" : "tv"}:${id}`;
}

export async function openLibraryTitle(router: Pick<Router, "push">, message: { tmdbId?: unknown; mediaType?: unknown }): Promise<void> {
  const title = titleOfMessage(message);
  if (!title) return;
  try {
    const { itemId } = await askOrRefuse({ domain: "extensions", type: "viewTitle", title });
    if (itemId) router.push(`/media/${itemId}`);
    else toast({ text: i18n.t("extensionViews:notInLibrary"), icon: "info-regular" });
  } catch {
    toast({ text: i18n.t("extensionViews:callFailed"), icon: "warning_circle-bold" });
  }
}
