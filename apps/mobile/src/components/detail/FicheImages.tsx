import { memo, useCallback, useEffect, useState } from "react";
import { FlatList, Modal, StyleSheet, View, useWindowDimensions, type NativeScrollEvent, type NativeSyntheticEvent } from "react-native";
import { Image } from "expo-image";
import { useSharedValue } from "react-native-reanimated";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useTranslation } from "react-i18next";
import type { LibraryFicheImage } from "@tentacle-tv/core/generated/LibraryFicheImage";
import { GRAPHITE, Pips, RoundButton, SkinProvider, Txt } from "@/kit";

const KINDS: Record<string, "imageKindBackdrop" | "imageKindPoster" | "imageKindStill"> = { backdrop: "imageKindBackdrop", poster: "imageKindPoster", still: "imageKindStill" };

interface FicheImagesProps {
  title: string;
  images: readonly LibraryFicheImage[];
  /** `false` : fermée. */
  open: boolean;
  onClose: () => void;
}

/** LES IMAGES d'un titre, en entier, sur du noir : décors, affiche, image d'un épisode. On passe de l'une à l'autre au doigt. */
export const FicheImages = memo(function FicheImages({ title, images, open, onClose }: FicheImagesProps) {
  const { t } = useTranslation(["media", "titleMobile"]);
  const insets = useSafeAreaInsets();
  const { width, height } = useWindowDimensions();
  const [at, setAt] = useState(0);
  const place = useSharedValue(0);
  useEffect(() => { if (open) { setAt(0); place.value = 0; } }, [open, place]);
  const settle = useCallback((event: NativeSyntheticEvent<NativeScrollEvent>) => setAt(Math.round(event.nativeEvent.contentOffset.x / Math.max(1, width))), [width]);
  const kind = KINDS[images[at]?.kind ?? ""];
  return (
    <Modal visible={open && images.length > 0} transparent animationType="fade" statusBarTranslucent supportedOrientations={["portrait", "landscape"]} onRequestClose={onClose}>
      <SkinProvider face={GRAPHITE} mode="dark">
        <View style={st.root} accessibilityViewIsModal accessibilityLabel={t("imageViewerTitle", { title })}>
          <FlatList
            data={images} keyExtractor={(image) => image.url} horizontal pagingEnabled showsHorizontalScrollIndicator={false}
            onScroll={(event) => { place.value = event.nativeEvent.contentOffset.x / Math.max(1, width); }} scrollEventThrottle={16} onMomentumScrollEnd={settle}
            getItemLayout={(_, index) => ({ length: width, offset: width * index, index })} initialNumToRender={1} windowSize={3}
            renderItem={({ item }) => (
              <View style={{ width, height, paddingTop: insets.top + 64, paddingBottom: insets.bottom + 44, paddingHorizontal: 12 }}>
                <Image source={item.url} placeholder={item.thumbUrl} style={st.image} contentFit="contain" placeholderContentFit="contain" transition={180} accessibilityLabel={title} />
              </View>
            )}
          />
          <View pointerEvents="box-none" style={[st.head, { top: insets.top + 8 }]}>
            <View style={st.words}>
              <Txt kind="strong" lines={1}>{title}</Txt>
              <Txt kind="note" tone="ink2">{[kind ? t(kind) : null, images.length > 1 ? t("imageViewerCounter", { index: at + 1, count: images.length }) : null].filter(Boolean).join(", ")}</Txt>
            </View>
            <RoundButton kind="plain" size={42} icon="x-bold" label={t("imageViewerClose")} onPress={onClose} />
          </View>
          {images.length > 1 && images.length < 13 ? <View pointerEvents="none" style={[st.pips, { bottom: insets.bottom + 18 }]}><Pips count={images.length} place={place} /></View> : null}
        </View>
      </SkinProvider>
    </Modal>
  );
});

const st = StyleSheet.create({
  root: { flex: 1, backgroundColor: "rgba(0, 0, 0, 0.94)" },
  image: { flex: 1, borderRadius: 12 },
  head: { position: "absolute", left: 20, right: 16, flexDirection: "row", alignItems: "center", gap: 12 },
  words: { flex: 1, minWidth: 0 },
  pips: { position: "absolute", left: 0, right: 0, alignItems: "center" },
});
