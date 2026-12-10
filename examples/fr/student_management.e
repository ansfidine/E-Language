@lang fr;

structure Etudiant {
    entier identifiant;
    entier notes[3];
}

fonction entier moyenne(entier premiere, entier deuxieme, entier troisieme) {
    returner (premiere + deuxieme + troisieme) / 3;
}

fonction principal() {
    definir Etudiant etudiants[3] = {
        {101, {80, 90, 100}},
        {102, {70, 75, 80}},
        {103, {60, 65, 70}}
    };
    definir entier position = 1;

    etudiants[position].notes[2] = 95;

    afficher etudiants[position].identifiant;
    afficher moyenne(
        etudiants[position].notes[0],
        etudiants[position].notes[1],
        etudiants[position].notes[2]
    );
    returner 0;
}
