/**
 * `<Origin>` entoure l'IMAGE d'une carte (pas la carte) : le doigt posé dessus la désigne, et l'écran qui
 * s'ouvre part d'elle, puis y retourne. Une simple vue : aucune valeur partagée ni style animé par carte,
 * une rangée en monte des dizaines.
 */
import { useContext, useEffect, useRef, useState, type ReactNode } from "react";
import { View, type StyleProp, type ViewStyle } from "react-native";
import { NavigationRouteContext } from "@react-navigation/native";
import { origins, type OriginHandle, type OriginImage } from "./originRegistry";
import type { Rect } from "./zoomGeometry";

export interface OriginProps {
  /** Ce qu'on montre : `media:<id>`, `person:<id>`, `album:<id>`, `playlist:<id>`. Absent : seul l'appui la désigne. */
  id?: string | null;
  /** L'adresse de l'image, celle de la carte (déjà en mémoire : elle s'affiche sans attendre). */
  image?: OriginImage | null;
  /** L'arrondi de l'image. */
  radius?: number;
  style?: StyleProp<ViewStyle>;
  children: ReactNode;
}

function measureView(view: View | null): Rect | null {
  let rect: Rect | null = null;
  // Fabric répond tout de suite, depuis l'arbre de mise en page : transformations et défilement compris.
  view?.measureInWindow((x, y, w, h) => { rect = { x, y, w, h }; });
  return rect;
}

/** Le kit dit une image embarquée par son numéro, écrit : il redevient un numéro. */
const sourceOf = (image: OriginImage | null): OriginImage | null => (
  typeof image === "string" && /^#\d+$/.test(image) ? Number(image.slice(1)) : image
);

export function Origin({ id = null, image = null, radius = 12, style, children }: OriginProps) {
  const view = useRef<View>(null);
  const [uid] = useState(() => origins.claimUid());
  const [hidden, setHidden] = useState(false);
  const scope = useContext(NavigationRouteContext)?.key ?? null;

  useEffect(() => {
    const handle: OriginHandle = { uid, id, scope, image: sourceOf(image), radius, measure: () => measureView(view.current), setHidden };
    return origins.add(handle);
  }, [uid, id, scope, image, radius]);

  return (
    <View
      ref={view}
      collapsable={false}
      onTouchStart={() => origins.touch(uid, Date.now())}
      style={hidden ? [style, HIDDEN] : style}
    >
      {children}
    </View>
  );
}

const HIDDEN = { opacity: 0 } as const;
