/**
 * `/plugin/title` : un élément d'une extension, en fiche. Trois façons d'y venir :
 *  - une vue (`plugin`, `path`, `state`) : une carte de l'extension ;
 *  - un lien vers sa page (`plugin`, `page`, `state` ; ou `href`, d'un lien venu de dehors) : un résultat de recherche ;
 *  - un titre que la bibliothèque n'a pas (`title`, « movie:603 ») : l'extension qui le connaît dit sa page.
 * Un lien ouvre la page de l'extension AVEC la vue à montrer (`open`) : si c'est une fiche, elle prend tout l'écran ; sinon la
 * page se montre, et la vue par-dessus. Une extension sans vues : sa page d'avant.
 */
import { useEffect, useMemo, useState } from "react";
import { Redirect, useLocalSearchParams, type Href } from "expo-router";
import { askOrRefuse, useCoreQuery } from "@tentacle-tv/api-client";
import { Gutter, SkinProvider } from "@/kit";
import { ScreenScroll } from "@/kit/navigation";
import { FicheBar } from "@/components/detail/FicheBar";
import { useTitleProvider } from "@/components/external/useExternalTitle";
import { useShellInsets } from "@/kit/shell";
import { readHref, readState } from "../act/address";
import { seedOf, type Seed } from "../act/seeds";
import type { ViewAddress, ViewPage, ViewState } from "../types";
import { refusalOf, useViewClient, useViewLanguage } from "../view/client";
import { useView } from "../view/useView";
import { ExtensionFiche, ficheHeader, FicheWaiting } from "./ExtensionFiche";
import { ExtensionPage } from "./ExtensionPage";
import { nativePageOf, useNativePages } from "./useNativePages";
import { ViewTrouble } from "./ViewTrouble";

const text = (value: unknown): string => (typeof value === "string" ? value : "");

export function TitleRoute() {
  const params = useLocalSearchParams<Record<string, string>>();
  const seed = seedOf(text(params.key));
  const plugin = text(params.plugin), path = text(params.path);
  if (plugin && path) return <Opened address={{ pluginId: plugin, path, state: readState(params.state) }} seed={seed} />;
  if (params.title) return <Absent title={text(params.title)} seed={seed} />;
  return <Linked plugin={plugin} to={params.page ? { path: text(params.page), state: readState(params.state) } : readHref(text(params.href))} seed={seed} />;
}

/** Un titre absent : une extension en connaît la page, ou elle n'en a pas. */
function Absent({ title, seed }: { title: string; seed: Seed | null }) {
  const lang = useViewLanguage();
  const { provider } = useTitleProvider();
  const states = useCoreQuery({ domain: "extensions", type: "titleStates", keys: [title], lang });
  const href = states.data?.[title]?.page?.href;
  if (href && provider) return <Linked plugin={provider.pluginId} to={readHref(href)} seed={seed} />;
  return states.status === "loading" ? <Waiting seed={seed} /> : <Trouble code={states.code ?? "view_not_found"} title={seed?.title} onRetry={() => void states.reload()} />;
}

function Linked({ plugin, to, seed }: { plugin: string; to: { path: string; state: ViewState }; seed: Seed | null }) {
  const { pages, settled } = useNativePages();
  const { path } = to, asked = JSON.stringify(to.state);
  // Une adresse stable : la route en refabrique une à chaque rendu.
  const state = useMemo(() => readState(asked), [asked]);
  const page = nativePageOf(pages, plugin, path);
  if (page) return <Landing page={page} state={state} seed={seed} />;
  if (!settled) return <Waiting seed={seed} />;
  const query = new URLSearchParams(state).toString();
  return <Redirect href={{ pathname: "/plugin/[pluginId]", params: { pluginId: plugin, path, ...(query ? { query: `?${query}` } : {}) } } as unknown as Href} />;
}

/** La page visée, lue une fois : ce qu'elle veut ouvrir à l'arrivée. */
function Landing({ page, state, seed }: { page: ViewPage; state: Record<string, string>; seed: Seed | null }) {
  const client = useViewClient();
  const [target, setTarget] = useState<ViewAddress | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const [turn, setTurn] = useState(0);
  const { pluginId, view } = page;
  useEffect(() => {
    let gone = false;
    setFailed(null);
    askOrRefuse({ domain: "extensions", type: "viewOpen", pluginId, path: view, state, client }).then(
      ({ open }) => { if (!gone) setTarget(open ? { pluginId, path: open.path, state: open.params as Record<string, string> } : { pluginId, path: view, state }); },
      (error: unknown) => { if (!gone) setFailed(refusalOf(error)); },
    );
    return () => { gone = true; };
  }, [pluginId, view, state, client, turn]);
  if (target) return <Opened address={target} seed={seed} under={{ page, state }} />;
  return failed ? <Trouble code={failed} title={seed?.title ?? page.label} onRetry={() => setTurn((n) => n + 1)} /> : <Waiting seed={seed} />;
}

interface OpenedProps {
  address: ViewAddress;
  seed: Seed | null;
  /** La page d'où elle vient : ce qui n'est pas une fiche se pose par-dessus elle. */
  under?: { page: ViewPage; state: Record<string, string> };
}

function Opened({ address, seed, under }: OpenedProps) {
  const name = JSON.stringify(address);
  // Une adresse stable : la route en refabrique une à chaque rendu.
  const stable = useMemo<ViewAddress>(() => JSON.parse(name) as ViewAddress, [name]);
  const view = useView(stable);
  const { doc, code } = view;
  if (!doc && code) return <Trouble code={code} title={seed?.title} onRetry={view.retry} />;
  if (doc && !ficheHeader(doc)) {
    if (under && under.page.view !== stable.path) return <ExtensionPage address={{ pluginId: stable.pluginId, path: under.page.view, state: {} }} title={under.page.label} chrome="stacked" arrival={stable} />;
    return <ExtensionPage address={stable} title={doc.title} chrome="stacked" />;
  }
  return <ExtensionFiche address={stable} view={view} seed={seed} />;
}

function Waiting({ seed }: { seed: Seed | null }) {
  return <SkinProvider><FicheWaiting seed={seed} /><FicheBar title={seed?.title ?? ""} face={undefined} /></SkinProvider>;
}

function Trouble({ code, title, onRetry }: { code: string; title?: string; onRetry: () => void }) {
  const { top } = useShellInsets();
  return (
    <SkinProvider>
      <ScreenScroll contentContainerStyle={{ paddingTop: top + 24 }}><Gutter><ViewTrouble code={code} onRetry={onRetry} /></Gutter></ScreenScroll>
      <FicheBar title={title ?? ""} face={undefined} />
    </SkinProvider>
  );
}
