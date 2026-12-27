/** Une vue qui ne vient pas : ce qui se passe, dans les mots de l'app, et quoi faire. */
import { memo } from "react";
import { useTranslation } from "react-i18next";
import { Button, Message } from "@/kit";

const WORDS = {
  view_forbidden: "forbidden", view_not_found: "notFound", view_unknown_plugin: "notFound", no_server: "noServer", server_unavailable: "serverUnavailable",
} as const;
/** Ce qui ne se répare pas en réessayant. */
const FINAL = new Set(["view_forbidden", "view_unknown_plugin", "no_server"]);

export const ViewTrouble = memo(function ViewTrouble({ code, onRetry }: { code: string; onRetry: () => void }) {
  const { t } = useTranslation("extensionViews");
  const words = (WORDS as Record<string, (typeof WORDS)[keyof typeof WORDS]>)[code] ?? "failed";
  return <Message art="sad" title={t(words)}>{FINAL.has(code) ? null : <Button kind="action" icon="arrow_clockwise-bold" wide onPress={onRetry}>{t("retry")}</Button>}</Message>;
});
