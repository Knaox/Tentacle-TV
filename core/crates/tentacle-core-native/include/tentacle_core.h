/*
 * La PORTE ÉTROITE du cœur de Tentacle TV, en C.
 *
 * Trois fonctions, des messages JSON en UTF-8, rien d'autre ne traverse :
 *   1. démarrer le cœur ;
 *   2. envoyer une intention et recevoir sa réponse ;
 *   3. s'abonner aux évènements.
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

/* Abonne `on_event` : appelé pour chaque évènement (JSON de `Event`), tant que le processus vit. */
void tentacle_core_subscribe(tentacle_core_callback on_event, void *context);

#ifdef __cplusplus
}
#endif

#endif /* TENTACLE_CORE_H */
