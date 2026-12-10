@lang fr;

fonction entier classifier(entier age) {
    si (age >= 18) {
        returner 1;
    } sinon {
        returner 0;
    }
}

fonction principal() {
    definir entier i = 0;

    tantque (i < 3) {
        i = i + 1;
        si (i == 2) {
            suivant;
        }
        afficher i;
    }

    si (classifier(19) == 1) {
        afficher "majeur";
    } sinon {
        afficher "mineur";
    }

    returner 0;
}
