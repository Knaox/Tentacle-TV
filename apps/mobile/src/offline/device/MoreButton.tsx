import { useTranslation } from "react-i18next";
import { RoundButton } from "@/kit";

/** « Plus d'actions » : la feuille des gestes de toute la page. */
export function MoreButton({ onPress, size }: { onPress: () => void; size?: number }) {
  const { t } = useTranslation("offline");
  return <RoundButton icon="dots_three-bold" size={size} label={t("moreActions")} onPress={onPress} />;
}
