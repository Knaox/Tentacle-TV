/** Un geste qui coûte se confirme en disant ce qu'il coûte ; le plus lourd exige en plus une case cochée. */
import { useCallback, useState, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Button, Title, Txt } from "@/kit";
import { Sheet, SheetBody } from "@/kit/shell";
import { haptic } from "@/utils/haptics";
import { CheckRow } from "../CheckRow";

export interface Confirmation {
  title: string;
  text: string;
  action: string;
  /** Une phrase à cocher avant de pouvoir le faire. */
  understood?: string;
  run: () => Promise<{ ok: boolean }>;
}

export function useConfirm(): { ask: (what: Confirmation) => void; sheet: ReactNode } {
  const { t } = useTranslation("familyWeb");
  // Ce qui se confirmait reste écrit pendant que la feuille s'en va.
  const [what, setWhat] = useState<Confirmation | null>(null);
  const [open, setOpen] = useState(false);
  const [checked, setChecked] = useState(false);
  const [busy, setBusy] = useState(false);
  const ask = useCallback((next: Confirmation) => {
    setWhat(next);
    setChecked(false);
    setOpen(true);
  }, []);
  const go = useCallback(async () => {
    if (!what) return;
    haptic("destructive");
    setBusy(true);
    await what.run();
    setBusy(false);
    setOpen(false);
  }, [what]);
  const sheet = (
    <Sheet visible={open} onClose={() => setOpen(false)} label={what?.title}>
      <SheetBody>
        <Title size="card">{what?.title ?? ""}</Title>
        <Txt tone="ink2" style={st.text}>{what?.text}</Txt>
        {what?.understood ? <CheckRow label={what.understood} checked={checked} onToggle={() => setChecked((now) => !now)} style={st.check} /> : null}
        <View style={st.actions}>
          <Button wide busy={busy} disabled={what?.understood !== undefined && !checked} onPress={() => void go()} testID="confirm">{what?.action ?? ""}</Button>
          <Button kind="quiet" wide onPress={() => setOpen(false)}>{t("cancel")}</Button>
        </View>
      </SheetBody>
    </Sheet>
  );
  return { ask, sheet };
}

const st = StyleSheet.create({
  text: { marginTop: 10, marginBottom: 14 },
  check: { paddingVertical: 8 },
  actions: { marginTop: 10, gap: 8 },
});
