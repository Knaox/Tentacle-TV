/**
 * Poser, changer ou retirer un code : le même pavé qu'à « Qui regarde ? », un pas après l'autre. Le code ne se garde nulle
 * part ici : il part une fois, et le moteur dit s'il passe. En feuille, et dans le premier lancement.
 */
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { StyleSheet, View } from "react-native";
import { Button, Txt } from "@/kit";
import { haptic } from "@/utils/haptics";
import type { FamilyIntent } from "../askFamily";
import { PinDots } from "../who/PinDots";
import { PinKeys } from "../who/PinKeys";
import { useFamilyWords } from "./familyWords";
import { erase, startPin, typeDigit, type PinEntry, type PinOrder, type PinStep } from "./pinEntry";
import { useFamilyGesture } from "./useFamilyGesture";

export interface PinSetupProps {
  /** Il y en a déjà un. */
  hasPin: boolean;
  /** Le code d'un invité ; absent, le sien. */
  guest?: { userId: string; name: string };
  onDone: () => void;
  /** La flèche du pavé, au premier pas. */
  onBack: () => void;
}

type PinIntent = Extract<FamilyIntent, { type: "familySetOwnPin" | "familySetGuestPin" }>;

const STEP_KEY: Readonly<Record<PinStep, string>> = {
  current: "family:pin.currentLabel",
  next: "familyWeb:pin.label",
  again: "familyWeb:pin.confirmLabel",
};

export function PinSetup({ hasPin, guest, onDone, onBack }: PinSetupProps) {
  const { t } = useFamilyWords();
  // Un code d'invité se remplace sans l'ancien : c'est son gérant qui le pose.
  const needsCurrent = hasPin && !guest;
  const [entry, show] = useState(() => startPin(needsCurrent));
  // Deux touches dans la même image : la seconde part de la première, pas de l'affichage.
  const latest = useRef(entry);
  const setEntry = useCallback((next: PinEntry) => { latest.current = next; show(next); }, []);
  const [mismatch, setMismatch] = useState(false);
  const [refusals, setRefusals] = useState(0);
  const { run, pending, error, setError } = useFamilyGesture<PinIntent>({
    inside: true,
    done: (intent) => t(intent.next ? "familyWeb:pin.saved" : "familyWeb:pin.removed"),
    onDone,
  });
  const restart = useCallback((removing = false) => setEntry(startPin(needsCurrent, removing)), [needsCurrent, setEntry]);
  useEffect(() => { restart(); }, [restart]);

  const send = useCallback(async ({ current, next }: PinOrder) => {
    const result = await run(guest
      ? { domain: "family", type: "familySetGuestPin", userId: guest.userId, next }
      : { domain: "family", type: "familySetOwnPin", next, current });
    if (result.ok) return;
    setRefusals((n) => n + 1);
    restart();
  }, [run, guest, restart]);
  const digit = useCallback((pressed: string) => {
    if (pending) return;
    setError(null);
    const move = typeDigit(latest.current, pressed);
    setMismatch(move.mismatch === true);
    if (move.mismatch) {
      haptic("notice");
      setRefusals((n) => n + 1);
    }
    setEntry(move.entry);
    if (move.order) void send(move.order);
  }, [pending, send, setEntry, setError]);
  const rub = useCallback(() => setEntry(erase(latest.current)), [setEntry]);
  const back = useCallback(() => {
    setError(null);
    setMismatch(false);
    const { step, removing } = latest.current;
    if (!removing && step === startPin(needsCurrent).step) onBack();
    else restart();
  }, [needsCurrent, onBack, restart, setError]);
  const remove = () => {
    setError(null);
    if (guest) void send({ current: null, next: null });
    else restart(true);
  };

  const words = useMemo(() => ({
    back: t("profilePicker:pin.back"), erase: t("profilePicker:pin.erase"), digit: (said: string) => t("profilePicker:pin.digit", { digit: said }),
  }), [t]);
  const wrong = error ?? (mismatch ? t("familyWeb:pin.mismatch") : null);
  const said = wrong ?? (pending ? t("profilePicker:pin.checking") : entry.removing ? t("familyMobile:page.pinRemoving") : "");
  return (
    <View style={st.entry}>
      <Txt kind="strong" center>{t(STEP_KEY[entry.step])}</Txt>
      <PinDots count={entry.digits.length} refusals={refusals} label={t("profilePicker:pin.progress", { count: entry.digits.length })} />
      <Txt kind="note" center tone={wrong ? "bad" : "ink3"} accessibilityLiveRegion="polite" style={st.said}>{said}</Txt>
      <PinKeys size={58} gap={10} disabled={pending} onDigit={digit} onErase={rub} onBack={back} words={words} />
      {hasPin && !entry.removing ? <Button kind="quiet" wide disabled={pending} onPress={remove}>{t("familyWeb:myPin.remove")}</Button> : null}
    </View>
  );
}

const st = StyleSheet.create({
  entry: { gap: 16 },
  said: { minHeight: 20 },
});
