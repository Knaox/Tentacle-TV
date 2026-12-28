/** Une lecture des titres gardés que le moteur a refusée : sa base n'était pas encore ouverte, ou ne répondait pas. */
interface AskedOfEngine {
  queryKey: readonly unknown[];
  state: { status: string };
}

export function wasRefusedOffline({ queryKey: [root, asked], state }: AskedOfEngine): boolean {
  return root === "core" && (asked as { domain?: string } | null)?.domain === "offline" && state.status === "error";
}
