/** Octave mobile — ce que la recherche propose pendant la frappe : ce qu'on a déjà cherché, un artiste, un titre, un album. */
import { memo } from "react";
import { View } from "react-native";
import { useTranslation } from "react-i18next";
import type { OctaveSuggestion } from "@tentacle-tv/shared/octave";
import type { IconName } from "@/kit";
import { SearchLine } from "./SearchLine";

const ICONS: Record<OctaveSuggestion["kind"], IconName> = { recent: "clock_counter_clockwise-regular", artist: "user-regular", track: "music_note-regular", album: "vinyl_record-regular" };

interface SuggestionListProps {
  suggestions: readonly OctaveSuggestion[];
  onPick: (text: string) => void;
  onFill: (text: string) => void;
  onForget: (text: string) => void;
}

export const SuggestionList = memo(function SuggestionList({ suggestions, onPick, onFill, onForget }: SuggestionListProps) {
  const { t } = useTranslation("music");
  return (
    <View accessibilityLabel={t("search.suggestions")}>
      {suggestions.map(({ id, kind, text, title, subtitle, unplayable }) => (
        // Un titre que l'extension sait illisible : dit en mots ; le choisir cherche quand même.
        <SearchLine
          key={id} icon={ICONS[kind]} title={title} note={[subtitle, unplayable ? t("unplayableTrack.badge") : null].filter(Boolean).join(" · ")} faded={!!unplayable} onPress={() => onPick(text)}
          side={kind === "recent" ? { icon: "x-bold", label: t("search.forget", { query: text }), onPress: () => onForget(text) } : { icon: "arrow_square_up_left-regular", label: text, onPress: () => onFill(text) }}
        />
      ))}
    </View>
  );
});
