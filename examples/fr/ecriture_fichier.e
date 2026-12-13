@lang fr;
#inclure<fichier.eh>

fonction principal() {
    definir texte contenu = "Bonjour le monde !\n";

    si (non ecrire("rapport.txt", contenu)) {
        afficher "Erreur d'ecriture.";
        returner 1;
    }

    afficher "Fichier enregistre.";

    returner 0;
}
