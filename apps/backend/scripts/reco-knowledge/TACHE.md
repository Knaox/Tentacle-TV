# Tâche d'un lot

Dossier de travail : `apps/backend` de ce dépôt. `NN` est le numéro de lot qu'on t'a donné.

1. Lis la consigne : `scripts/reco-knowledge/CONSIGNE.md`.
2. Lis ta liste : `data/reco-knowledge/in-NN.tsv`.
3. Écris `data/reco-knowledge/out-NN.txt` : une ligne par titre, dans l'ordre, au format exact de la consigne, avec TA
   connaissance de ces titres (pas de recherche sur le web, pas de script qui invente). Par morceaux d'environ 90 lignes :
   Write pour le premier, puis `cat >> … <<'EOF'` en Bash pour les suivants.
4. Vérifie en une commande : autant de lignes que la liste, identifiants tous présents, étiquettes toutes dans la liste
   fermée ; corrige ce qui dépasse.

Ne lis AUCUN autre fichier du dépôt (surtout rien sous `test/`) : ta liste et la consigne suffisent. Ne touche à rien
d'autre, ne commite rien. Les parents sont le plus important : ce que TOI tu conseillerais à quelqu'un qui a adoré ce
titre, titre par titre, sans recopier la même liste de voisins d'une ligne à l'autre.

Exemple :

    m1949|3|1|a|serial-killer,investigation,obsession,tense,cerebral,journalism,true-crime|Memories of Murder (2003); Se7en (1995); Mindhunter (2017) tv; Prisoners (2013); All the President's Men (1976); The Silence of the Lambs (1991); True Detective (2014) tv; Spotlight (2015)
