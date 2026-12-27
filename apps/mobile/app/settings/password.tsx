import { PasswordScreen } from "@/me/account/PasswordScreen";
import { Only } from "@/me/parts/Only";

export default function PasswordRoute() {
  return <Only entry="password"><PasswordScreen /></Only>;
}
