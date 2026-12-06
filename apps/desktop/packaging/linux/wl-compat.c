// Compatibilité Wayland < 1.23 (Ubuntu 22.04 : 1.20, Debian 12 : 1.21, Ubuntu 24.04 : 1.22) pour la libmpv du paquet.
//
// mpv exige Wayland ≥ 1.23 pour une seule fonction, `wl_display_create_queue_with_name` (une file
// d'évènements qui porte un nom, pour le débogage), appelée par SA sortie Wayland — jamais par le
// contexte `wlhostvk` du bureau. Sur une libwayland d'avant 1.23 le symbole manque : une liaison immédiate
// (LD_BIND_NOW, RTLD_NOW) refuserait de charger libmpv. Cette bibliothèque le fournit : la file,
// sans son nom. `package.sh` la compile et l'ajoute aux NEEDED de libmpv ; chargée dans la portée
// LOCALE de libmpv (dlopen), elle ne remplace la fonction pour personne d'autre.
struct wl_display;
struct wl_event_queue;
struct wl_event_queue *wl_display_create_queue(struct wl_display *display);

struct wl_event_queue *wl_display_create_queue_with_name(struct wl_display *display, const char *name) {
    (void)name;
    return wl_display_create_queue(display);
}
