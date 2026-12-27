import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useIsFocused } from "@react-navigation/native";

const MINUTE = 60_000;
const thisMinute = () => Math.floor(Date.now() / MINUTE) * MINUTE;

/**
 * L'heure où finirait ce qu'on lance maintenant : « 2 h 55 ». Elle avance à chaque minute, et seulement tant qu'on regarde
 * la page. `null` : pas de fin à dire.
 */
export function useEndTime(minutes: number | null): string {
  const { t } = useTranslation();
  const focused = useIsFocused();
  const [now, setNow] = useState(thisMinute);
  const wanted = minutes !== null;
  useEffect(() => {
    if (!focused || !wanted) return undefined;
    setNow(thisMinute());
    let timer: ReturnType<typeof setTimeout>;
    const wait = () => { timer = setTimeout(() => { setNow(thisMinute()); wait(); }, MINUTE - (Date.now() % MINUTE) + 50); };
    wait();
    return () => clearTimeout(timer);
  }, [focused, wanted]);
  if (minutes === null) return "";
  const end = new Date(now + minutes * MINUTE);
  return t("mueDiscover:hours", { hours: end.getHours(), minutes: String(end.getMinutes()).padStart(2, "0") });
}
