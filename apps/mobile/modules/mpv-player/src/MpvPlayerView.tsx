// Dérivé de Streamyfin — https://github.com/streamyfin/streamyfin
// (modules/mpv-player/src/MpvPlayerView.tsx, révision 4faddc5f du 2026-09-12),
// publié sous Mozilla Public License 2.0. Ce fichier reste couvert par la
// MPL-2.0 (https://mozilla.org/MPL/2.0/) ; adaptation Tentacle TV.
import { requireNativeView } from "expo";
import { forwardRef, useImperativeHandle, useRef, type ComponentType, type Ref } from "react";

import type { MpvPlayerNativeProps, MpvPlayerViewHandle } from "./MpvPlayer.types";
import { isMpvAvailable } from "./MpvPlayerModule";

/** iOS et Android exposent les mêmes noms ; Android n'a pas `startPictureInPicture`. */
type NativeViewRef = Partial<MpvPlayerViewHandle>;

type NativeViewComponent = ComponentType<MpvPlayerNativeProps & { ref?: Ref<NativeViewRef> }>;

// `requireNativeView` lance sans le module : on ne le demande que s'il existe.
const NativeView: NativeViewComponent | null = isMpvAvailable()
  ? (requireNativeView("MpvPlayer") as NativeViewComponent)
  : null;

/** La vue vidéo du lecteur avancé : la surface d'un film que le moteur Tentacle mène. */
export const MpvPlayerView = forwardRef<MpvPlayerViewHandle, MpvPlayerNativeProps>(
  function MpvPlayerView(props, ref) {
    const nativeRef = useRef<NativeViewRef | null>(null);

    useImperativeHandle(
      ref,
      () => ({
        startPictureInPicture: async () => {
          await nativeRef.current?.startPictureInPicture?.();
        },
        release: async () => {
          await nativeRef.current?.release?.();
        },
        debugSystem: async (step) => (await nativeRef.current?.debugSystem?.(step)) ?? "",
      }),
      [],
    );

    if (NativeView === null) return null;
    return <NativeView ref={nativeRef} {...props} />;
  },
);
