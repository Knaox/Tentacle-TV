/** Où se garde un réglage, dit une fois par groupe : le compte, ou cet appareil. Le moteur le sait ; rien quand ce n'est pas un réglage. */
import { useTranslation } from "react-i18next";
import type { ShownSettingScope } from "@tentacle-tv/core/generated/ShownSettingScope";
import { View } from "react-native";
import { Caption, Tag } from "@/kit";

export function ScopeCaption({ children, scope, first }: { children: string; scope?: ShownSettingScope | null; /** Juste sous le titre de la page : il a déjà fait le vide. */ first?: boolean }) {
  const { t } = useTranslation("settingsMobile");
  const caption = <Caption aside={scope ? <Tag>{t(`scope.${scope}`)}</Tag> : undefined}>{children}</Caption>;
  return first ? <View style={{ marginTop: -22 }}>{caption}</View> : caption;
}
