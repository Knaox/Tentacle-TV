/** Les feuilles de l'app, la dernière ouverte devant. Rien n'est monté quand aucune n'est là. */
import { useEffect, useState } from "react";
import { Keyboard, useWindowDimensions, type KeyboardEvent } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { SkinProvider, useKitSize } from "../../theme";
import { useSheets } from "./sheetStore";
import { SheetView } from "./SheetView";
import type { SheetRoom } from "./sheetGeometry";

export function SheetHost() {
  const sheets = useSheets();
  if (sheets.length === 0) return null;
  return <Sheets />;
}

function Sheets() {
  const sheets = useSheets();
  const { pad } = useKitSize();
  const room = useSheetRoom();
  return (
    <>
      {sheets.map((sheet) => (
        <SkinProvider key={sheet.id} face={sheet.face} mode={sheet.mode}>
          <SheetView sheet={sheet} pad={pad} room={room} />
        </SkinProvider>
      ))}
    </>
  );
}

function useSheetRoom(): SheetRoom {
  const { width, height } = useWindowDimensions();
  const safe = useSafeAreaInsets();
  const [keyboard, setKeyboard] = useState(0);
  useEffect(() => {
    const show = (e: KeyboardEvent) => setKeyboard(e.endCoordinates.height);
    const hide = () => setKeyboard(0);
    const subs = [
      Keyboard.addListener("keyboardWillShow", show), Keyboard.addListener("keyboardDidShow", show),
      Keyboard.addListener("keyboardWillHide", hide), Keyboard.addListener("keyboardDidHide", hide),
    ];
    return () => subs.forEach((sub) => sub.remove());
  }, []);
  return { width, height, safeTop: safe.top, safeBottom: safe.bottom, safeRight: safe.right, keyboard };
}
