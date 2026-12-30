import { useCallback, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useLibraries } from "@tentacle-tv/api-client";
import { RAIL_HOME_KEY, applyRailOrder, libraryRailKey, railLayoutFromSetup, railSetupLibraryKeys, type RailLayout } from "@tentacle-tv/tv-core";
import type { NavEntry, NavRailProps } from "../../redesign/nav/NavRail";
import type { RailSetupLibrary } from "../../redesign/screens/railSetup/railSetupTypes";
import { useNavCatalog } from "../nav/useNavCatalog";
import { useNavEntries } from "../nav/useNavEntries";
import { useRequestsAccessory } from "../vigie/RequestsEntry";

/**
 * Le BROUILLON de la préconfiguration : la disposition actuelle du profil
 * (`useNavCatalog`, pré-rempli), ce qu'on y coche, et la disposition qui en
 * découle (`railLayoutFromSetup`, le socle) — rien n'est enregistré ici :
 * « Continuer » le confie à la porte (`useRailSetupGate`).
 *
 * - OK sur une ligne épingle ou retire la bibliothèque (une surcharge du
 *   brouillon ; une bibliothèque arrivée depuis garde son état d'avant). Leur
 *   ordre se règle dans Réglages › Navigation.
 * - La barre dessinée à côté est la VRAIE (`useNavEntries`, les demandes en
 *   cours), sur la disposition qui serait enregistrée.
 */
export function useRailSetupEditor(current: RailLayout) {
  const { t } = useTranslation("nav");
  const catalog = useNavCatalog();
  const { data } = useLibraries();
  const nav = useNavEntries();
  const accessory = useRequestsAccessory();
  /** Les bibliothèques basculées sur cette page : épinglée (vrai) ou retirée. */
  const [pinned, setPinned] = useState<Record<string, boolean>>({});

  const notes = useMemo(() => {
    const said = new Map<string, string>();
    for (const library of data ?? []) {
      const count = library.RecursiveItemCount;
      if (count == null) continue;
      const series = library.CollectionType?.toLowerCase() === "tvshows";
      said.set(libraryRailKey(library.Id), t(series ? "librarySeries" : "libraryTitles", { count }));
    }
    return said;
  }, [data, t]);

  const libraries = useMemo<RailSetupLibrary[]>(() => {
    const keys = new Set(railSetupLibraryKeys(catalog.keys));
    return catalog.entries
      .filter((entry) => keys.has(entry.key))
      .map(({ key, label, icon, hidden }) => ({ key, label, icon, note: notes.get(key), pinned: pinned[key] ?? !hidden }));
  }, [catalog, notes, pinned]);
  const librariesRef = useRef(libraries);
  librariesRef.current = libraries;

  /** La disposition qu'on enregistrerait maintenant. */
  const layout = useMemo<RailLayout>(
    () =>
      railLayoutFromSetup(current, catalog.keys, {
        offered: libraries.map((library) => library.key),
        pinned: libraries.filter((library) => library.pinned).map((library) => library.key),
      }),
    [current, catalog.keys, libraries],
  );

  const preview = useMemo<NavRailProps>(() => {
    const hidden = new Set(layout.masquees);
    const shown = applyRailOrder(catalog.entries, layout.order, (entry) => entry.key).filter((entry) => !hidden.has(entry.key));
    const home: NavEntry = { key: RAIL_HOME_KEY, label: t("home"), icon: "home" };
    return { ...nav, accessory, entries: [home, ...shown.map(({ key, label, icon }) => ({ key, label, icon }))], activeKey: RAIL_HOME_KEY, expanded: true };
  }, [catalog.entries, layout, nav, accessory, t]);

  const togglePin = useCallback((key: string) => {
    const library = librariesRef.current.find((entry) => entry.key === key);
    if (library) setPinned((previous) => ({ ...previous, [key]: !library.pinned }));
  }, []);

  return { libraries, preview, layout, togglePin };
}
