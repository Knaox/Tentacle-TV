import { useLocalSearchParams } from "expo-router";
import { TicketsScreen } from "./TicketsScreen";
import { TicketScreen } from "./TicketScreen";

/** `/support` : les tickets ; `?ticketId=` (une notification, une ligne touchée) : son fil. */
export function SupportScreen() {
  const { ticketId } = useLocalSearchParams<{ ticketId?: string }>();
  return ticketId ? <TicketScreen id={ticketId} /> : <TicketsScreen />;
}
