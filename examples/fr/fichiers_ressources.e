@lang fr;
#inclure<fichier.eh>

fonction principal() {
    definir Fichier fichier = FichierInitialiser();
    definir long octets = 0;
    definir long total = 0;
    definir long taille = 0;
    definir booleen existe = faux;

    si (FichierOuvrir(PointeurAdresse(fichier), "ressources.txt", ModeEcriture) != FichierSucces) {
        afficher "Ouverture impossible.";
        returner 1;
    }
    si (FichierEcrire(PointeurAdresse(fichier), "Bonjour", PointeurAdresse(octets)) != FichierSucces) {
        afficher "Ecriture impossible.";
        returner 2;
    }
    total = total + octets;
    si (FichierEcrire(PointeurAdresse(fichier), " Easy C", PointeurAdresse(octets)) != FichierSucces) {
        afficher "Ecriture impossible.";
        returner 3;
    }
    total = total + octets;
    si (FichierTaille(PointeurAdresse(fichier), PointeurAdresse(taille)) != FichierSucces ou taille != total) {
        afficher "Taille indisponible.";
        returner 4;
    }
    si (FichierFermer(PointeurAdresse(fichier)) != FichierSucces) {
        afficher "Fermeture impossible.";
        returner 5;
    }
    si (FichierExiste("ressources.txt", PointeurAdresse(existe)) != FichierSucces ou non existe) {
        afficher "Existence indisponible.";
        returner 6;
    }
    afficher total;
    returner 0;
}
