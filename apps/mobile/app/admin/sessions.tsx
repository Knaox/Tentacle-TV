import { SessionsScreen } from "@/me/sessions/SessionsScreen";
import { Only } from "@/me/parts/Only";

export default function SessionsRoute() {
  return <Only entry="sessions"><SessionsScreen /></Only>;
}
