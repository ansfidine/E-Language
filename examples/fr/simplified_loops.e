@lang fr;

fonction principal() {
    afficher "ascending";
    boucle (de 0 a 4) {
        afficher compter;
    }

    afficher "descending";
    boucle (de 5 a 1) {
        afficher compter;
    }

    afficher "step";
    boucle (de 0 a 10 pas 2) {
        afficher compter;
    }

    afficher "explicit";
    boucle (definir entier i de 1 a 3) {
        afficher i;
    }

    afficher "nested";
    boucle (definir entier i de 1 a 2) {
        boucle (de 1 a 3) {
            afficher multiplication(i, compter);
        }
    }

    returner 0;
}
