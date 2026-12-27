#!/bin/sh
# RUSTC_WRAPPER de la CI (`apps/desktop/packaging/check.sh`, morceaux du moteur) : UNE compilation de `tentacle_core` à la fois.
#
# Cargo lance ensemble la bibliothèque et ses essais : 6 Go chacune à l'analyse, 11,3 Go pour les essais à la fin — 13,9 Go en
# tout au plus haut (27/12), sur une machine de GitHub qui en a 16 pour tout. Trop juste : un moteur qui grossit d'un dixième,
# et le noyau tue le run au hasard. L'une après l'autre, le plus haut est celui des essais seuls. Le reste compile à côté.
case " $* " in
  *" --crate-name tentacle_core "*) exec flock "${TMPDIR:-/tmp}/tentacle-core-rustc.lock" "$@" ;;
esac
exec "$@"
