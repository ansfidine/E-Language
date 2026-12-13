@lang fr;
#inclure "report.eh"
#inclure<fichier.eh>
#inclure<texte.eh>

fonction principal() {
    definir TexteDynamique contenu = TexteCreer();
    si (non readReport("data.txt", PointeurAdresse(contenu))) {
        TexteLiberer(PointeurAdresse(contenu));
        returner 1;
    }
    afficher contenu;
    afficher TexteLongueur(contenu);
    TexteLiberer(PointeurAdresse(contenu));
    returner 0;
}
