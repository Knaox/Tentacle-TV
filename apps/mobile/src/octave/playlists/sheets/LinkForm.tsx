/** Octave mobile — un lien ou une liste à coller, et ce qu'Octave en comprend, sous le champ ; puis où en est son import. */
import { useTranslation } from "react-i18next";
import type { ImportUserInput } from "@tentacle-tv/core/generated/octave/ImportUserInput";
import type { ImportView } from "@tentacle-tv/core/generated/octave/ImportView";
import type { PastedImport } from "@tentacle-tv/core/generated/octave/PastedImport";
import type { TFunction } from "i18next";
import { Button, Field, Progress, Title, Txt } from "@/kit";
import { ImportReportView } from "./ImportReportView";
import { usePasted } from "./useLinkImport";

/** Ce qui est compris du collage, et si rien ne le lit. */
function saidOf(pasted: PastedImport, t: TFunction): { hint: string; unread: boolean } {
  if (pasted.kind === "text") return { hint: t("recognizedText", { count: pasted.lines }), unread: false };
  if (pasted.kind === "unknownUrl") return { hint: t("notRecognized"), unread: true };
  if (pasted.kind === "empty") return { hint: t("sources"), unread: false };
  if (pasted.readable) return { hint: t(pasted.album ? "recognizedAlbum" : "recognized", { source: t(`source.${pasted.source}`) }), unread: false };
  return { hint: t(pasted.source === "tentacle" ? "notRecognized" : "needsExtension"), unread: true };
}

/** Ce qui peut partir ; `null` : rien encore, ou un lien que personne ne lit. */
export const inputOf = (pasted: PastedImport): ImportUserInput | null => ((pasted.kind === "url" && pasted.readable) || pasted.kind === "text" ? pasted.input : null);

export function LinkForm({ text, onText, takesAbsent, onStart }: { text: string; onText: (text: string) => void; takesAbsent: boolean; onStart: (input: ImportUserInput) => void }) {
  const { t } = useTranslation("musicImport");
  const pasted = usePasted(text);
  const input = inputOf(pasted);
  const { hint, unread } = saidOf(pasted, t);
  return (
    <>
      <Txt tone="ink2">{t("intro")}</Txt>
      <Field multiline label={t("fieldLabel")} value={text} onChange={onText} autoCorrect={false} autoCapitalize="none" placeholder={t("placeholder")} help={hint} error={unread ? hint : null} />
      {/* Le bouton d'abord : le clavier levé, il reste visible. */}
      <Button kind="action" size="big" wide icon="link-regular" disabled={!input} onPress={() => { if (input) onStart(input); }}>{t("start")}</Button>
      <Txt kind="note" tone="ink3">{t(takesAbsent ? "withOutside" : "libraryOnly")}</Txt>
    </>
  );
}

/** Pendant, à la fin, ou ce qui l'arrête. */
export function LinkProgress({ view, onHide, onOpen, onRetry }: { view: ImportView; onHide: () => void; onOpen: (playlistId: string) => void; onRetry: () => void }) {
  const { t } = useTranslation("musicImport");
  const { phase, report } = view;
  if (phase === "done" && report) {
    return (
      <>
        <Title size="item">{t("doneTitle", { name: report.name })}</Title>
        <ImportReportView report={report} />
        <Button kind="action" size="big" wide onPress={() => onOpen(report.playlistId)}>{t("open")}</Button>
      </>
    );
  }
  if (phase === "failed" || phase === "done") {
    return (
      <>
        <Txt tone="bad" accessibilityRole="alert">{t(`failure.${view.failure ?? "network"}`)}</Txt>
        <Button kind="action" size="big" wide onPress={onRetry}>{t("retry")}</Button>
      </>
    );
  }
  return (
    <>
      <Txt kind="strong">{t(`step.${phase}`)}</Txt>
      {phase === "matching" && view.total > 0 ? <Txt kind="note" tone="ink3" num>{`${t("progress", { done: view.matched, total: view.total })} · ${t("foundSoFar", { count: view.found })}`}</Txt> : null}
      <Progress value={view.fraction} height={6} label={t("title")} />
      <Button wide onPress={onHide}>{t("hide")}</Button>
    </>
  );
}
