import { useCallback, useEffect, useMemo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useLocalSearchParams, useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { CoreScreenActive } from "@tentacle-tv/api-client";
import { LegacyPanes } from "@/components/extensions/LegacyPanes";
import { PaneFocus } from "@/components/extensions/PaneFocus";
import { noteExtensionSection } from "@/components/extensions/extensionNavState";
import { readHref, readState } from "@/extensionViews/act/address";
import { OpenChip, Strip } from "@/extensionViews/nodes/ToolRun";
import { ExtensionHeader } from "@/extensionViews/pages/ExtensionHeader";
import { ExtensionPage } from "@/extensionViews/pages/ExtensionPage";
import { useHasHead } from "@/extensionViews/pages/headStore";
import { PagePending } from "@/extensionViews/pages/PagePending";
import { surfaceOf } from "@/extensionViews/pages/pageSurface";
import { useNativePages } from "@/extensionViews/pages/useNativePages";
import { useActivePlugins } from "@/hooks/useActivePlugins";
import { useExtensionTab, type ExtensionSection } from "@/hooks/useExtensionSections";
import { Button, Gutter, Message, SkinProvider, useKitSize } from "@/kit";
import { BesideColumn } from "@/kit/shell/BesideColumn";
import { ShellHeader } from "@/kit/shell/ShellHeader";

const one = (value: string | string[] | undefined) => (typeof value === "string" ? value : undefined);
/** Un lien venu de dehors écrit l'état en question (`?tab=…`). */
const fromQuery = (query: string | undefined) => (query ? JSON.stringify(readHref(query).state) : undefined);
const ALONGSIDE = {} as const;

/**
 * L'ONGLET DES EXTENSIONS, une à la fois : la page que l'extension sert, dessinée par l'app ; ou sa page d'avant, en
 * WebView, si le serveur a DIT qu'elle ne sert pas de vues (`surfaceOf`). On change d'extension par le menu de l'onglet
 * (`ExtensionPicker`) ; seule, l'onglet porte son nom et son icône.
 *
 * L'adresse est la vérité : `?section=<id>` désigne une page, `?nav=<route>&asked=<JSON>` la même dans un état donné (« Tout
 * voir » d'une rangée de l'accueil). Le dernier lien gagne. Page absente ou disparue : la première.
 */
export function ExtensionsScreen() {
  const router = useRouter();
  const { pad } = useKitSize();
  const params = useLocalSearchParams<{ section?: string | string[]; nav?: string; query?: string; asked?: string; at?: string }>();
  const { sections, multiPlugin, plugins } = useExtensionTab();
  const section = one(params.section), nav = one(params.nav);
  const active = useMemo(
    () => sections.find((s) => s.id === section) ?? sections.find((s) => s.path === nav) ?? sections[0],
    [sections, section, nav],
  );
  const plugin = plugins.find((p) => p.sections.some((s) => s.id === active?.id)) ?? plugins[0];
  const select = useCallback((id: string) => { router.setParams({ section: id, nav: undefined, query: undefined, asked: undefined, at: undefined }); }, [router]);

  // Une page déjà vue reste montrée telle qu'on l'a laissée ; recouverte, elle ne demande rien.
  const [visited, setVisited] = useState<readonly string[]>([]);
  useEffect(() => {
    if (!active) return;
    setVisited((was) => (was.includes(active.id) ? was : [...was, active.id]));
    noteExtensionSection(active.pluginId, active.id);
  }, [active]);
  const native = sections.filter((s) => s.page && (s.id === active?.id || visited.includes(s.id)));
  const headed = useHasHead();
  const known = useNativePages();

  if (!active || !plugin) return <Nothing />;
  const surface = surfaceOf(known, active.pluginId, active.path);
  const siblings = plugin.sections.filter((s) => s.page);
  return (
    <View style={st.fill}>
      {native.map((s) => (
        <View key={s.id} style={[StyleSheet.absoluteFill, s.id === active.id ? null : st.hidden]}>
          <CoreScreenActive active={s.id === active.id}>
            <PaneFocus active={s.id === active.id}>
              <NativePane section={s} asked={s.path === nav ? one(params.asked) ?? fromQuery(one(params.query)) : undefined} at={one(params.at)} siblings={siblings} activeId={active.id} onSelect={select} />
            </PaneFocus>
          </CoreScreenActive>
        </View>
      ))}
      {surface.kind === "waiting" || surface.kind === "trouble" ? <PagePending code={surface.kind === "trouble" ? surface.code : null} chrome="tab" /> : null}
      {surface.kind === "web" ? (
        <BesideColumn options={ALONGSIDE} root>
          <LegacyPanes key={plugin.pluginId} sections={plugin.sections} active={active} pluginName={multiPlugin ? plugin.name : undefined} onSelect={select} />
        </BesideColumn>
      ) : null}
      {/* Sur téléphone, l'en-tête vit dans la coquille (`(tabs)/_layout`) ; sur tablette, dans la page. */}
      {pad && headed && active.page ? <ShellHeader pieces={HEADER_PIECES} /> : null}
    </View>
  );
}

const HEADER_PIECES = { extensions: ExtensionHeader } as const;

interface NativePaneProps {
  section: ExtensionSection;
  /** L'état où l'ouvrir (en JSON), et le moment où on l'a demandé : redemander le même état y ramène. */
  asked?: string;
  at?: string;
  siblings: readonly ExtensionSection[];
  activeId: string;
  onSelect: (id: string) => void;
}

function NativePane({ section, asked, at, siblings, activeId, onSelect }: NativePaneProps) {
  const { page, pluginId } = section;
  const address = useMemo(() => ({ pluginId, path: page?.view ?? "", state: readState(asked) }), [pluginId, page?.view, asked]);
  if (!page) return null;
  return (
    <ExtensionPage
      key={asked ? at : undefined} address={address} title={section.label} chrome="tab"
      siblings={siblings.length > 1 ? <View style={st.pages}><Strip>{siblings.map((s) => <OpenChip key={s.id} label={s.label} on={s.id === activeId} onPress={() => onSelect(s.id)} />)}</Strip></View> : undefined}
    />
  );
}

/** Aucune extension : on attend la réponse, puis on le dit. Un serveur qui ne répond pas n'a pas dit qu'il n'en avait aucune. */
function Nothing() {
  const router = useRouter();
  const { t } = useTranslation("common");
  const { t: tn } = useTranslation("nav");
  // `isLoading`, pas `isPending` : en connexion directe la question ne se pose jamais, et l’attente ne finirait pas.
  const { isLoading, isError } = useActivePlugins();
  const { established, trouble } = useNativePages();
  if (isLoading || isError || !established) return <PagePending code={isLoading ? null : trouble ?? (isError ? "server_unavailable" : null)} chrome="tab" />;
  return (
    <SkinProvider>
      <Gutter style={st.nothing}>
        <Message art="mascot" title={t("noPlugins")}><Button wide onPress={() => router.navigate("/")}>{tn("home")}</Button></Message>
      </Gutter>
    </SkinProvider>
  );
}

const st = StyleSheet.create({
  fill: { flex: 1 },
  hidden: { display: "none" },
  pages: { marginBottom: 18 },
  nothing: { flex: 1, justifyContent: "center" },
});
