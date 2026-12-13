@lang fr;
#inclure "rapport.eh"
#inclure<fichier.eh>

fonction booleen enregistrerRapport(
    texte chemin,
    texte contenu
) {
    returner ecrire(chemin, contenu);
}
