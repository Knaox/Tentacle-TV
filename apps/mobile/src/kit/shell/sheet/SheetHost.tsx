/** Les feuilles de l'app, la dernière ouverte devant. Rien n'est monté quand aucune n'est là. */
import { Fragment, useEffect, useState } from "react";
import { useSafeAreaFrame, useSafeAreaInsets } from "react-native-safe-area-context";
import { useKitSize } from "../../theme";
import { useSheets } from "./sheetStore";
import { onKeyboard } from "../keyboard";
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
        <Fragment key={sheet.id}>{sheet.skin(<SheetView sheet={sheet} pad={pad} room={room} />)}</Fragment>
      ))}
    </>
  );
}

function useSheetRoom(): SheetRoom {
  // Tout le verre, où la feuille se pose : la hauteur de la fenêtre, sur Android, oublie la barre d'état.
  const { width, height } = useSafeAreaFrame();
  const safe = useSafeAreaInsets();
  const [keyboard, setKeyboard] = useState(0);
  useEffect(() => onKeyboard(safe.bottom, setKeyboard), [safe.bottom]);
  return { width, height, safeTop: safe.top, safeBottom: safe.bottom, safeRight: safe.right, keyboard };
}
