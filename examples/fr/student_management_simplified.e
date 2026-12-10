@lang fr;

structure Etudiant {
    texte nom;
    entier age;
    decimal moyenne;
}

fonction principal() {
    definir Etudiant etudiants[3] = {
        {"Steve", 25, 16.5},
        {"Maria", 24, 18.0},
        {"Alex", 22, 9.5}
    };

    definir entier admis = 0;

    boucle (de 0 a 2) {
        afficher etudiants[compter].nom;

        si (etudiants[compter].moyenne >= 10.0) {
            afficher "Admis";
            admis = addition(admis, 1);
        } sinon {
            afficher "Non admis";
        }
    }

    afficher "Total admis :";
    afficher admis;

    returner 0;
}
