# Réponses de Jellyfin enregistrées — le hors ligne en direct

Enregistrées le 12/11/2026 sur un Jellyfin **10.11.11** JETABLE et local (conteneur de banc, médias libres de
droits : Big Buck Bunny, 1280 × 720, H.264 + AAC, 60 s), avec le jeton d'un compte NON administrateur créé pour
l'occasion. Identifiants remplacés ; aucune adresse, aucun jeton. Les tests du cœur les rejouent hors ligne.

| Fichier | Ce que c'est |
|---|---|
| `users-me.json` | `GET /Users/Me` : la politique du compte (droits de garder hors ligne) |
| `ancestors.json` | `GET /Items/{id}/Ancestors` : la bibliothèque est le DERNIER `CollectionFolder` (un `UserRootFolder` le suit) |
| `download-range.json` | `GET /Items/{id}/Download` avec `Range` : 206, `Content-Range`, taille = `MediaSources[0].Size` ; sans jeton : 401 |
| `main.m3u8` | `GET /Videos/{id}/main.m3u8` (fMP4, 3 s par segment, 21 segments) : tous les segments d'emblée |
| `init.mp4.bin` | le segment d'initialisation (`hls1/main/-1.mp4`), entier (1 366 octets) |
| `segment-2-first-run.head.bin` | l'en-tête (jusqu'à la fin du `moof`) du segment 2 du PREMIER transcodage : départ à 6,0 s |
| `segment-3-restarted.head.bin` | l'en-tête du segment 3 d'un transcodage RELANCÉ après arrêt : départ à **8,0 s** au lieu de 9,0 |

## Ce qui a été mesuré (et que les règles du cœur appliquent)

- **L'original se reprend par plage** : `/Items/{id}/Download` répond 206 à `Range`, avec `Accept-Ranges: bytes`.
- **`maxHeight` seul est ignoré en HLS** : demandé à 480, le flux sort en 1280 × 720 (Jellyfin recalcule la
  définition d'après le débit). Avec `maxWidth=854&maxHeight=480` : 852 × 480. La recette envoie donc les deux.
- **Un transcodage RELANCÉ ne se raccorde pas en fMP4** : après `DELETE /Videos/ActiveEncodings`, redemander le
  segment 3 lance un nouveau ffmpeg avec `-noaccurate_seek` (posé par Jellyfin pour tout HLS qui n'est pas en TS) :
  il repart de l'image clé de la source d'AVANT la frontière — ici 8,0 s au lieu de 9,0. Assemblé tel quel, le
  fichier porte une seconde en double (24 images) et des horodatages qui reculent. Le cœur lit donc le départ du
  premier segment repris (`tfdt` de la piste vidéo) : s'il n'est pas à l'heure que dit la liste, tout repart de zéro.
- **En TS, la relance est exacte à deux images près** (seek précis), mais un fichier TS ne passe pas par la
  finalisation native d'aujourd'hui (iOS ne lit pas le MPEG-TS) : non retenu.
- **Tant que le MÊME transcodage vit, le segment suivant est à l'heure** : sans `DELETE`, le segment 3 demandé
  8 s plus tard commence à 9,0 s, et 100 s plus tard les segments 4 et 12 (jamais demandés) à 12,0 et 36,0 s — le
  transcodage avait continué jusqu'au bout du titre. C'est pourquoi une coupure réseau n'arrête pas le
  transcodage ; une pause, une annulation et la fin l'arrêtent. NON mesuré : au bout de combien de temps Jellyfin
  arrête de lui-même un transcodage HLS que plus personne ne lit, sur un titre long.
