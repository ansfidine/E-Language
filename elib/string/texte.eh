/* Module texte ELib — en-tête public français (DO021).
 *
 * Module canonique : elib.string
 *
 * Type possédé explicite : TexteDynamique (UTF-8, longueur en octets).
 *
 * API approuvée :
 *   TexteCreer() -> TexteDynamique
 *   TexteAjouter(Pointeur<TexteDynamique>, texte) -> booleen
 *   TexteLongueur(TexteDynamique) -> long
 *   TexteCapacite(TexteDynamique) -> long
 *   TexteReserver(Pointeur<TexteDynamique>, long) -> booleen
 *   TexteVider(Pointeur<TexteDynamique>) -> vide
 *   TexteLiberer(Pointeur<TexteDynamique>) -> vide
 *   TexteComparer(TexteDynamique, TexteDynamique) -> entier
 *
 * Les chaînes immuables texte/string restent distinctes et inchangées.
 * Aucune conversion automatique, copie implicite ou libération automatique.
 */
