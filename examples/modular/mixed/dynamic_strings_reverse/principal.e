@lang fr;
#inclure "message.eh"
#inclure<texte.eh>

fonction principal() {
    definir TexteDynamique message = TexteCreer();
    si (buildMessage(PointeurAdresse(message)) != 14) {
        TexteLiberer(PointeurAdresse(message));
        returner 1;
    }
    afficher message;
    afficher TexteLongueur(message);
    TexteLiberer(PointeurAdresse(message));
    returner 0;
}
