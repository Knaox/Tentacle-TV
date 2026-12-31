import { memo, useEffect } from "react";
import { View } from "react-native";
import { useTranslation } from "react-i18next";
import { ActionRow, NamedAction, RoundButton, ToggleButton, type ButtonKind } from "@/kit";
import type { KeepOffline } from "@/title/useKeepOffline";
import type { TitleStates } from "@tentacle-tv/core/generated/TitleStates";

const SIZE = 54;
/** Le quatrième rond était-il là, la dernière fois ? Tant qu'on ne sait pas, sa place l'attend : les trois autres ne se décalent pas. */
let fourth = true;
const HOLE = { width: SIZE } as const;

export interface TitleGesturesRowProps {
  /** Absent : pas encore su. Le rond attend, sans dire non. */
  states: TitleStates;
  /** Le moteur a tout dit : le quatrième rond a sa place, ou n'en a pas. */
  known: boolean;
  /** Hors ligne, faux : Ma liste et le favori vivent au serveur, l'appareil ne tient que « vu ». */
  canList?: boolean;
  onList: (on: boolean) => void;
  onFavorite: (on: boolean) => void;
  onWatched: (on: boolean) => void;
  /** `null` : cet appareil ne garde pas ce titre. Le quatrième rond ne se dessine pas. */
  keep: KeepOffline | null;
  /** Avant d'ouvrir le dialogue du hors ligne : la feuille se referme. */
  beforeKeep?: () => void;
  kind?: ButtonKind;
}

/** Ma liste, Favoris, Vu, Hors ligne : les quatre gestes ronds d'un titre, leur nom dessous. */
export const TitleGesturesRow = memo(function TitleGesturesRow({ states, known, canList = true, onList, onFavorite, onWatched, keep, beforeKeep, kind = "plain" }: TitleGesturesRowProps) {
  const { t } = useTranslation("titleMobile");
  const keeps = keep !== null;
  useEffect(() => { if (known) fourth = keeps; }, [known, keeps]);
  return (
    <ActionRow>
      {canList ? (
        <NamedAction name={t("list")}>
          <ToggleButton kind={kind} size={SIZE} icon="bookmark_simple" label={t("list")} on={states.watchlist ?? null} onChange={onList} />
        </NamedAction>
      ) : null}
      {canList ? (
        <NamedAction name={t("favorite")}>
          <ToggleButton kind={kind} size={SIZE} icon="heart" label={t("favorite")} on={states.favorite ?? null} onChange={onFavorite} />
        </NamedAction>
      ) : null}
      <NamedAction name={t("watched")}>
        <ToggleButton kind={kind} size={SIZE} icon="check_circle" label={t("watched")} on={states.played ?? null} onChange={onWatched} />
      </NamedAction>
      {keep ? (
        <NamedAction name={keep.label}>
          <RoundButton
            kind={kind} size={SIZE} label={keep.label} busy={keep.state === "active"} disabled={false}
            icon={keep.state === "kept" ? "check-bold" : "arrow_line_down-regular"}
            onPress={() => { beforeKeep?.(); keep.open(); }}
          />
        </NamedAction>
      ) : !known && fourth ? <NamedAction name=" "><View style={HOLE} /></NamedAction> : null}
    </ActionRow>
  );
});
