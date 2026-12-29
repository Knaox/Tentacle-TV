import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { ComponentProps } from "react";
import type { Feather } from "@expo/vector-icons";
import type { ProblemActionKey } from "@tentacle-tv/core/generated/ProblemActionKey";
import type { ProblemDetail } from "@tentacle-tv/core/generated/ProblemDetail";
import type { ProblemIcon } from "@tentacle-tv/core/generated/ProblemIcon";
import type { ProblemModel } from "@tentacle-tv/core/generated/ProblemModel";

type FeatherName = ComponentProps<typeof Feather>["name"];

/** Le vocabulaire d'icônes du modèle, dessiné par Feather. */
export const PROBLEM_ICONS: Record<ProblemIcon, FeatherName> = {
  wifiOff: "wifi-off",
  server: "server",
  shield: "shield",
  lock: "lock",
  user: "user",
  file: "file",
  film: "film",
  subtitles: "type",
  gauge: "activity",
  clock: "clock",
  users: "users",
  puzzle: "package",
  alert: "alert-triangle",
  bell: "bell-off",
  cast: "cast",
  storage: "hard-drive",
  info: "info",
};

export interface ProblemText {
  title: string;
  reason: string;
  hint: string | null;
  actions: { key: ProblemActionKey; label: string }[];
  details: string[];
  /** Ce que « Copier » met dans le presse-papiers. */
  copy: string;
  /** Ce que dit le lecteur d'écran à l'arrivée du message. */
  announcement: string;
  /** « Code : playbackStart/transcodeFailed » — en petit, pour le support. */
  code: string;
}

type Translate = (key: string, values?: Record<string, string | number>) => string;

/** Une ligne des détails : une valeur peut être elle-même une phrase à traduire (la forme du flux). */
function detailLine({ key, values }: ProblemDetail, tr: Translate): string {
  const said = Object.entries(values).map(([name, value]) => [name, typeof value === "string" && value.startsWith("errors:") ? tr(value) : value]);
  return tr(key, Object.fromEntries(said));
}

/** Le modèle, mis en mots dans la langue de l'interface. Rien n'est demandé au moteur : l'écran de plantage passe aussi par ici. */
export function useProblemText(model: ProblemModel): ProblemText {
  const { t } = useTranslation("errors");
  return useMemo(() => {
    const tr: Translate = (key, values) => t(key, values);
    const title = tr(model.titleKey);
    const reason = tr(model.reasonKey, model.values);
    const hint = model.hintKey ? tr(model.hintKey, model.values) : null;
    const details = model.details.map((detail) => detailLine(detail, tr));
    return {
      title,
      reason,
      hint,
      actions: model.actions.map((action) => ({ key: action.key, label: tr(action.labelKey) })),
      details,
      copy: [title, reason, ...details, tr("supportCode", { code: model.code })].join("\n"),
      announcement: [title, reason, hint].filter(Boolean).join(" "),
      code: tr("supportCode", { code: model.code }),
    };
  }, [model, t]);
}
