import { Children, isValidElement, memo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { STAGE_SIZE } from "../../background/SoftGradient";
import { Rise } from "../shared/Rise";
import { PORTRAIT_WIDTH, PortraitFrame, type StageRect } from "./PortraitFrame";
import { ProfilePortrait, type PortraitSubject } from "./ProfilePortrait";

/**
 * LA MISE EN PAGE À DEUX COLONNES des profils, du code PIN et de la famille :
 * une liste à gauche, un portrait plein cadre à droite, fondu dans la page par
 * sa gauche. Le portrait suit ce que le focus désigne (`subject`).
 *
 * Aucune croix : Retour recule. Rien de focalisable ici. Les morceaux de la
 * colonne montent l'un après l'autre à l'arrivée (`Rise`).
 */

/** Où commence le texte d'une page sans barre, et la largeur de sa colonne. */
export const DUO_LEFT = 140;
export const DUO_WIDTH = 840;

const keyOf = (subject: PortraitSubject | null) =>
  subject ? [subject.id, subject.uri ?? subject.name, subject.color ?? ""].join("|") : "";

const paint = (subject: PortraitSubject | null) =>
  subject ? <ProfilePortrait subject={subject} width={PORTRAIT_WIDTH} height={STAGE_SIZE.height} /> : null;

export const DuoStage = memo(function DuoStage({ subject, top = 0, centered = false, width = DUO_WIDTH, from, children }: {
  subject: PortraitSubject | null;
  /** Où commence la colonne, du haut de l'écran. */
  top?: number;
  /** La colonne centrée dans la hauteur. */
  centered?: boolean;
  /** La largeur de la colonne de gauche. */
  width?: number;
  /** D'où vient le portrait, quand il vient de quelque part. */
  from?: StageRect;
  children: ReactNode;
}) {
  return (
    <View style={StyleSheet.absoluteFill} pointerEvents="box-none">
      <PortraitFrame layerKey={keyOf(subject)} item={subject} render={paint} from={from} />
      <View pointerEvents="box-none" style={[styles.column, { width, paddingTop: top }, centered ? styles.centered : null]}>
        {Children.toArray(children).map((child, rank) => (
          <Rise key={isValidElement(child) ? child.key : rank} rank={rank} first={from ? FLOWN_IN_MS : undefined}>{child}</Rise>
        ))}
      </View>
    </View>
  );
});

/** Le portrait d'abord, quand il traverse l'écran ; le texte ensuite. */
const FLOWN_IN_MS = 190;

const styles = StyleSheet.create({
  column: { position: "absolute", left: DUO_LEFT, top: 0, bottom: 0 },
  centered: { justifyContent: "center" },
});
