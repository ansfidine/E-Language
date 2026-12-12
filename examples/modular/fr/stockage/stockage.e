@lang fr;
#inclure "stockage.eh"
#inclure<memoire.eh>

fonction Pointeur<entier> creer(entier taille) {
    returner MemoireAllouer<entier>(taille);
}

fonction Pointeur<entier> redimensionner(Pointeur<entier> valeurs, entier taille) {
    returner MemoireReallouer<entier>(valeurs, taille);
}
