@lang fr;
#inclure<texte.eh>

fonction principal() {
    definir TexteDynamique message = TexteCreer();
    si (non TexteAjouter(PointeurAdresse(message), "Bonjour")) { returner 1; }
    afficher message;
    TexteLiberer(PointeurAdresse(message));
    TexteLiberer(PointeurAdresse(message));
    si (non TexteAjouter(PointeurAdresse(message), "again")) { returner 2; }
    afficher message;
    TexteLiberer(PointeurAdresse(message));
    returner 0;
}
