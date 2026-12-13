@lang fr;
#inclure<fichier.eh>

fonction principal() {
    definir Fichier fichier = FichierInitialiser();
    definir long octets = 0;
    definir long taille = 0;
    definir booleen existe = faux;

    si (FichierOuvrir(PointeurAdresse(fichier), "interrogations.txt", ModeEcriture) != FichierSucces) { returner 1; }
    si (FichierEcrire(PointeurAdresse(fichier), "query", PointeurAdresse(octets)) != FichierSucces) { returner 2; }
    si (FichierFermer(PointeurAdresse(fichier)) != FichierSucces) { returner 3; }
    si (FichierExiste("interrogations.txt", PointeurAdresse(existe)) != FichierSucces ou non existe) { returner 4; }
    si (FichierExiste("absent-interrogations.txt", PointeurAdresse(existe)) != FichierSucces ou existe) { returner 5; }
    si (FichierOuvrir(PointeurAdresse(fichier), "interrogations.txt", ModeLecture) != FichierSucces) { returner 6; }
    si (FichierTaille(PointeurAdresse(fichier), PointeurAdresse(taille)) != FichierSucces ou taille != 5) { returner 7; }
    si (FichierFermer(PointeurAdresse(fichier)) != FichierSucces) { returner 8; }
    afficher taille;
    returner 0;
}
