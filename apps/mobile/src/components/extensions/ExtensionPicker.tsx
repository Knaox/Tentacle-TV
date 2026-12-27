import { useTranslation } from "react-i18next";
import { StyleSheet, View } from "react-native";
import { iconOf } from "@/extensionViews/act/looks";
import { OpenChip, Strip } from "@/extensionViews/nodes/ToolRun";
import type { ExtensionPluginGroup } from "@/hooks/useExtensionSections";
import { OptionRow, Title } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";

interface Props {
  plugins: ExtensionPluginGroup[];
  activePluginId: string | null;
  /** Tablette : la feuille se place d'elle-même. */
  sideNav: boolean;
  /** Un plugin (sa dernière page vue) ; avec `sectionId`, cette page précise. */
  onSelect: (plugin: ExtensionPluginGroup, sectionId?: string) => void;
  onClose: () => void;
}

/**
 * Le menu des extensions, ouvert par l'onglet quand PLUSIEURS publient des pages : une ligne chacune, la courante cochée ;
 * ses pages en puces quand elle en a plusieurs. Avec une seule extension, il n'existe pas : l'onglet porte son nom et y mène
 * tout droit (`resolveExtensionTab`).
 */
export function ExtensionPicker({ plugins, activePluginId, onSelect, onClose }: Props) {
  const { t } = useTranslation("nav");
  return (
    <Sheet visible onClose={onClose} label={t("extensions")}>
      <SheetScroll>
        <Title size="card" lines={1} style={st.title}>{t("extensions")}</Title>
        {plugins.map((plugin) => (
          <View key={plugin.pluginId}>
            <OptionRow title={plugin.name} icon={iconOf(plugin.icon) ?? "puzzle_piece-regular"} on={plugin.pluginId === activePluginId} onPress={() => onSelect(plugin)} />
            {plugin.sections.length > 1 ? (
              <View style={st.pages}><Strip>{plugin.sections.map((section) => <OpenChip key={section.id} label={section.label} onPress={() => onSelect(plugin, section.id)} />)}</Strip></View>
            ) : null}
          </View>
        ))}
      </SheetScroll>
    </Sheet>
  );
}

const st = StyleSheet.create({ title: { marginBottom: 8 }, pages: { paddingBottom: 10 } });
