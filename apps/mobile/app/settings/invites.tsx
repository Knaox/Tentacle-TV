import { InvitesScreen } from "@/me/account/InvitesScreen";
import { Only } from "@/me/parts/Only";

export default function InvitesRoute() {
  return <Only entry="invites"><InvitesScreen /></Only>;
}
