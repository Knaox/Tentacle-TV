#!/bin/sh
# Relève l'app au premier plan deux fois par seconde pendant <secondes> ; écrit les noms distincts.
end=$(( $(date +%s) + ${1:-10} ))
while [ "$(date +%s)" -lt "$end" ]; do lsappinfo info -only name "$(lsappinfo front)" | sed 's/.*=//'; sleep 0.5; done | sort | uniq -c
