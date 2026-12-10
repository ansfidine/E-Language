// FUTURE REFERENCE — NOT PARSER-SUPPORTED, NOT EXECUTABLE.
// Demonstrates the intended future language. The following are NOT implemented
// or approved yet: structures, arrays, initializer lists, while/if loops,
// indexing, member access, casts/conversions, library headers, named arithmetic
// functions, operators. Syntax shown here is illustrative and requires
// architectural approval.
@lang fr;

#inclure<collection.eh>
#inclure<texte.eh>

structure Etudiant {
    entier identifiant;
    texte nom;
    decimal moyenne;
}

fonction decimal moyenneGenerale(Pointeur<Etudiant> etudiants, entier nombre) {
    definir decimal total = 0.0;
    definir entier i = 0;

    tantque (i < nombre) {
        total = addition(total, etudiants[i].moyenne);
        i = addition(i, 1);
    }

    si (nombre > 0) {
        returner division(total, convertir<decimal>(nombre));
    }

    returner 0.0;
}

fonction principal() {
    definir Etudiant etudiants[3] = {
        { 1, "Awa", 17.5 },
        { 2, "Koffi", 15.0 },
        { 3, "Mariam", 18.25 }
    };

    afficher "Moyenne générale :";
    afficher moyenneGenerale(PointeurAdresse(etudiants[0]), 3);

    returner 0;
}
