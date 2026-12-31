import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { Feather } from "@expo/vector-icons";
import type { ExtensionList } from "@tentacle-tv/core/generated/ExtensionList";
import type { ExtensionPage } from "@tentacle-tv/core/generated/ExtensionPage";
import { useExtensionList } from "@/extensionViews/pages/useExtensionList";
import type { ViewPage } from "@/extensionViews/types";

/**
 * L'ONGLET DES EXTENSIONS et ses rubriques, tels que le moteur les compose (`extensions.extensionList`) : ici, seulement les mots
 * de l'app (« Extensions ») et une icône qui existe. Une extension de plus ajoute des rubriques, jamais un onglet.
 */

export type FeatherName = keyof typeof Feather.glyphMap;

export interface ExtensionSection {
  /** `<pluginId>:<path>` — identité stable, lue et écrite dans `?section=`. */
  id: string;
  pluginId: string;
  /** Nom court, jamais la devise du manifeste. */
  pluginName: string;
  path: string;
  icon: FeatherName;
  /** Libellé du manifeste, déjà localisé (jamais une clé i18n). */
  label: string;
  /** L'extension la sert en vue : l'app la dessine. Absente : `surfaceOf` dit s'il faut l'attendre, ou ouvrir sa page d'avant. */
  page?: ViewPage;
}

/** Un plugin et ses pages mobiles, tel que le sous-menu des extensions le présente. */
export interface ExtensionPluginGroup {
  pluginId: string;
  name: string;
  icon: FeatherName;
  sections: ExtensionSection[];
}

export interface ExtensionTab {
  /** Faux sans aucune rubrique : l'onglet se masque (`href: null`). */
  visible: boolean;
  label: string;
  icon: FeatherName;
  /** Plusieurs plugins publient des pages : l'onglet ouvre le sous-menu des plugins. */
  multiPlugin: boolean;
  sections: ExtensionSection[];
  plugins: ExtensionPluginGroup[];
}

/** Un nom d'icône venu d'un manifeste ne casse jamais l'app : inconnu → repli. */
function known(icon: string | null, fallback: FeatherName): FeatherName {
  return icon !== null && icon in Feather.glyphMap ? (icon as FeatherName) : fallback;
}

const sectionOf = ({ view, icon, ...page }: ExtensionPage): ExtensionSection => ({ ...page, icon: known(icon, "compass"), page: view ?? undefined });

/** `t` : les mots de l'app pour l'onglet de plusieurs extensions. */
export function extensionTab({ tab, plugins }: ExtensionList, t: (key: "extensions") => string): ExtensionTab {
  const groups = plugins.map(({ icon, sections, ...plugin }): ExtensionPluginGroup => {
    const mine = sections.map(sectionOf);
    return { ...plugin, icon: known(icon, mine[0]?.icon ?? "compass"), sections: mine };
  });
  return {
    visible: tab.visible, multiPlugin: tab.many, label: tab.label ?? t("extensions"),
    icon: groups.length === 1 ? groups[0].icon : "grid",
    sections: groups.flatMap(({ sections }) => sections), plugins: groups,
  };
}

export function useExtensionTab(): ExtensionTab {
  const { t } = useTranslation("nav");
  const { list } = useExtensionList();
  return useMemo(() => extensionTab(list, t), [list, t]);
}
