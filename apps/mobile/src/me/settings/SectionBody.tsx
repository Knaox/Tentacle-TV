/** Ce qu'une page de réglages contient, sans son cadre : seul sur un téléphone, à droite de la liste sur une tablette. */
import type { HandheldHere } from "@tentacle-tv/core/generated/HandheldHere";
import { DevicesBody } from "@/screens/settings/DevicesScreen";
import type { MeSectionId } from "../plan";
import { AccountSection } from "./AccountSection";
import { AppearanceSection } from "./AppearanceSection";
import { HelpSection } from "./HelpSection";
import { HomeSection } from "./HomeSection";
import { NotificationsSection } from "./NotificationsSection";
import { OfflineSection } from "./OfflineSection";
import { PlaybackSection } from "./PlaybackSection";

export interface SectionProps {
  here: HandheldHere;
  has: (entry: string) => boolean;
}

export function SectionBody({ id, ...props }: SectionProps & { id: MeSectionId }) {
  switch (id) {
    case "account": return <AccountSection {...props} />;
    case "playback": return <PlaybackSection {...props} />;
    case "appearance": return <AppearanceSection {...props} />;
    case "home": return <HomeSection {...props} />;
    case "devices": return <DevicesBody />;
    case "offline": return <OfflineSection {...props} />;
    case "notifications": return <NotificationsSection {...props} />;
    case "help": return <HelpSection {...props} />;
  }
}
