/**
 * LE KIT : les pièces de toute l'app mobile. Un écran n'importe que d'ici (`@/kit`), et des gestes de `kit/motion`,
 * `kit/navigation` et `kit/shell`. Chaque pièce se voit dans la galerie (`/dev/kit`).
 */
export * from "./theme";
export { Icon, type IconName, type IconProps } from "./icons/Icon";
export { Txt, type TxtProps } from "./text/Txt";
export { GiantTitle, Title } from "./text/Title";
export { FilmTitle, Meta, type FilmTitleProps } from "./text/FilmTitle";
export { frenchSpaces } from "./text/frenchSpaces";
export { TYPE, FAMILY, type TextKind } from "./text/type";
export { CountBadge, Dot, PictureTag, SeenMark, STAR, Star, Tag, type TagTone } from "./components/Badge";
export { Button, ButtonRow, type ButtonKind, type ButtonProps, type ButtonSize } from "./components/Button";
export { ActionRow, NamedAction, RoundButton, ToggleButton, type RoundButtonProps, type ToggleButtonProps, type ToggleIcon } from "./components/RoundButton";
export { PosterCard, ResumeCard, Ring, WideCard, type FromPicture, type PosterCardProps } from "./components/cards";
export { Chip, Chips, Segmented, Switch, type Choice } from "./components/Choice";
export { Face, FaceInitial, type FaceProps } from "./components/Face";
export { Field, SearchField, type FieldProps, type SearchFieldProps } from "./components/Field";
export { glassInks } from "./components/glassInks";
export { GLASS_BLUR, Glass, useSolidGlass, type GlassProps } from "./components/Glass";
export { Grid, useGrid } from "./components/Grid";
export type { GridLayout, GridSpec } from "./components/measures";
export { EmptyLine, Message, Notice, type MessageProps } from "./components/Message";
export { OrderRow, SwipeRow, type OrderRowProps, type SwipeRowProps } from "./components/Movable";
export { Picture, StillImage, type PictureProps, type PictureShape, type PictureSource } from "./components/Picture";
export { Press, reach, type PressProps } from "./components/Press";
export { PictureProgress, Progress, SplitProgress, type ProgressProps } from "./components/Progress";
export { Rail, Section, type RailProps, type SectionProps } from "./components/Rail";
export { RateStars, type RateStarsProps } from "./components/RateStars";
export { setStillSource, useStill, type StillFrame, type StillSource } from "./components/still";
export { ResumeShelf, useResumeShelf, type ResumeItem, type ResumeShelfProps } from "./components/ResumeShelf";
export { ColorRibbon, type ColorRibbonProps } from "./components/Ribbon";
export { Caption, Divider, Lines, OptionRow, Panel, Row, SegmentRow, SwitchRow, type RowProps } from "./components/Rows";
export { PageBelow } from "./components/PageBelow";
export { Scene, useSceneHeight, type SceneProps } from "./components/Scene";
export { PersonCard, type PersonCardProps } from "./components/PersonCard";
export { Pips } from "./components/Pips";
export { ScenePager, type ScenePagerProps } from "./components/ScenePager";
export { ActionGradient, SkinFade } from "./components/SkinGradient";
export { TextLink, type TextLinkProps } from "./components/TextLink";
export { Slider, type SliderProps } from "./components/Slider";
export { Bone, Spinner, WaitingRail } from "./components/Waiting";
