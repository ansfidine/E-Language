@lang fr;
#inclure "message.eh"
#inclure<texte.eh>

fonction entier construireMessage(
    Pointeur<TexteDynamique> message
) {
    si (non TexteAjouter(message, "Bonjour")) {
        returner 0;
    }
    si (non TexteAjouter(message, " Easy C")) {
        returner 0;
    }
    returner 14;
}
