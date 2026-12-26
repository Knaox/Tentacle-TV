/**
 * Les pixels d'une image, pour que le moteur en tire ses couleurs (`appearance.learn`).
 *
 * ```ts
 * const image = await Image.loadAsync({ uri, headers }, { maxWidth: 192, maxHeight: 192 }); // expo-image
 * const pixels = await readPixels(image);
 * await ask(door, { domain: "appearance", type: "learn", url: uri, pixels, width: PIXELS_SIDE, height: PIXELS_SIDE });
 * ```
 * L'image passe par `expo-image` : son cache, ses formats, et le jeton de la requête s'il en faut un. Si
 * `loadAsync` échoue, dire au moteur `pixels: ""` : il passe à l'image suivante du titre.
 */
import { requireOptionalNativeModule } from "expo";

interface TentaclePixelsNative {
  readPixels(image: object, side: number): Promise<string>;
}

/** Le côté où le moteur lit une image : à cette taille, il ne la réduit pas lui-même. */
export const PIXELS_SIDE = 64;

let native: TentaclePixelsNative | null | undefined;

/**
 * RGBA droits, `side` au carré (256 au plus ; `PIXELS_SIDE` d'office), en base64, l'image entière étirée ; `""` si elle ne se lit pas, ou si ce
 * binaire a été construit avant cette fonction. `image` : ce que rend `Image.loadAsync`.
 */
export async function readPixels(image: object, side = PIXELS_SIDE): Promise<string> {
  native ??= requireOptionalNativeModule<TentaclePixelsNative>("TentaclePixels");
  try {
    return (await native?.readPixels(image, side)) ?? "";
  } catch {
    return "";
  }
}
