import { useCallback } from "react";
import { useTranslation } from "react-i18next";
import type { FamilyCaption } from "@tentacle-tv/core/generated/FamilyCaption";
import { askFamily } from "../askFamily";

export const FAMILY_NAMESPACES = ["familyWeb", "family", "avatars", "profile", "familyMobile", "familyDirect", "familyRightsSummary", "parentalTv", "profilePicker", "common", "nav"];

/** Les refus qui ne viennent pas du contrat de la Famille : le geste n'a rien fait, et pourquoi. */
const OWN: Readonly<Record<string, string>> = {
  family_last_library: "parentalTv:libraries.keepOne",
  family_photo_too_large: "avatars:mobile.guestPhotoTooLarge",
  "family.direct_quick_connect_off": "familyDirect:error.quickConnectOff",
  "family.direct_guest_unverified": "familyDirect:error.guestUnverified",
};

/** Les mots de la Famille : une clé du moteur, un refus par son code, une date à l'heure de l'appareil. */
export function useFamilyWords() {
  const { t, i18n } = useTranslation(FAMILY_NAMESPACES);
  const day = useCallback((ms: number | null) => (ms === null ? "" : new Date(ms).toLocaleDateString(i18n.language, { day: "numeric", month: "long" })), [i18n.language]);
  const moment = useCallback(
    (ms: number) => new Date(ms).toLocaleString(i18n.language, { day: "numeric", month: "long", hour: "2-digit", minute: "2-digit" }),
    [i18n.language],
  );
  const caption = useCallback((said: FamilyCaption) => t(said.key, { age: said.age ?? undefined }), [t]);
  /** Un refus, avec ses précisions : les essais qui restent avant le blocage, l'heure du prochain essai. */
  const refusal = useCallback(async (code: string): Promise<string> => {
    if (OWN[code]) return t(OWN[code]);
    if (!code.startsWith("family.")) return t(code.startsWith("jellyfin") ? "familyDirect:error.unavailable" : "familyWeb:errors.generic");
    const key = `family:errors.${code.slice("family.".length)}`;
    const base = t(key, { defaultValue: t("familyWeb:errors.generic") });
    const answer = await askFamily({ domain: "family", type: "familyRefusal" });
    if (!answer.ok || answer.data.key !== key) return base;
    const { attemptsLeft, untilMs } = answer.data;
    if (attemptsLeft !== null) return `${base} ${t("family:pin.attemptsLeft", { count: attemptsLeft })}`;
    return untilMs === null ? base : `${base} ${t("familyWeb:errors.retryAt", { date: moment(untilMs) })}`;
  }, [t, moment]);
  return { t, language: i18n.language, day, caption, refusal };
}
