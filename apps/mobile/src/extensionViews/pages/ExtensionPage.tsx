/** Une page d'extension ouverte : dans son onglet (l'en-tête de l'app porte ses rubriques), ou empilée, avec son retour. */
import { memo, useCallback, useEffect, useMemo, useState, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useTranslation } from "react-i18next";
import { useCoreScreenActive } from "@tentacle-tv/api-client";
import { Gutter, SkinProvider, useKitSize, useLook, useSkin, type SkinFace } from "@/kit";
import { ScreenScroll, useScreenBack } from "@/kit/navigation";
import { useHeaderFace } from "@/kit/shell/shellStore";
import { HeaderVeil } from "@/kit/shell/HeaderVeil";
import { HEADER, headerFootprint } from "@/kit/shell/headerSize";
import { useInkOver, useOwnPage } from "@/kit/shell/pageUnder";
import { FicheBar } from "@/components/detail/FicheBar";
import { textOf } from "../fields/values";
import { featuredPicture, planPage } from "../nodes/plan";
import type { ViewAddress, ViewDocument } from "../types";
import { usePane } from "../view/paneStore";
import { useView } from "../view/useView";
import { HeadRow } from "./ExtensionHeader";
import { clearHead, setHead, type PageHead } from "./headStore";
import { PageBody, PageWaiting } from "./PageBody";
import { ViewHost } from "./ViewHost";
import { ViewTrouble } from "./ViewTrouble";

interface ExtensionPageProps {
  address: ViewAddress;
  /** Le nom de la page, avant que sa vue ne le dise. */
  title: string;
  chrome: "tab" | "stacked";
  /** Une vue à poser par-dessus, une fois. */
  arrival?: ViewAddress | null;
  /** Les autres pages de la même extension. */
  siblings?: ReactNode;
}

export const ExtensionPage = memo(function ExtensionPage({ address, title, chrome, arrival: asked = null, siblings }: ExtensionPageProps) {
  const [arrival, setArrival] = useState<ViewAddress | null>(asked);
  const { pluginId } = address;
  const view = useView(address, useCallback((doc: ViewDocument) => {
    if (doc.open && !asked) setArrival({ pluginId, path: doc.open.path, state: doc.open.params as Record<string, string> });
  }, [pluginId, asked]));
  const { doc, code, pane, restate, refresh, retry } = view;
  const plan = useMemo(() => (doc ? planPage(doc.body) : null), [doc]);
  const slides = plan?.scene?.node.kind === "carousel";
  const picture = useMemo(() => {
    if (!doc || slides) return null;
    const lead = plan?.scene?.node.kind === "header" ? plan.scene.node.backdrop?.url ?? plan.scene.node.image?.url ?? null : null;
    return lead ?? featuredPicture(doc.body);
  }, [doc, plan, slides]);
  const look = useLook({ id: picture ?? "", pictures: picture ? [picture] : [] });
  const [worn, setWorn] = useState<SkinFace | null>(null);
  const face = slides && worn ? worn : look;
  const tab = chrome === "tab";
  const front = useCoreScreenActive();
  // Deux pages dans l'onglet : celle de devant habille l'en-tête, et le reprend quand on y revient.
  useHeaderFace(tab && front ? "extensions" : "", tab && front ? face : undefined);

  const tabs = plan?.tabs ?? null, search = plan?.search ?? null;
  const wanted = usePane(pane, (now) => (tabs && now.wanted && tabs.param in now.wanted ? now.wanted[tabs.param] : null));
  // Pendant une recherche, aucune rubrique n'est choisie : en toucher une y ramène.
  const value = wanted ?? tabs?.selected ?? (textOf(search?.value ?? null) ? "" : tabs?.tabs[0]?.value ?? "");
  const head = useMemo<PageHead | null>(() => (tabs ? {
    owner: `${address.pluginId}:${address.path}`, title: doc?.title ?? title, tabs: tabs.tabs, value,
    // Changer de rubrique laisse derrière soi les filtres et la recherche de la précédente.
    choose: (next) => restate({ ...cleared(doc?.state ?? {}), [tabs.param]: next }),
    search: search ? { field: search, change: (text) => restate({ [search.key]: text }) } : null,
  } : null), [address, doc, title, tabs, search, value, restate]);
  const owner = `${address.pluginId}:${address.path}`;
  useEffect(() => { if (tab && front) setHead(head); }, [tab, front, head]);
  useEffect(() => (tab ? () => clearHead(owner) : undefined), [tab, owner]);

  const reload = useCallback(() => refresh(true), [refresh]);
  return (
    <SkinProvider face={face}>
      <ViewHost address={address} view={view} place="page" arrival={arrival}>
        <View style={st.fill}>
          {doc && plan ? <PageBody doc={doc} plan={plan} onRefresh={reload} onFace={setWorn} lead={siblings} named={!tabs} />
            : code ? <ScreenScroll belowHeader><Gutter style={st.trouble}><ViewTrouble code={code} onRetry={retry} /></Gutter></ScreenScroll>
              : <PageWaiting />}
        </View>
        {tab ? null : <StackedHead head={head} title={doc?.title ?? title} face={face} />}
      </ViewHost>
    </SkinProvider>
  );
});

const cleared = (state: Record<string, unknown>): Record<string, string> => Object.fromEntries(Object.keys(state).map((key) => [key, ""]));

/** Empilée, la page porte ses rubriques elle-même : leurs verres sont sombres sur son image, clairs sur sa page. */
function StackedHead({ head, title, face }: { head: PageHead | null; title: string; face: SkinFace | undefined }) {
  const { t } = useTranslation("titleMobile");
  const { back } = useScreenBack();
  const { mode } = useSkin();
  const { pad } = useKitSize();
  const page = useOwnPage();
  const middle = headerFootprint(useSafeAreaInsets().top, pad) + (pad ? HEADER.height : 0) - HEADER.foot - HEADER.height / 2;
  const over = useInkOver(page, middle) === "light" && mode === "light";
  if (!head) return <FicheBar title={title} face={face} />;
  return (
    <>
      <HeaderVeil page={page} />
      <SkinProvider mode={over ? "dark" : mode} face={face}><HeadRow head={head} back={{ label: t("back"), onPress: back }} /></SkinProvider>
    </>
  );
}

const st = StyleSheet.create({ fill: { flex: 1 }, trouble: { paddingTop: 24 } });
