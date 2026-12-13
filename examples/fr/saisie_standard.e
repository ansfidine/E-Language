@lang fr;
#inclure<saisie.eh>
#inclure<texte.eh>

fonction principal() {
    definir TexteDynamique ligne = TexteCreer();
    si (non saisir(PointeurAdresse(ligne))) {
        afficher "Aucune entrée.";
        TexteLiberer(PointeurAdresse(ligne));
        returner 0;
    }
    afficher ligne;
    afficher TexteLongueur(ligne);
    TexteLiberer(PointeurAdresse(ligne));
    returner 0;
}
