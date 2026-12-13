@lang fr;
#inclure "rapport.eh"
#inclure<fichier.eh>
#inclure<texte.eh>

fonction booleen lireRapport(
    texte chemin,
    Pointeur<TexteDynamique> contenu
) {
    returner lire(chemin, contenu);
}
