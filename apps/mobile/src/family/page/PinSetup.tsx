/**
 * Poser, changer ou retirer un code : le même pavé qu'à « Qui regarde ? », un pas après l'autre. Le moteur tient ce qui se tape
 * (`core/…/family/pin_setup.rs`) et l'envoie une fois ; ici, la touche et le dessin. En feuille, et dans le premier lancement.
 */
import { useCallback, useEffect, useMemo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useCoreEvent } from "@tentacle-tv/api-client";
import type { PinSetupKey } from "@tentacle-tv/core/generated/PinSetupKey";
import type { PinSetupView } from "@tentacle-tv/core/generated/PinSetupView";
import { Button, Txt } from "@/kit";
import { toast } from "@/kit/shell";
import { haptic } from "@/utils/haptics";
import { useSay } from "@/utils/said";
import { askFamily } from "../askFamily";
import { PinDots } from "../who/PinDots";
import { PinKeys } from "../who/PinKeys";
import { useFamilyWords } from "./familyWords";

export interface PinSetupProps {
  /** Il y en a déjà un. */
  hasPin: boolean;
  /** Le code d'un invité ; absent, le sien. */
  guest?: { userId: string; name: string };
  onDone: () => void;
  /** La flèche du pavé, au premier pas. */
  onBack: () => void;
}

/** Le temps que le moteur ouvre le pavé : celui d'un premier code. */
const EMPTY: PinSetupView = { label: "", count: 0, refusals: 0, removing: false, sending: false, mismatch: false };

export function PinSetup({ hasPin, guest, onDone, onBack }: PinSetupProps) {
  const { t, refusal } = useFamilyWords();
  const { say } = useSay();
  const [view, setView] = useState(EMPTY);
  const [error, setError] = useState<string | null>(null);
  const guestId = guest?.userId ?? null;
  useCoreEvent("family", "pinSetup", (event) => setView(event.view));
  useEffect(() => {
    void askFamily({ domain: "family", type: "familyPinOpen", hasPin, guest: guestId }).then((opened) => { if (opened.ok) setView(opened.data); });
    return () => void askFamily({ domain: "family", type: "familyPinClose" });
  }, [hasPin, guestId]);

  const press = useCallback(async (key: PinSetupKey) => {
    setError(null);
    const answer = await askFamily({ domain: "family", type: "familyPinPress", key });
    if (!answer.ok) return setError(t("familyWeb:errors.generic"));
    const { view: next, leave, done, refused } = answer.data;
    setView(next);
    if (next.mismatch) haptic("notice");
    if (refused !== null) {
      haptic("notice");
      setError(await refusal(refused));
    }
    if (done !== null) {
      haptic("success");
      toast({ text: say(done) });
      onDone();
    }
    if (leave) onBack();
  }, [t, refusal, say, onDone, onBack]);
  const digit = useCallback((digit: string) => void press({ kind: "digit", digit }), [press]);
  const rub = useCallback(() => void press({ kind: "erase" }), [press]);
  const back = useCallback(() => void press({ kind: "back" }), [press]);

  const words = useMemo(() => ({
    back: t("profilePicker:pin.back"), erase: t("profilePicker:pin.erase"), digit: (said: string) => t("profilePicker:pin.digit", { digit: said }),
  }), [t]);
  const wrong = error ?? (view.mismatch ? t("familyWeb:pin.mismatch") : null);
  const said = wrong ?? (view.sending ? t("profilePicker:pin.checking") : view.removing ? t("familyMobile:page.pinRemoving") : "");
  return (
    <View style={st.entry}>
      <Txt kind="strong" center>{say(view.label) || " "}</Txt>
      <PinDots count={view.count} refusals={view.refusals} label={t("profilePicker:pin.progress", { count: view.count })} />
      <Txt kind="note" center tone={wrong ? "bad" : "ink3"} accessibilityLiveRegion="polite" style={st.said}>{said}</Txt>
      <PinKeys size={58} gap={10} disabled={view.sending} onDigit={digit} onErase={rub} onBack={back} words={words} />
      {hasPin && !view.removing ? <Button kind="quiet" wide disabled={view.sending} onPress={() => void press({ kind: "remove" })}>{t("familyWeb:myPin.remove")}</Button> : null}
    </View>
  );
}

const st = StyleSheet.create({
  entry: { gap: 16 },
  said: { minHeight: 20 },
});
