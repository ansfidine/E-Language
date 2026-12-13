@lang fr;
#inclure<fichier.eh>
#inclure<texte.eh>

fonction principal() {
    definir Fichier fichier = FichierInitialiser();
    definir TexteDynamique contenu = TexteCreer();
    definir long octets = 0;
    definir booleen fin = faux;
    si (FichierOuvrir(PointeurAdresse(fichier), "data.txt", ModeLecture) != FichierSucces) { returner 1; }
    tantque (non fin) {
        si (FichierLire(PointeurAdresse(fichier), PointeurAdresse(contenu), 4096, PointeurAdresse(octets)) != FichierSucces) {
            si (FichierFermer(PointeurAdresse(fichier)) != FichierSucces) {
                TexteLiberer(PointeurAdresse(contenu));
                returner 2;
            }
            TexteLiberer(PointeurAdresse(contenu));
            returner 2;
        }
        si (FichierFin(PointeurAdresse(fichier), PointeurAdresse(fin)) != FichierSucces) {
            si (FichierFermer(PointeurAdresse(fichier)) != FichierSucces) {
                TexteLiberer(PointeurAdresse(contenu));
                returner 3;
            }
            TexteLiberer(PointeurAdresse(contenu));
            returner 3;
        }
        si (octets == 0 et non fin) { returner 4; }
    }
    si (FichierFermer(PointeurAdresse(fichier)) != FichierSucces) {
        TexteLiberer(PointeurAdresse(contenu));
        returner 5;
    }
    afficher contenu;
    afficher TexteLongueur(contenu);
    afficher fin;
    TexteLiberer(PointeurAdresse(contenu));
    returner 0;
}
