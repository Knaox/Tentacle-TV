import { useCallback, useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useNavigation } from "@react-navigation/native";
import type { NativeStackNavigationProp } from "@react-navigation/native-stack";
import { useSearchBrowse, type SearchBrowseTarget } from "@tentacle-tv/api-client";
import type { MediaItem, SearchPersonHit } from "@tentacle-tv/shared";
import { PERSON_RAIL_KEY, oldestFirst, personEntryKey } from "@tentacle-tv/tv-core";
import type { RootStackParamList } from "../../navigation/types";
import type { CardModel } from "../../redesign/cards/cardTypes";
import { PersonView } from "../../redesign/screens/browse/PersonView";
import type { StatusPanelProps } from "../../redesign/screens/shared/StatusPanel";
import { detailSkin } from "../detail/detailImages";
import { usePosterGrid } from "../grid/usePosterGrid";
import { RedesignScreen } from "../screen/RedesignScreen";
import { useRedesignScreen } from "../screen/useRedesignScreen";
import { usePersonRoles } from "./usePersonRoles";

/**
 * Une personne (Apple TV, Android TV) : ses titres de la bibliothèque
 * (`/api/search/person`), dans l'ordre où elle les a faits. On y arrive par la
 * recherche — le générique d'une fiche est du texte, personne n'y prend le
 * focus. Une page poussée avec la barre, sans entrée allumée : Retour recule
 * (tv-core `focus/personFocus.ts`).
 */
interface Params {
  id?: string;
  name: string;
}

/** Les métiers que l'interface sait dire, au plus deux. */
const ROLES = new Set(["Actor", "Director", "Writer", "Creator", "Composer", "Producer"]);

function jobsOf(person: SearchPersonHit | undefined | null, t: (key: string) => string): string {
  const jobs = (person?.roles ?? []).filter((role) => ROLES.has(role)).slice(0, 2);
  return (jobs.length > 0 ? jobs : ["Actor"]).map((role) => t(`media:role${role}`)).join(", ");
}

export function PersonRedesign({ id, name }: Params) {
  const { t } = useTranslation();
  const navigation = useNavigation<NativeStackNavigationProp<RootStackParamList>>();
  const target = useMemo<SearchBrowseTarget | null>(() => (id ? { kind: "person", id } : null), [id]);
  const { data, isError, refetch } = useSearchBrowse(target, 120);
  // Les cartes lisent un `MediaItem` : un résultat du moteur en est un sous-ensemble.
  const items = useMemo(() => oldestFirst((data?.items ?? []).map((hit) => hit.item as unknown as MediaItem)), [data]);
  const ids = useMemo(() => items.map((item) => item.Id), [items]);
  const roles = usePersonRoles(id, ids);
  const grid = usePosterGrid(items);
  const { roleIn } = roles;
  const cards = useMemo(() => {
    const jobs = new Map((data?.items ?? []).map((hit) => [hit.item.Id, hit.match.role]));
    return grid.cards.map((card): CardModel => {
      const role = roleIn(card.id);
      const job = jobs.get(card.id);
      const focusNote = role ? t("tvDetail:inTheRole", { role }) : job && job !== "Actor" && ROLES.has(job) ? t(`media:role${job}`) : undefined;
      return { ...card, focusNote };
    });
  }, [grid.cards, data, roleIn, t]);

  const failed = isError && !data;
  const loading = target !== null && !data && !failed;
  const goBack = useCallback(() => navigation.goBack(), [navigation]);
  const retry = useCallback(() => void refetch(), [refetch]);
  const status: StatusPanelProps | null = failed
    ? {
        kind: "error",
        title: t("media:personLoadError"),
        message: t("common:contentErrorMessage"),
        primary: { label: t("common:retry"), icon: "refresh", onPress: retry },
      }
    : null;
  const empty = !loading && !status && items.length === 0 ? { message: t("media:personLibraryEmpty"), actionLabel: t("nav:search") } : null;
  const screen = useRedesignScreen({ railKey: PERSON_RAIL_KEY, entryKey: personEntryKey({ failed, items: loading ? null : items.length }) });
  const { onFocus } = roles;
  const { onFocusCard } = grid;
  const onCard = useCallback(
    (card: CardModel) => {
      onFocus(card.id);
      onFocusCard?.(card);
    },
    [onFocus, onFocusCard],
  );
  return (
    <RedesignScreen screen={screen}>
      <PersonView
        nav={screen.nav}
        name={name}
        summary={data ? t("tvDetail:personTitles", { role: jobsOf(data.person, t), count: data.total }) : undefined}
        rowTitle={t("tvDetail:oldestFirst")}
        cards={cards}
        skin={detailSkin(items[0])}
        loading={loading}
        empty={empty}
        status={status}
        onEmptyAction={goBack}
        onPressCard={grid.onPressCard}
        onLongPressCard={grid.onLongPressCard}
        onFocusCard={onCard}
      />
      {grid.sheet}
    </RedesignScreen>
  );
}
