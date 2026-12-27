/**
 * L'EXTENSION HORS DE SES PAGES : les vues qu'elle déclare pour un lieu de l'app (l'accueil, une fiche, une recherche). Le
 * lieu ne connaît aucune extension : il pose son emplacement en une ligne, et rien ne s'y voit tant qu'aucune n'a rien à
 * dire. Ni silhouette, ni erreur, ni place vide.
 */
import { memo, useEffect, useMemo, useState } from "react";
import { View, type StyleProp, type ViewStyle } from "react-native";
import { useCoreFeature, useCoreQuery } from "@tentacle-tv/api-client";
import type { ExtViewSlotEntry } from "@tentacle-tv/core/generated/ExtViewSlotEntry";
import type { ExtViewSlotPlace } from "@tentacle-tv/core/generated/ExtViewSlotPlace";
import { Nodes } from "../nodes/Nodes";
import type { ViewAddress } from "../types";
import { useViewLanguage } from "../view/client";
import { useView } from "../view/useView";
import { ViewHost } from "./ViewHost";

interface ExtensionSlotProps {
  place: ExtViewSlotPlace;
  /** Une seule extension : la rangée d'accueil de celle-ci. */
  plugin?: string;
  /** Ce que ce lieu sait : `{ title: "tv:1399", item: <id> }`, `{ q }`. */
  params?: Readonly<Record<string, string>>;
  /** L'emplacement n'a rien à montrer, ou de nouveau quelque chose. */
  onEmpty?: (empty: boolean) => void;
  style?: StyleProp<ViewStyle>;
}

const NONE: readonly ExtViewSlotEntry[] = [];

export const ExtensionSlot = memo(function ExtensionSlot({ place, plugin, params, onEmpty, style }: ExtensionSlotProps) {
  const served = useCoreFeature("extensions.views");
  const lang = useViewLanguage();
  const slots = useCoreQuery(served ? { domain: "extensions", type: "viewSlots", lang } : null);
  const state = JSON.stringify(params ?? {});
  const entries = useMemo(() => (slots.data ?? NONE).filter((entry) => entry.place === place && (plugin === undefined || entry.pluginId === plugin)), [slots.data, place, plugin]);
  const none = entries.length === 0 && (!served || slots.status !== "loading");
  useEffect(() => { if (none) onEmpty?.(true); }, [none, onEmpty]);
  return <>{entries.map((entry) => <Slot key={`${entry.pluginId}${entry.view}${state}`} entry={entry} state={state} onEmpty={onEmpty} style={style} />)}</>;
});

function Slot({ entry, state, onEmpty, style }: { entry: ExtViewSlotEntry; state: string; onEmpty?: (empty: boolean) => void; style?: StyleProp<ViewStyle> }) {
  const [address] = useState<ViewAddress>(() => ({ pluginId: entry.pluginId, path: entry.view, state: JSON.parse(state) as Record<string, string> }));
  const view = useView(address);
  const { doc, code } = view;
  const empty = doc === null || doc.body.length === 0;
  const settled = doc !== null || code !== null;
  useEffect(() => { if (settled) onEmpty?.(empty); }, [settled, empty, onEmpty]);
  if (empty) return null;
  return <ViewHost address={address} view={view} place="slot"><View style={style}><Nodes nodes={doc.body} at="n" /></View></ViewHost>;
}
