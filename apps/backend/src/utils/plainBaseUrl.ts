/**
 * Une adresse de BASE saisie par l'administration (Jellyfin, liens publics du serveur) : `http(s)`,
 * un hôte (nom, IPv4, ou IPv6 entre crochets), un port, un chemin — ni identifiants (`user@`), ni
 * requête, ni fragment, ni espace. Le serveur y colle ses propres chemins (`/System/Info`,
 * `/api/health`) : une base qui porterait `?`, `#` ou `@` les détournerait ailleurs.
 *
 * Ancrée aux deux bouts et sans joker : l'analyse de CodeQL la reconnaît comme une validation
 * (js/request-forgery) — l'essai `PLAIN_BASE_URL.test(url)` doit donc rester écrit en ligne,
 * devant l'appel, pas caché derrière une fonction.
 */
export const PLAIN_BASE_URL = /^https?:\/\/(?:[a-z0-9.-]+|\[[0-9a-f:.]+\])(?::\d{1,5})?(?:\/[a-z0-9._~%-]*)*$/i;
