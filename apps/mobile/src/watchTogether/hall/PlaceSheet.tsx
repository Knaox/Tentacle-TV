import { memo, useRef, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { WtPlace } from "@tentacle-tv/core/generated/WtPlace";
import { Button, Face, Title, Txt } from "@/kit";
import { Sheet, SheetBody } from "@/kit/shell";
import { doInRoom } from "../session/roomDoor";
import { placeWords } from "./Seat";

/** Un membre, pour l'hôte : ce qu'il fait, et de quoi lui rendre sa place. */
export const PlaceSheet = memo(function PlaceSheet({ place, onClose }: { place: WtPlace | null; onClose: () => void }) {
  const { t } = useTranslation("watchTogether");
  const [busy, setBusy] = useState(false);
  // Elle garde son nom pendant qu'elle s'en va.
  const last = useRef(place);
  if (place) last.current = place;
  const shown = place ?? last.current;
  const kick = async () => {
    if (!shown) return;
    setBusy(true);
    await doInRoom({ type: "sessionKick", userId: shown.userId });
    setBusy(false);
    onClose();
  };
  return (
    <Sheet visible={place !== null} onClose={onClose} label={shown?.name}>
      <SheetBody>
        {shown ? (
          <>
            <View style={st.head}>
              <Face picture={shown.face.photo} name={shown.name} size={58} />
              <View style={st.words}><Title size="section" lines={2}>{shown.name}</Title><Txt kind="note" tone="ink2">{placeWords(shown, t)}</Txt></View>
            </View>
            <Button wide icon="user_minus-regular" busy={busy} onPress={() => void kick()} testID={`wt-kick-${shown.userId}`}>{t("kick")}</Button>
          </>
        ) : null}
      </SheetBody>
    </Sheet>
  );
});

const st = StyleSheet.create({
  head: { flexDirection: "row", alignItems: "center", gap: 16, marginBottom: 20 },
  words: { flex: 1, gap: 4 },
});
