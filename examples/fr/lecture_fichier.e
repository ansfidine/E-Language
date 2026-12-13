@lang fr;
#inclure<fichier.eh>
#inclure<texte.eh>

fonction principal() {
    definir TexteDynamique contenu = TexteCreer();
    si (non lire("data.txt", PointeurAdresse(contenu))) {
        afficher "Erreur de lecture.";
        TexteLiberer(PointeurAdresse(contenu));
        returner 1;
    }
    afficher contenu;
    afficher TexteLongueur(contenu);
    TexteLiberer(PointeurAdresse(contenu));
    returner 0;
}
