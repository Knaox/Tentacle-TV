/*
 * La PORTE ÉTROITE du cœur de Tentacle TV, en C.
 *
 * Trois fonctions, des messages JSON en UTF-8, rien d'autre ne traverse :
 *   1. démarrer le cœur ;
 *   2. envoyer une intention et recevoir sa réponse ;
 *   3. s'abonner aux évènements.
 * Deux autres rangent les écouteurs, sans rien faire traverser de plus :
 *   4. se désabonner ;
 *   5. servir, seul, les demandes du cœur à la plateforme.
 *
 * Les messages reçus dans un rappel ne valent que PENDANT l'appel : les
 * recopier pour les garder. Les rappels arrivent sur le fil du cœur, jamais
 * sur celui de l'appelant ; `context` est rendu tel quel.
 */
#ifndef TENTACLE_CORE_H
#define TENTACLE_CORE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* `message` : JSON en UTF-8, terminé par un zéro ; `length` : sa taille en octets, sans le zéro. */
typedef void (*tentacle_core_callback)(void *context, const char *message, size_t length);

/*
 * Démarre le cœur (une instance par processus). `config_json` : JSON de
 * `StartConfig`. Rend 0 s'il est démarré — y compris s'il l'était déjà —,
 * sinon un code : 1 configuration illisible, 2 base locale, 3 fil du cœur.
 */
int32_t tentacle_core_start(const char *config_json);

/*
 * Envoie une intention (JSON de `Intent`). `on_reply` est appelé UNE fois,
 * avec le JSON de `Reply` — toujours, même en cas de refus.
 */
void tentacle_core_dispatch(const char *intent_json, tentacle_core_callback on_reply, void *context);

/*
 * Abonne `on_event` : appelé pour chaque évènement (JSON de `Event`), jusqu'à
 * `tentacle_core_unsubscribe`. La même paire (`on_event`, `context`) n'est
 * abonnée qu'une fois. Peut précéder le démarrage : aucun évènement ne se perd.
 */
void tentacle_core_subscribe(tentacle_core_callback on_event, void *context);

/*
 * Ôte ce que cette paire a mis en place : son abonnement, son service, ou les
 * deux. AU RETOUR, `callback` n'est pas en cours d'appel et ne sera plus appelé
 * avec `context` : il peut être libéré. L'appel en vol, s'il y en a un, est
 * attendu — ne pas appeler en tenant un verrou (ou un fil) que `callback`
 * attend. Depuis `callback` lui-même : rien n'est attendu, l'appel en cours est
 * le dernier. Une paire inconnue est sans effet.
 */
void tentacle_core_unsubscribe(tentacle_core_callback callback, void *context);

/*
 * Confie à `on_request` les demandes du cœur à la plateforme (évènements
 * `host/request` : stockage, coffre, identité, tri de texte). Il les reçoit
 * SEUL — les abonnés ne les voient plus — et répond à chacune par l'intention
 * `host/response`, dans les dix secondes. Un service à la fois : celui d'avant
 * est ôté avant le retour, aux conditions de `tentacle_core_unsubscribe`.
 * Sans service, les demandes vont à tous les abonnés.
 */
void tentacle_core_serve_host(tentacle_core_callback on_request, void *context);

#ifdef __cplusplus
}
#endif

#endif /* TENTACLE_CORE_H */
