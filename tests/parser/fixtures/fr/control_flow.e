@lang fr;

fonction entier classify(entier value) {
    si (value >= 0 et non faux) {
        returner 1;
    } sinon si (value < 0 ou faux) {
        returner 0;
    } sinon {
        returner 2;
    }
}

fonction principal() {
    definir entier i = 0;

    tantque (i < 3) {
        i = i + 1;
        si (i == 2) {
            suivant;
        }
        si (i == 3) {
            arreter;
        }
    }

    pour (definir entier j = 0; j < 2; j = j + 1) {
        afficher j;
    }

    faire {
        i = i - 1;
    } tantque (i > 0);

    returner 0;
}
