import { i18n } from "@tentacle-tv/shared";
import { fetchInterfaceLanguage } from "@tentacle-tv/api-client";
import { BOOT_LANGUAGE_WAIT_MS, bootLanguageToApply } from "@tentacle-tv/tv-core/boot";
import { tvStorage } from "../storage/RNStorageAdapter";

/**
 * La langue du compte, demandée au serveur pendant le démarrage. Rend la main
 * dès sa réponse, ou au bout de `BOOT_LANGUAGE_WAIT_MS` : l'app se monte alors
 * dans la langue de l'appareil, et la réponse se pose quand elle vient (règle :
 * tv-core `boot/bootLanguage`).
 */
export function settleBootLanguage(token: string, asked: string): Promise<void> {
  const answered = fetchInterfaceLanguage(token)
    .then((answer) => {
      const current = tvStorage.getItem("tentacle_language") ?? asked;
      const language = bootLanguageToApply({ answer, asked, current, askedToken: token, currentToken: tvStorage.getItem("tentacle_token") });
      if (!language) return;
      void i18n.changeLanguage(language);
      tvStorage.setItem("tentacle_language", language);
    })
    .catch(() => undefined); // Serveur muet ou coupé : la langue de l'appareil reste.
  return Promise.race([answered, new Promise<void>((resolve) => setTimeout(resolve, BOOT_LANGUAGE_WAIT_MS))]);
}
