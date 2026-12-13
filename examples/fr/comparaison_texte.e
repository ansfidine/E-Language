@lang fr;
#inclure<texte.eh>

fonction principal() {
    definir TexteDynamique a = TexteCreer();
    definir TexteDynamique b = TexteCreer();
    definir TexteDynamique c = TexteCreer();
    si (non TexteAjouter(PointeurAdresse(a), "Bonjour")) { returner 1; }
    si (non TexteAjouter(PointeurAdresse(b), "Bonjour")) { returner 2; }
    si (non TexteAjouter(PointeurAdresse(c), "Easy C")) { returner 3; }
    afficher TexteComparer(a, b);
    afficher TexteComparer(a, c);
    afficher TexteComparer(c, a);
    TexteLiberer(PointeurAdresse(a));
    TexteLiberer(PointeurAdresse(b));
    TexteLiberer(PointeurAdresse(c));
    returner 0;
}
