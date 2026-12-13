@lang fr;
#inclure<fichier.eh>
#inclure<texte.eh>

fonction principal() {
    definir TexteDynamique rapport = TexteCreer();
    si (non TexteAjouter(PointeurAdresse(rapport), "café\0ok")) {
        returner 1;
    }
    si (non ecrire("dynamic-beginner.txt", rapport)) {
        TexteLiberer(PointeurAdresse(rapport));
        returner 2;
    }
    definir Fichier fichier = FichierInitialiser();
    definir long octets = 0;
    si (FichierOuvrir(PointeurAdresse(fichier), "dynamic-advanced.txt", ModeEcriture) != FichierSucces) {
        TexteLiberer(PointeurAdresse(rapport));
        returner 3;
    }
    si (FichierEcrire(PointeurAdresse(fichier), rapport, PointeurAdresse(octets)) != FichierSucces) {
        TexteLiberer(PointeurAdresse(rapport));
        returner 4;
    }
    si (FichierFermer(PointeurAdresse(fichier)) != FichierSucces) {
        TexteLiberer(PointeurAdresse(rapport));
        returner 5;
    }
    afficher TexteLongueur(rapport);
    TexteLiberer(PointeurAdresse(rapport));
    returner 0;
}
