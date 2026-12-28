import { useCallback, useMemo, useState } from "react";
import { usePathname, useRouter } from "expo-router";
import { useAsLastTime } from "@/kit/shell/useAsLastTime";
import { useActivePlugins } from "@/hooks/useActivePlugins";
import { useNativePages } from "@/extensionViews/pages/useNativePages";
import { useNavBadges } from "@/extensionViews/pages/useNavBadges";
import { usePagesRecovery } from "@/extensionViews/pages/usePagesRecovery";
import { useExtensionTab, type ExtensionPluginGroup, type FeatherName } from "@/hooks/useExtensionSections";
import { resumeSectionFor, useActiveExtensionPlugin } from "./extensionNavState";

/** Les comptes de ces pages, réunis. */
const countIn = (badges: Readonly<Record<string, string>>, sections: ExtensionPluginGroup["sections"]): number =>
  sections.reduce((sum, { path }) => sum + (Number(badges[path]) || 0), 0);

/**
 * L'onglet des extensions dans la navigation (barre du bas, colonne des
 * tablettes) — tout ce que la coquille en sait :
 *
 * - un seul plugin : l'onglet porte son nom, l'appui y mène (rien à choisir) ;
 * - plusieurs : l'appui ouvre (ou referme) le sous-menu des plugins, l'appui
 *   long aussi ; sur l'onglet, il prend le nom et l'icône du plugin affiché —
 *   comme « Plus » prend le nom de la page courante sur le bureau (1.22.0) ;
 *   la colonne, elle, liste chaque plugin.
 */
export function useExtensionNav() {
  // Au lancement, l'onglet attend la réponse à la place qu'il avait.
  const answered = useActivePlugins().data !== undefined;
  const { established } = useNativePages();
  const ext = useAsLastTime("extensions", useExtensionTab(), answered && established);
  usePagesRecovery();
  const router = useRouter();
  const pathname = usePathname();
  const activePluginId = useActiveExtensionPlugin();
  const [pickerOpen, setPickerOpen] = useState(false);
  const onExtensions = pathname === "/extensions";
  const current = ext.multiPlugin && onExtensions
    ? ext.plugins.find((p) => p.pluginId === activePluginId)
    : undefined;

  const closePicker = useCallback(() => setPickerOpen(false), []);
  const openPlugin = useCallback((plugin: ExtensionPluginGroup, sectionId?: string) => {
    setPickerOpen(false);
    const section = sectionId ?? resumeSectionFor(plugin.pluginId, plugin.sections[0]?.id ?? "");
    router.navigate({ pathname: "/extensions", params: { section } });
  }, [router]);

  // Le compteur de l'onglet : une seule extension, le sien ; plusieurs, leur somme.
  const badges = useNavBadges();
  const count = countIn(badges, ext.sections);
  // Dans la colonne, chacune a sa ligne : le sien.
  const countOf = useCallback((plugin: ExtensionPluginGroup) => countIn(badges, plugin.sections), [badges]);

  const multi = ext.multiPlugin;
  const listeners = useMemo(() => ({
    tabPress: (e: { preventDefault: () => void }) => {
      if (!multi) return;
      e.preventDefault();
      setPickerOpen((open) => !open);
    },
    tabLongPress: () => {
      if (multi) setPickerOpen(true);
    },
  }), [multi]);

  const label: string = current?.name ?? ext.label;
  const icon: FeatherName = current?.icon ?? ext.icon;
  return { ext, label, icon, count, countOf, pickerOpen, closePicker, openPlugin, activePluginId, listeners };
}
