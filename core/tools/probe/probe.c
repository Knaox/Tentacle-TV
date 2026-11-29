/*
 * La tranche verticale, vue d'un programme C : la porte native par ses trois
 * fonctions — une règle pure, un appel Jellyfin réel, la base locale, un
 * évènement, et le temps d'un aller-retour de 200 cartes.
 *
 * Le même fichier se compile pour macOS, le simulateur iOS et le simulateur
 * tvOS (`core/tools/probe/run-apple.sh`). L'adresse et l'identifiant du
 * serveur ne sont jamais imprimés.
 *
 *   probe <dossier de données> [adresse du Jellyfin]
 */
#include <dispatch/dispatch.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#include "tentacle_core.h"

static dispatch_semaphore_t answered;
static char *reply = NULL;
static int events = 0;

static void on_reply(void *context, const char *message, size_t length) {
  (void)context;
  free(reply);
  reply = malloc(length + 1);
  memcpy(reply, message, length + 1);
  dispatch_semaphore_signal(answered);
}

static void on_event(void *context, const char *message, size_t length) {
  (void)context;
  (void)length;
  if (strstr(message, "\"serverIdentified\"")) events++;
}

/* Envoie une intention et attend sa réponse (20 s au plus). */
static const char *ask(const char *intent) {
  tentacle_core_dispatch(intent, on_reply, NULL);
  if (dispatch_semaphore_wait(answered, dispatch_time(DISPATCH_TIME_NOW, 20 * NSEC_PER_SEC)) != 0) return "(sans réponse)";
  return reply;
}

static double now_ms(void) {
  struct timespec time;
  clock_gettime(CLOCK_MONOTONIC, &time);
  return time.tv_sec * 1000.0 + time.tv_nsec / 1e6;
}

static int by_value(const void *a, const void *b) {
  double x = *(const double *)a, y = *(const double *)b;
  return (x > y) - (x < y);
}

/* La valeur d'un champ texte d'un JSON plat, pour l'afficher sans tout imprimer. */
static void print_field(const char *json, const char *field) {
  char key[64];
  snprintf(key, sizeof key, "\"%s\":\"", field);
  const char *start = strstr(json, key);
  if (!start) { printf("%s=?", field); return; }
  start += strlen(key);
  printf("%s=%.*s", field, (int)strcspn(start, "\""), start);
}

int main(int argc, char **argv) {
  if (argc < 2) { fprintf(stderr, "probe <dossier de données> [adresse du Jellyfin]\n"); return 2; }
  answered = dispatch_semaphore_create(0);

  char config[1024];
  snprintf(config, sizeof config, "{\"databasePath\":\"%s/core-probe.db\"}", argv[1]);
  int started = tentacle_core_start(config);
  printf("start=%d\n", started);
  if (started != 0) return 1;
  tentacle_core_subscribe(on_event, NULL);

  const char *rule = ask("{\"domain\":\"capabilities\",\"type\":\"resolve\",\"source\":{\"version\":\"1.30.0\"}}");
  printf("rule: %s ", strstr(rule, "\"status\":\"ok\"") ? "ok" : "REFUS");
  print_field(rule, "newestMissingSince");
  printf("\n");

  const char *storage = ask("{\"domain\":\"probe\",\"type\":\"storage\",\"key\":\"essai\",\"value\":\"42\"}");
  printf("storage: ");
  print_field(storage, "sqliteVersion");
  printf(" ");
  print_field(storage, "value");
  printf(" persistent=%s\n", strstr(storage, "\"persistent\":true") ? "true" : "false");

  if (argc > 2) {
    char intent[1024];
    snprintf(intent, sizeof intent, "{\"domain\":\"session\",\"type\":\"serverInfo\",\"baseUrl\":\"%s\"}", argv[2]);
    const char *info = ask(intent);
    if (strstr(info, "\"status\":\"ok\"")) {
      printf("jellyfin: ok ");
      print_field(info, "version");
      printf(" ready=%s events=%d\n", strstr(info, "\"ready\":true") ? "true" : "false", events);
    } else {
      printf("jellyfin: %s\n", info);
    }
  }

  enum { ROUNDS = 60 };
  double durations[ROUNDS];
  size_t bytes = 0;
  for (int i = 0; i < ROUNDS; i++) {
    double before = now_ms();
    const char *cards = ask("{\"domain\":\"probe\",\"type\":\"cards\",\"count\":200}");
    durations[i] = now_ms() - before;
    bytes = strlen(cards);
  }
  qsort(durations, ROUNDS, sizeof(double), by_value);
  printf("cards200: bytes=%zu median=%.3fms p95=%.3fms\n", bytes, durations[ROUNDS / 2], durations[ROUNDS * 95 / 100]);
  return 0;
}
