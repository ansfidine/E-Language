@lang fr;
#inclure "rapport.eh"

fonction principal() {
    definir texte contenu = "Rapport des etudiants\n";

    si (non enregistrerRapport("etudiants.txt", contenu)) {
        afficher "Erreur d'enregistrement.";
        returner 1;
    }

    afficher "Rapport enregistre.";
    returner 0;
}
