@lang fr;
#inclure "rapport.eh"
externe "C" {
    fonction entier doubler(entier valeur);
}
fonction entier doublerViaC(entier valeur) {
    returner doubler(valeur);
}
