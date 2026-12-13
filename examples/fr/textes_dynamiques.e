@lang fr;
#inclure<texte.eh>

fonction principal() {
    definir TexteDynamique message = TexteCreer();
    si (non TexteAjouter(PointeurAdresse(message), "Bonjour")) { returner 1; }
    si (non TexteAjouter(PointeurAdresse(message), " Easy C")) { returner 2; }
    afficher message;
    afficher TexteLongueur(message);
    TexteLiberer(PointeurAdresse(message));
    returner 0;
}
