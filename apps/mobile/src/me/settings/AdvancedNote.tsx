import { useState } from "react";
import { useTranslation } from "react-i18next";
import { DESKTOP_ONLY_SETTINGS } from "@tentacle-tv/shared";
import { Panel, Row, Title, Txt } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";

/** Ce qui est trop fin pour un téléphone se règle sur l'ordinateur, dans le compte, et vaut donc ici aussitôt. La feuille dit quoi. */
export function AdvancedNote() {
  const { t } = useTranslation("settingsMobile");
  const [open, setOpen] = useState(false);
  return (
    <>
      <Panel style={{ marginTop: 14 }}><Row title={t("advanced.row")} note={t("advanced.rowHint")} onPress={() => setOpen(true)} /></Panel>
      <Sheet visible={open} onClose={() => setOpen(false)} label={t("advanced.title")}>
        <SheetScroll>
          <Title size="card">{t("advanced.title")}</Title>
          <Txt tone="ink2" style={{ marginTop: 10, marginBottom: 14 }}>{t("advanced.intro")}</Txt>
          {DESKTOP_ONLY_SETTINGS.map((ref) => <Row key={ref.key} title={t(ref.key as "advanced.row", { ns: ref.ns as "settingsMobile" })} />)}
        </SheetScroll>
      </Sheet>
    </>
  );
}
