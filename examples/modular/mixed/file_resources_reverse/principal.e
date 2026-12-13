@lang fr;
#inclure "report.eh"
#inclure<fichier.eh>

fonction principal() {
    definir Fichier fichier = FichierInitialiser();
    definir long octets = 0;
    definir long total = 0;

    si (FichierOuvrir(PointeurAdresse(fichier), "ressources.txt", ModeEcriture) != FichierSucces) { returner 1; }
    si (writeReport(PointeurAdresse(fichier), "Bonjour", PointeurAdresse(octets)) != FichierSucces) { returner 2; }
    total = total + octets;
    si (writeReport(PointeurAdresse(fichier), " Easy C", PointeurAdresse(octets)) != FichierSucces) { returner 3; }
    total = total + octets;
    si (FichierFermer(PointeurAdresse(fichier)) != FichierSucces) { returner 4; }
    afficher total;
    returner 0;
}
