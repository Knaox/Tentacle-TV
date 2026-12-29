/**
 * `/plugin/title` : un élément d'une extension, en fiche. Trois façons d'y venir :
 *  - une vue (`plugin`, `path`, `state`) : une carte de l'extension ;
 *  - un lien vers sa page (`plugin`, `page`, `state` ; ou `href`, d'un lien venu de dehors) : un résultat de recherche ;
 *  - un titre que la bibliothèque n'a pas (`title`, « movie:603 ») : l'extension qui le connaît dit sa page.
 * Un lien ouvre la page de l'extension AVEC la vue à montrer (`open`) : si c'est une fiche, elle prend tout l'écran ; sinon la
 * page se montre, et la vue par-dessus. Une extension sans vues : sa page d'avant.
 */
import { useMemo } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { Redirect, useLocalSearchParams, type Href } from "expo-router";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { ExtViewLanding } from "@tentacle-tv/core/generated/ExtViewLanding";
import { Gutter, SkinProvider } from "@/kit";
import { ScreenScroll } from "@/kit/navigation";
import { FicheBar } from "@/components/detail/FicheBar";
import { useShellInsets } from "@/kit/shell";
import { readState } from "../act/address";
import { seedOf } from "../act/seeds";
import type { ViewAddress, ViewPage, ViewState } from "../types";
import { useViewClient } from "../view/client";
import { useView } from "../view/useView";
import { ExtensionFiche, ficheHeader } from "./ExtensionFiche";
import { askListAgain } from "./askListAgain";
import { ExtensionPage } from "./ExtensionPage";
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
  if (why) return <Trouble code={why} title={seed?.title ?? under?.label} onRetry={code ? retry : view.retry} />;
  if (address && doc && !ficheHeader(doc)) {
    if (under && under.view !== address.path) return <ExtensionPage address={{ pluginId: address.pluginId, path: under.view, state: {} }} title={under.label} chrome="stacked" arrival={address} />;
    return <ExtensionPage address={address} title={doc.title} chrome="stacked" />;
  }
  // La même fiche du premier instant à la vue arrivée : l'affiche touchée n'en bouge pas.
  return <ExtensionFiche address={address} view={view} seed={seed} />;
}

interface Target {
  /** La vue à montrer ; `null` : on suit encore le lien. */
  address: ViewAddress | null;
  /** La page d'où elle vient : ce qui n'est pas une fiche se pose par-dessus elle. */
  under?: ViewPage;
  code: string | null;
  retry: () => void;
  /** Une extension sans vues : sa page d'avant. */
  elsewhere?: Href;
}

/** Où mène la route : une vue tout de suite ; sinon le moteur suit le lien, ou demande à l'extension qui connaît ce titre. */
function useTarget(params: Partial<Record<string, string>>): Target {
  const client = useViewClient();
  const cache = useQueryClient();
  const plugin = text(params.plugin), path = text(params.path), title = plugin ? "" : text(params.title);
  // Des adresses en texte : la route en refabrique une à chaque rendu.
  const given = plugin && path ? JSON.stringify({ pluginId: plugin, path, state: readState(params.state) }) : null;
  const direct = useMemo(() => (given ? JSON.parse(given) as ViewAddress : null), [given]);
  const link = plugin ? { pluginId: plugin, path: text(params.page) || text(params.href), state: params.page ? readState(params.state) : {} } : title ? { title, state: {} } : null;
  const { data, code, reload } = useCoreQuery(given || !link ? null : { domain: "extensions", type: "viewLanding", ...link, client });
  const landed = data ? JSON.stringify(data) : null;
  const address = useMemo<ViewAddress | null>(() => {
    const to = landed ? JSON.parse(landed) as ExtViewLanding : null;
    return to?.kind === "view" ? { pluginId: to.pluginId, path: to.path, state: to.state as ViewState } : null;
  }, [landed]);
  // Un serveur qui se taisait : ses extensions se redemandent avec lui.
  const retry = () => { void askListAgain(cache, client.lang); void reload(); };
  if (direct) return { address: direct, code: null, retry };
  if (data?.kind === "web") return { address: null, code: null, retry, elsewhere: { pathname: "/plugin/[pluginId]", params: { pluginId: data.pluginId, path: data.path, ...(data.query ? { query: data.query } : {}) } } as unknown as Href };
  if (data) return { address, under: data.under, code: null, retry };
  return { address: null, code: link ? code : "view_not_found", retry };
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
