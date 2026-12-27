import { useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { LibraryPreference } from "@tentacle-tv/core/generated/LibraryPreference";
import type { TrackLibrary } from "@tentacle-tv/core/generated/TrackLibrary";
import { Chips, Title, Txt } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { PREF_AUDIO_EXTRA, PREF_LANGUAGES, PREF_SUBTITLE_MODES, type PrefChoice } from "./choices";

/** Aucune langue : le fichier décide (audio), ou pas de sous-titres. */
const AUDIO = [{ code: "", labelKey: "default" }, ...PREF_AUDIO_EXTRA, ...PREF_LANGUAGES];
const SUBTITLES = [{ code: "", labelKey: "none" }, ...PREF_LANGUAGES];

interface LibrarySheetProps {
  library: TrackLibrary | null;
  pref: LibraryPreference | null;
  onClose: () => void;
  /** Chaque choix part aussitôt : pas de bouton « Enregistrer » à chercher. */
  onChange: (pref: LibraryPreference) => void;
}

/** Les langues d'une bibliothèque : toutes en vue, d'un appui. */
export function LibrarySheet({ library, pref, onClose, onChange }: LibrarySheetProps) {
  const { t } = useTranslation("preferences");
  // Ce qu'on réglait reste écrit pendant que la feuille s'en va.
  const [held, setHeld] = useState(library);
  useEffect(() => { if (library) setHeld(library); }, [library]);
  if (!held) return null;
  const now: LibraryPreference = pref ?? { libraryId: held.id, audioLang: null, subtitleLang: null, subtitleMode: "none" };
  const set = (part: Partial<LibraryPreference>) => onChange({ ...now, ...part });
  return (
    <Sheet visible={library !== null} onClose={onClose} label={held.name}>
      <SheetScroll>
        <Title size="card">{held.name}</Title>
        <Choices title={t("audio")} items={AUDIO} value={now.audioLang ?? ""} onChange={(code) => set({ audioLang: code || null })} />
        <Choices title={t("subtitles")} items={SUBTITLES} value={now.subtitleLang ?? ""} onChange={(code) => set({ subtitleLang: code || null })} />
        <Choices title={t("subtitleMode")} items={PREF_SUBTITLE_MODES} value={now.subtitleMode} onChange={(subtitleMode) => set({ subtitleMode })} />
      </SheetScroll>
    </Sheet>
  );
}

function Choices({ title, items, value, onChange }: { title: string; items: readonly PrefChoice[]; value: string; onChange: (code: string) => void }) {
  const { t } = useTranslation("preferences");
  return (
    <View style={st.group}>
      <Txt kind="caption" tone="ink3" accessibilityRole="header">{title}</Txt>
      <Chips wrap label={title} options={items.map((one) => ({ key: one.code, label: t(one.labelKey as "default") }))} value={value} onChange={onChange} />
    </View>
  );
}

const st = StyleSheet.create({ group: { marginTop: 20, gap: 10 } });
