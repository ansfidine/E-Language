@lang fr;
#inclure<texte.eh>

fonction principal() {
    definir TexteDynamique bonjour = TexteCreer();
    definir TexteDynamique cafe = TexteCreer();
    definir TexteDynamique chinois = TexteCreer();
    definir TexteDynamique arabe = TexteCreer();
    definir TexteDynamique emoji = TexteCreer();
    si (non TexteAjouter(PointeurAdresse(bonjour), "Bonjour")) { returner 1; }
    si (non TexteAjouter(PointeurAdresse(cafe), "café")) { returner 2; }
    si (non TexteAjouter(PointeurAdresse(chinois), "中文")) { returner 3; }
    si (non TexteAjouter(PointeurAdresse(arabe), "مرحبا")) { returner 4; }
    si (non TexteAjouter(PointeurAdresse(emoji), "😀")) { returner 5; }
    afficher TexteLongueur(bonjour);
    afficher TexteLongueur(cafe);
    afficher TexteLongueur(chinois);
    afficher TexteLongueur(arabe);
    afficher TexteLongueur(emoji);
    TexteLiberer(PointeurAdresse(bonjour));
    TexteLiberer(PointeurAdresse(cafe));
    TexteLiberer(PointeurAdresse(chinois));
    TexteLiberer(PointeurAdresse(arabe));
    TexteLiberer(PointeurAdresse(emoji));
    returner 0;
}
