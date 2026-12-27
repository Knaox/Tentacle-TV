/**
 * LES RANGÉES D'EXTENSION que le compte n'a jamais réglées. Le moteur place celles qu'il connaît (allumées, déplacées) et
 * nomme celles qu'on a éteintes ; une extension dont il ne dit rien vient après toutes les autres, comme sur le bureau.
 */
import { useMemo } from "react";
import { useCoreFeature, useCoreQuery } from "@tentacle-tv/api-client";
import type { ExtViewSlotEntry } from "@tentacle-tv/core/generated/ExtViewSlotEntry";
import type { HomeRowModel } from "@tentacle-tv/core/generated/HomeRowModel";
import type { HomeRowsModel } from "@tentacle-tv/core/generated/HomeRowsModel";
import { useViewLanguage } from "../view/client";

const NONE: readonly HomeRowModel[] = [];

export function withUnsetExtensions({ rows, extensionsOff }: Pick<HomeRowsModel, "rows" | "extensionsOff">, slots: readonly ExtViewSlotEntry[]): readonly HomeRowModel[] {
  const settled = new Set([...extensionsOff, ...rows.flatMap(({ extension }) => (extension ? [extension] : []))]);
  const unset = [...new Set(slots.flatMap(({ place, pluginId }) => (place === "home" && !settled.has(pluginId) ? [pluginId] : [])))];
  if (unset.length === 0) return rows;
  return [...rows, ...unset.map((extension): HomeRowModel => ({
    key: `extension:${extension}`, source: "extension", shape: "poster", titleKey: null, library: null, seeAll: null, recoRow: null, hideWhenEmpty: true, extension,
  }))];
}

/** Toutes les rangées de l'accueil, celles des extensions comprises. Stable tant que rien ne change. */
export function useHomeRowsWithExtensions(model: HomeRowsModel | undefined): readonly HomeRowModel[] {
  const served = useCoreFeature("extensions.views");
  const lang = useViewLanguage();
  const slots = useCoreQuery(served ? { domain: "extensions", type: "viewSlots", lang } : null).data;
  return useMemo(() => (model ? (slots ? withUnsetExtensions(model, slots) : model.rows) : NONE), [model, slots]);
}
