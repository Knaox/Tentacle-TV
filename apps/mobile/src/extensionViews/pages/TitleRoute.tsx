/**
 * `/plugin/title` : un élément d'une extension, en fiche. Trois façons d'y venir :
 *  - une vue (`plugin`, `path`, `state`) : une carte de l'extension ;
 *  - un lien vers sa page (`plugin`, `page`, `state` ; ou `href`, d'un lien venu de dehors) : un résultat de recherche ;
 *  - un titre que la bibliothèque n'a pas (`title`, « movie:603 ») : l'extension qui le connaît dit sa page.
 * Un lien ouvre la page de l'extension AVEC la vue à montrer (`open`) : si c'est une fiche, elle prend tout l'écran ; sinon la
 * page se montre, et la vue par-dessus. Une extension sans vues : sa page d'avant.
 */
import { useEffect, useMemo, useState } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { Redirect, useLocalSearchParams, type Href } from "expo-router";
import { askOrRefuse, useCoreQuery } from "@tentacle-tv/api-client";
import { Gutter, SkinProvider } from "@/kit";
import { ScreenScroll } from "@/kit/navigation";
import { FicheBar } from "@/components/detail/FicheBar";
import { useTitleProvider } from "@/components/external/useExternalTitle";
import { useActivePlugins } from "@/hooks/useActivePlugins";
import { useShellInsets } from "@/kit/shell";
import { readHref, readState } from "../act/address";
import { seedOf } from "../act/seeds";
import type { ViewAddress, ViewPage, ViewState } from "../types";
import { refusalOf, useViewClient, useViewLanguage } from "../view/client";
import { useView } from "../view/useView";
import { ExtensionFiche, ficheHeader } from "./ExtensionFiche";
import { askPagesAgain } from "./askPagesAgain";
import { ExtensionPage } from "./ExtensionPage";
import { surfaceOf } from "./pageSurface";
import { useNativePages } from "./useNativePages";
import { ViewTrouble } from "./ViewTrouble";

const text = (value: unknown): string => (typeof value === "string" ? value : "");

export function TitleRoute() {
  const params = useLocalSearchParams<Record<string, string>>();
  const seed = seedOf(text(params.key));
  const { address, under, code, retry, elsewhere } = useTarget(params);
  const view = useView(address);
  const { doc } = view;
  if (elsewhere) return <Redirect href={elsewhere} />;
  const why = code ?? (doc ? null : view.code);
  if (why) return <Trouble code={why} title={seed?.title ?? under?.page.label} onRetry={code ? retry : view.retry} />;
  if (address && doc && !ficheHeader(doc)) {
    if (under && under.page.view !== address.path) return <ExtensionPage address={{ pluginId: address.pluginId, path: under.page.view, state: {} }} title={under.page.label} chrome="stacked" arrival={address} />;
    return <ExtensionPage address={address} title={doc.title} chrome="stacked" />;
  }
  // La même fiche du premier instant à la vue arrivée : l'affiche touchée n'en bouge pas.
  return <ExtensionFiche address={address} view={view} seed={seed} />;
}

interface Target {
  /** La vue à montrer ; `null` : on suit encore le lien. */
  address: ViewAddress | null;
  /** La page d'où elle vient : ce qui n'est pas une fiche se pose par-dessus elle. */
  under?: { page: ViewPage };
  code: string | null;
  retry: () => void;
  /** Une extension sans vues : sa page d'avant. */
  elsewhere?: Href;
}

/** Où mène la route : une vue tout de suite, un lien vers une page, ou un titre dont une extension connaît la page. */
function useTarget(params: Partial<Record<string, string>>): Target {
  const client = useViewClient();
  const lang = useViewLanguage();
  const cache = useQueryClient();
  const { provider } = useTitleProvider();
  const plugins = useActivePlugins();
  const known = useNativePages();
  const plugin = text(params.plugin), path = text(params.path), title = plugin ? "" : text(params.title);
  const states = useCoreQuery(title ? { domain: "extensions", type: "titleStates", keys: [title], lang } : null);
  const href = states.data?.[title]?.page?.href;
  // Des adresses en texte : la route en refabrique une à chaque rendu.
  const given = plugin && path ? JSON.stringify({ pluginId: plugin, path, state: readState(params.state) }) : null;
  const link = given ? null
    : plugin ? JSON.stringify(params.page ? { path: text(params.page), state: readState(params.state) } : readHref(text(params.href)))
      : href && provider ? JSON.stringify(readHref(href)) : null;
  const owner = plugin || provider?.pluginId || "";
  const to = useMemo(() => (link ? JSON.parse(link) as { path: string; state: ViewState } : null), [link]);
  const surface = to ? surfaceOf(known, owner, to.path) : null;
  const page = surface?.kind === "native" ? surface.page : undefined;

  const [landed, setLanded] = useState<{ link: string; address: ViewAddress } | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const [turn, setTurn] = useState(0);
  const from = page?.view;
  // La page visée, lue une fois : ce qu'elle veut ouvrir à l'arrivée.
  useEffect(() => {
    if (!link || !to || !from) return undefined;
    let gone = false;
    setFailed(null);
    askOrRefuse({ domain: "extensions", type: "viewOpen", pluginId: owner, path: from, state: to.state, client }).then(
      ({ open }) => { if (!gone) setLanded({ link, address: open ? { pluginId: owner, path: open.path, state: open.params as Record<string, string> } : { pluginId: owner, path: from, state: to.state } }); },
      (error: unknown) => { if (!gone) setFailed(refusalOf(error)); },
    );
    return () => { gone = true; };
  }, [link, to, from, owner, client, turn]);

  const direct = useMemo(() => (given ? JSON.parse(given) as ViewAddress : null), [given]);
  const retry = () => {
    if (surface?.kind === "trouble" || (title && !known.established) || plugins.isError) void askPagesAgain(cache, lang);
    if (title && !link) void states.reload(); else setTurn((n) => n + 1);
  };
  if (direct) return { address: direct, code: null, retry };
  // Personne ne connaît ce titre : vrai seulement si le serveur a dit ses extensions. Muet, il laisse la question sans réponse.
  const told = known.established && !plugins.isLoading && !plugins.isError;
  const nobody = told ? "view_not_found" : known.trouble ?? (plugins.isError ? "server_unavailable" : null);
  if (title && !link) return { address: null, code: states.status === "loading" ? null : states.code ?? nobody, retry };
  if (page) return { address: landed?.link === link ? landed.address : null, under: { page }, code: failed, retry };
  if (!to || surface?.kind !== "web") return { address: null, code: surface?.kind === "trouble" ? surface.code : null, retry };
  const query = new URLSearchParams(to.state).toString();
  return { address: null, code: null, retry, elsewhere: { pathname: "/plugin/[pluginId]", params: { pluginId: owner, path: to.path, ...(query ? { query: `?${query}` } : {}) } } as unknown as Href };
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
