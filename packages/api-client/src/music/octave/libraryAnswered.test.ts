import { expect, it } from "vitest";
import { musicSearchText } from "../useMusicSearch";
import { libraryAnswered } from "./useOctaveSearch";

const QUERY = "Neige sur l’eau Le Grand Calme";
/** La question d'une bibliothèque dont on ne sait pas encore si le serveur l'a : retenue, jamais partie. */
const held = { status: "pending", fetchStatus: "idle", isError: false, isFetching: false, isPlaceholderData: false, settledQuery: musicSearchText(QUERY) };
const answered = { ...held, status: "success" };

it("app fermée, un titre partagé : le silence d'un serveur pas encore lu n'est pas « aucun résultat »", () => {
  expect(libraryAnswered(false, QUERY, held)).toBe(false);
});

it("un serveur sans musique a répondu : rien à attendre", () => {
  expect(libraryAnswered(true, QUERY, held)).toBe(true);
});

it("la réponse de cette recherche, jamais celle d'avant", () => {
  expect(libraryAnswered(true, QUERY, { ...answered, isFetching: true })).toBe(false);
  expect(libraryAnswered(true, QUERY, { ...answered, settledQuery: "neige" })).toBe(false);
  expect(libraryAnswered(true, QUERY, answered)).toBe(true);
});
