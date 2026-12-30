import { useCallback, useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useNavigation } from "@react-navigation/native";
import type { NativeStackNavigationProp } from "@react-navigation/native-stack";
import { useJellyfinClient, useSearchBrowse, type SearchBrowseTarget } from "@tentacle-tv/api-client";
import { initials, matchReason, personMeta, type MediaItem } from "@tentacle-tv/shared";
import { browseEntryKey } from "@tentacle-tv/tv-core";
import { TV_STAGE } from "@tentacle-tv/theme";
import type { RootStackParamList } from "../../navigation/types";
import { useBrowseFocus } from "../../platform/tvos/screens/browse";
import { BrowseView } from "../../redesign/screens/browse/BrowseView";
import type { StatusPanelProps } from "../../redesign/screens/shared/StatusPanel";
import { imagePixels } from "../cards/imagePixels";
import { GridSettleProvider } from "../../redesign/screens/library/gridSettlePort";
import { useGridColumnEntries } from "../grid/useGridColumnEntries";
import { usePosterGrid } from "../grid/usePosterGrid";
import { RedesignScreen } from "../screen/RedesignScreen";
import { useRedesignScreen } from "../screen/useRedesignScreen";

type Params = RootStackParamList["SearchBrowse"];

/** Le portrait, à l'échelle de l'interface (`imagePixels` : net sur une Apple TV 4K, à sa taille sur Android TV). */
const PORTRAIT_HEIGHT = imagePixels(TV_STAGE.card.person.size);

/**
 * Parcourir, refondu (Apple TV) : la filmographie d'une personne, un genre ou
 * un studio, dans la bibliothèque (`/api/search/person|genre|studio`) — une
 * étagère, pas un catalogue. Un morceau de la recherche : « Rechercher » reste
 * actif dans la navigation, et Menu, Retour comme « Rechercher » y ramènent
 * (la recherche rend alors sa barre).
 *
 * L'arrivée vise la première affiche (parité LG). Pendant un chargement, la
 * croix Retour — seule action — tient le focus : la première affiche le
 * reprend à son arrivée, tant qu'aucune affiche ne l'a eu ; « Réessayer »
 * aussi, si l'erreur arrive. Arrivée sur une page déjà là, la croix ne le
 * prend jamais (`useBackFocus`) ; « haut », depuis n'importe quelle affiche
 * de la première rangée, la rend (groupe `browse:header`). Décidé par tv-core
 * (`focus/gridFocus.ts`), posé par `platform/tvos/screens/browse.ts`.
 */
export function BrowseRedesign({ kind, id, name }: Params) {
  const { t } = useTranslation();
  const navigation = useNavigation<NativeStackNavigationProp<RootStackParamList>>();
  const client = useJellyfinClient();
  const target = useMemo<SearchBrowseTarget | null>(() => {
    if (kind === "person") return id ? { kind: "person", id } : null;
    return { kind, name };
  }, [kind, id, name]);
  const { data, isError, refetch } = useSearchBrowse(target, 120);
  // Les cartes lisent un `MediaItem` : un résultat du moteur en est un sous-ensemble.
  const items = useMemo(() => (data?.items ?? []).map((hit) => hit.item as unknown as MediaItem), [data]);
  const grid = usePosterGrid(items);
  const person = kind === "person";
  // La grille s'ouvre sur sa première ligne, l'en-tête au-dessus : la zone d'aperçu dit donc chez qui l'on est,
  // au-dessus de chaque titre (la note de focus d'une carte).
  const cards = useMemo(() => {
    const matches = new Map((data?.items ?? []).map((hit) => [hit.item.Id, hit.match]));
    return grid.cards.map((card) => {
      const match = matches.get(card.id);
      return { ...card, focusNote: (match && matchReason(t, match)) || name };
    });
  }, [grid.cards, data, name, t]);

  const goBack = useCallback(() => navigation.goBack(), [navigation]);
  const retry = useCallback(() => void refetch(), [refetch]);

  const failed = isError && !data;
  const loading = target !== null && !data && !failed;
  const status: StatusPanelProps | null = failed
    ? {
        kind: "error",
        title: person ? t("media:personLoadError") : t("common:contentErrorTitle"),
        message: t("common:contentErrorMessage"),
        primary: { label: t("common:retry"), icon: "refresh", onPress: retry },
      }
    : null;
  const empty = !loading && !status && items.length === 0
    ? { title: person ? t("media:personLibraryEmpty") : t("common:noResultsLibrary") }
    : null;
  const order = person ? t("search:sortedByYear") : t("search:sortedByRating");
  const meta = data ? `${person && data.person ? personMeta(t, data.person) : t("search:countTitles", { count: data.total })} · ${order}` : undefined;
  const portraitUri = person && data?.person?.imageTag
    ? client.getImageUrl(data.person.id, "Primary", { height: PORTRAIT_HEIGHT, tag: data.person.imageTag, quality: 85 })
    : undefined;

  const entryKey = browseEntryKey({ failed: status !== null, items: items.length });
  // Une page poussée : Retour y recule, rail ouvert ou non (`BackScope`).
  const screen = useRedesignScreen({ railKey: "Search", entryKey, onReselect: goBack });
  const { focus } = screen;
  const gridSettled = useGridColumnEntries(focus, grid.cards.length);
  useBrowseFocus(focus, { entryKey, items: items.length, failed });

  return (
    <RedesignScreen screen={screen}>
      <GridSettleProvider value={gridSettled}>
        <BrowseView
          nav={screen.nav}
          kind={kind}
          kicker={person ? t("search:filmographyTitle") : t(`search:${kind}`)}
          name={name}
          meta={meta}
          portraitUri={portraitUri}
          initials={person ? initials(name) : undefined}
          cards={cards}
          palette={grid.palette}
          ambient={grid.ambient}
          loading={loading}
          empty={empty}
          status={status}
          onBack={goBack}
          onPressCard={grid.onPressCard}
          onLongPressCard={grid.onLongPressCard}
          onFocusCard={grid.onFocusCard}
        />
        {grid.sheet}
      </GridSettleProvider>
    </RedesignScreen>
  );
}
