// Les visites toutes faites, page par page, chacune depuis l'accueil
// fraîchement lancé. La barre de gauche, de haut en bas : Rechercher, Accueil,
// Pour vous, Ma liste, Favoris, Animés, Films, Séries, puis le profil.
export const PAGES = {
  accueil: "attends:2500 photo:accueil droitex2@500 attends:1200 photo:accueil-reprises bas attends:2000 photo:accueil-rangee droitex3@500 attends:1500 photo:accueil-carte basx4@700 attends:1800 photo:accueil-bas",
  barre: "attends:1500 gauche attends:1200 photo:barre bas attends:700 photo:barre-pour-vous basx2@450 attends:700 photo:barre-favoris",
  pourvous: "attends:1500 gauche attends:900 bas attends:700 ok attends:5000 photo:pour-vous basx2@800 attends:1800 photo:pour-vous-bas",
  maliste: "attends:1500 gauche attends:900 basx2@450 attends:700 ok attends:4500 photo:ma-liste",
  favoris: "attends:1500 gauche attends:900 basx3@450 attends:700 ok attends:4500 photo:favoris",
  films: "attends:1500 gauche attends:900 basx5@450 attends:900 ok attends:6000 photo:films basx3@700 attends:1500 photo:films-bas",
  recherche: "attends:1500 gauche attends:900 haut attends:700 ok attends:4500 photo:recherche ok attends:3500 photo:recherche-resultats",
  fiche: "attends:1500 bas attends:1200 ok attends:5000 photo:fiche bas attends:1800 photo:fiche-bas basx2@900 attends:1800 photo:fiche-fin",
  panneau: "attends:1500 bas attends:1500 ok:900 attends:2500 photo:panneau",
  // Avec `--jeux=base/vigie-off,lecteur/flux-mp4` : la première reprise se lit vraiment.
  lecteur: "attends:1500 ok attends:9000 photo:lecteur ok attends:900 photo:lecteur-habillage bas attends:1200 photo:lecteur-bas retour attends:900 retour attends:3000 photo:lecteur-retour",
  reglages: "attends:1500 gauche attends:900 basx9@400 attends:900 photo:barre-pied ok attends:4000 photo:reglages",
};
