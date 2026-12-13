@lang fr;
#inclure<fichier.eh>

fonction principal() {
    definir Fichier fichier = FichierInitialiser();
    definir long octets = 0;
    definir long taille = 0;

    si (FichierOuvrir(PointeurAdresse(fichier), "ajout.txt", ModeEcriture) != FichierSucces) { returner 1; }
    si (FichierEcrire(PointeurAdresse(fichier), "Bonjour", PointeurAdresse(octets)) != FichierSucces) { returner 2; }
    si (FichierFermer(PointeurAdresse(fichier)) != FichierSucces) { returner 3; }
    si (FichierOuvrir(PointeurAdresse(fichier), "ajout.txt", ModeAjout) != FichierSucces) { returner 4; }
    si (FichierEcrire(PointeurAdresse(fichier), " Easy C", PointeurAdresse(octets)) != FichierSucces) { returner 5; }
    si (FichierFermer(PointeurAdresse(fichier)) != FichierSucces) { returner 6; }
    si (FichierOuvrir(PointeurAdresse(fichier), "ajout.txt", ModeLecture) != FichierSucces) { returner 7; }
    si (FichierTaille(PointeurAdresse(fichier), PointeurAdresse(taille)) != FichierSucces ou taille != 14) { returner 8; }
    si (FichierFermer(PointeurAdresse(fichier)) != FichierSucces) { returner 9; }
    afficher taille;
    returner 0;
}
