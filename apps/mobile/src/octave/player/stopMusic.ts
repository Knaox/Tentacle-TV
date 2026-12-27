/** « Arrêter la musique », du menu ou en poussant le mini-lecteur : la lecture s'arrête, la file se vide, et on le dit. */
import i18n from "i18next";
import { toast } from "@/kit/shell";
import { haptic } from "@/utils/haptics";
import { music } from "./music";

export function stopMusic(): void {
  haptic("commit");
  music.stop();
  toast({ text: i18n.t("listening.stopped", { ns: "music" }), icon: "stop-regular" });
}
