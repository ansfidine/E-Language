@lang fr;
#inclure "rapport.eh"
#inclure<fichier.eh>

fonction StatutFichier ecrireRapport(
    Pointeur<Fichier> fichier,
    texte contenu,
    Pointeur<long> octets
) {
    returner FichierEcrire(fichier, contenu, octets);
}
