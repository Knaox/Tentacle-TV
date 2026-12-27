/** LANGUES AUDIO ET SOUS-TITRES, choisies d'office pour chaque bibliothèque. Hors ligne, la page s'ouvre sur ce que l'appareil en a gardé, et le compte suit au retour. */
import { useCallback, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreGesture, useCoreQuery } from "@tentacle-tv/api-client";
import type { LibraryPreference } from "@tentacle-tv/core/generated/LibraryPreference";
import { Bone, Button, EmptyLine, Message, Panel, Row, Txt } from "@/kit";
import { MePage } from "../parts/Page";
import { useRefused } from "../parts/useRefused";
import { summarizeLibraryPref } from "./choices";
import { LibrarySheet } from "./LibrarySheet";

const READ = { domain: "accounts", type: "libraryPrefs" } as const;

export function LanguagesScreen() {
  const { t } = useTranslation(["preferences", "settingsMobile"]);
  const prefs = useCoreQuery(READ);
  const [open, setOpen] = useState<string | null>(null);
  const { run } = useCoreGesture({
    ask: (pref: LibraryPreference) => ({ domain: "accounts", type: "libraryPrefSet", ...pref }),
    show: (pref, cache) => cache.patch(READ, (view) => ({ ...view, preferences: [...view.preferences.filter((one) => one.libraryId !== pref.libraryId), pref] })),
    refused: useRefused(),
  });
  const save = useCallback((pref: LibraryPreference) => void run(pref), [run]);
  const view = prefs.data;
  const of = (id: string) => view?.preferences.find((pref) => pref.libraryId === id) ?? null;
  const shown = view?.libraries.find((library) => library.id === open) ?? null;
  return (
    <MePage title={t("settingsMobile:playback.mediaLanguages")} lead={t("settingsMobile:me.languagesLead")} from={t("settingsMobile:sections.playback")}>
      {prefs.status === "refused" ? (
        <Message art="sad" title={t("settingsMobile:me.languagesSilent")} text={t("settingsMobile:me.homeSilentText")}>
          <Button kind="action" wide icon="arrow_clockwise-bold" onPress={() => void prefs.reload()}>{t("settingsMobile:me.again")}</Button>
        </Message>
      ) : !view ? <Panel loose style={st.waiting}>{[0, 1, 2].map((i) => <Bone key={i} height={34} rank={i} />)}</Panel> : (
        <>
          <Panel>
            {view.libraries.length === 0 ? <EmptyLine title={t("offlineNoCacheHint")} /> : null}
            {view.libraries.map((library) => (
              <Row key={library.id} title={library.name} note={summarizeLibraryPref(of(library.id), t as (key: string) => string) ?? t("default")} onPress={() => setOpen(library.id)} />
            ))}
          </Panel>
          {view.offline || view.pending > 0 ? <View style={st.note}><Txt kind="note" tone="ink3">{t("settingsMobile:me.keptHere")}</Txt></View> : null}
        </>
      )}
      <LibrarySheet library={shown} pref={shown ? of(shown.id) : null} onClose={() => setOpen(null)} onChange={save} />
    </MePage>
  );
}

const st = StyleSheet.create({ waiting: { gap: 18 }, note: { marginTop: 10, marginHorizontal: 2 } });
