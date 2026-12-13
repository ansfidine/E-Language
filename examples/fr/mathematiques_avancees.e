@lang fr;
#inclure<maths.eh>

fonction principal() {
    definir decimal resultat = 99.0;
    definir StatutMath statut = MathEssayerRacine(-4.0, PointeurAdresse(resultat));
    afficher statut == MathErreurDomaine;
    afficher resultat;
    si (MathEssayerRacine(81.0, PointeurAdresse(resultat)) != MathSucces) { returner 1; }
    afficher resultat;
    afficher statut == MathErreurDomaine;
    returner 0;
}
