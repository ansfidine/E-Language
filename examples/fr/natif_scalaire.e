@lang fr;
externe "C" {
    fonction entier doubler(entier valeur);
    fonction long ajouterLong(long gauche, long droite) symbole "add_long";
    fonction decimal moitie(decimal valeur) symbole "half";
    fonction booleen estPositif(entier valeur) symbole "is_positive";
    fonction vide notifier(entier valeur) symbole "notify";
}

fonction principal() {
    afficher doubler(21);
    afficher ajouterLong(40, 2);
    afficher moitie(21.0);
    afficher estPositif(3);
    notifier(1);
    returner 0;
}
