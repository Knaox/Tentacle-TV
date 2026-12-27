/** Où se garde un réglage, dit une fois par groupe : le compte, ou cet appareil. Le moteur le sait ; rien quand ce n'est pas un réglage. */
import { useTranslation } from "react-i18next";
import type { ShownSettingScope } from "@tentacle-tv/core/generated/ShownSettingScope";
import { Caption, Tag } from "@/kit";

export function ScopeCaption({ children, scope }: { children: string; scope?: ShownSettingScope | null }) {
  const { t } = useTranslation("settingsMobile");
  return <Caption aside={scope ? <Tag>{t(`scope.${scope}`)}</Tag> : undefined}>{children}</Caption>;
}
