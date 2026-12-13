@lang fr;
#inclure<texte.eh>

fonction principal() {
    definir TexteDynamique message = TexteCreer();
    si (non TexteAjouter(PointeurAdresse(message), "A\0B")) { returner 1; }
    afficher message;
    afficher TexteLongueur(message);
    TexteLiberer(PointeurAdresse(message));
    returner 0;
}
