@lang fr;
#inclure<texte.eh>

fonction principal() {
    definir TexteDynamique message = TexteCreer();
    si (non TexteReserver(PointeurAdresse(message), 100)) { returner 1; }
    si (non TexteAjouter(PointeurAdresse(message), "Bonjour")) { returner 2; }
    afficher TexteLongueur(message);
    TexteVider(PointeurAdresse(message));
    afficher TexteLongueur(message);
    si (TexteCapacite(message) < 100) { returner 3; }
    si (non TexteAjouter(PointeurAdresse(message), "Easy C")) { returner 4; }
    afficher message;
    TexteLiberer(PointeurAdresse(message));
    returner 0;
}
