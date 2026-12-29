import { useCallback } from "react";
import { useTranslation } from "react-i18next";
import type { FamilyCaption } from "@tentacle-tv/core/generated/FamilyCaption";
import { sayAll } from "@/utils/said";
import { askFamily } from "../askFamily";

export const FAMILY_NAMESPACES = ["familyWeb", "family", "avatars", "profile", "familyMobile", "familyDirect", "familyRightsSummary", "parentalTv", "profilePicker", "common", "nav"];

/** Les mots de la Famille : une clé du moteur, un refus par son code, une date à l'heure de l'appareil. */
export function useFamilyWords() {
  const { t, i18n } = useTranslation(FAMILY_NAMESPACES);
  const day = useCallback((ms: number | null) => (ms === null ? "" : new Date(ms).toLocaleDateString(i18n.language, { day: "numeric", month: "long" })), [i18n.language]);
  const caption = useCallback((said: FamilyCaption) => t(said.key, { age: said.age ?? undefined }), [t]);
  /** Un refus, en phrases du moteur : ce qui s'est passé, les essais qui restent ou l'heure du prochain. */
  const refusal = useCallback(async (code: string): Promise<string> => {
    const answer = await askFamily({ domain: "family", type: "familyRefusalText", code, lang: i18n.language, tzOffsetMinutes: -new Date().getTimezoneOffset() });
    return answer.ok ? sayAll(answer.data, t as unknown as Parameters<typeof sayAll>[1]) : t("familyWeb:errors.generic");
  }, [t, i18n.language]);
  return { t, language: i18n.language, day, caption, refusal };
}
