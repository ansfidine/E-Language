/* Module fichier ELib — en-tête public français (DO019/DO020).
 *
 * Module canonique : elib.file
 *
 * API de débutant :
 *   ecrire(chemin, contenu) -> booleen
 *
 * Ressource native explicite :
 *   FichierInitialiser() -> Fichier
 *   FichierOuvrir(Pointeur<Fichier>, texte, ModeFichier) -> StatutFichier
 *   FichierFermer(Pointeur<Fichier>) -> StatutFichier
 *   FichierEcrire(Pointeur<Fichier>, texte, Pointeur<long>) -> StatutFichier
 *   FichierExiste(texte, Pointeur<booleen>) -> StatutFichier
 *   FichierTaille(Pointeur<Fichier>, Pointeur<long>) -> StatutFichier
 *
 * Modes : ModeLecture, ModeEcriture, ModeAjout.
 * Statuts : FichierSucces, FichierCheminInvalide, FichierIntrouvable,
 *   FichierAccesRefuse, FichierRessourcesInsuffisantes, FichierErreurES,
 *   FichierErreurFermeture, FichierOperationNonSupportee,
 *   FichierTypeInvalide, FichierTailleDepassee.
 *
 * Différé : FichierLire, FichierFin, lire, chaînes dynamiques, entrée standard.
 * Les noms sont des API de bibliothèque, pas des mots-clés globaux.
 */
