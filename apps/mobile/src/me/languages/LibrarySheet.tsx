import { useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { LibraryPrefChoice } from "@tentacle-tv/core/generated/LibraryPrefChoice";
import type { LibraryPrefChoices } from "@tentacle-tv/core/generated/LibraryPrefChoices";
import type { LibraryPreference } from "@tentacle-tv/core/generated/LibraryPreference";
import type { TrackLibrary } from "@tentacle-tv/core/generated/TrackLibrary";
import { Chips, Title, Txt } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { useSay } from "@/utils/said";

interface LibrarySheetProps {
  library: TrackLibrary | null;
  pref: LibraryPreference | null;
  choices: LibraryPrefChoices | undefined;
  onClose: () => void;
  /** Chaque choix part aussitôt : pas de bouton « Enregistrer » à chercher. */
  onChange: (pref: LibraryPreference) => void;
}

/** Les langues d'une bibliothèque : toutes en vue, d'un appui. */
export function LibrarySheet({ library, pref, choices, onClose, onChange }: LibrarySheetProps) {
  const { t } = useTranslation("preferences");
  // Ce qu'on réglait reste écrit pendant que la feuille s'en va.
  const [held, setHeld] = useState(library);
  useEffect(() => { if (library) setHeld(library); }, [library]);
  if (!held || !choices) return null;
  const now: LibraryPreference = pref ?? { libraryId: held.id, audioLang: null, subtitleLang: null, subtitleMode: "none" };
  const set = (part: Partial<LibraryPreference>) => onChange({ ...now, ...part });
  return (
    <Sheet visible={library !== null} onClose={onClose} label={held.name}>
      <SheetScroll>
        <Title size="card">{held.name}</Title>
        <Choices title={t("audio")} items={choices.audio} value={now.audioLang ?? ""} onChange={(code) => set({ audioLang: code || null })} />
        <Choices title={t("subtitles")} items={choices.subtitles} value={now.subtitleLang ?? ""} onChange={(code) => set({ subtitleLang: code || null })} />
        <Choices title={t("subtitleMode")} items={choices.modes} value={now.subtitleMode} onChange={(subtitleMode) => set({ subtitleMode })} />
      </SheetScroll>
    </Sheet>
  );
}

function Choices({ title, items, value, onChange }: { title: string; items: readonly LibraryPrefChoice[]; value: string; onChange: (code: string) => void }) {
  const { say } = useSay();
  return (
    <View style={st.group}>
      <Txt kind="caption" tone="ink3" accessibilityRole="header">{title}</Txt>
      <Chips wrap label={title} options={items.map((one) => ({ key: one.code, label: say(one.label) }))} value={value} onChange={onChange} />
    </View>
  );
}

const st = StyleSheet.create({ group: { marginTop: 20, gap: 10 } });
