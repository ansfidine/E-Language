/* Module mémoire ELib — en-tête public français (DO013).
 *
 * Module canonique : elib.memory
 *
 * API publique (implémentée par le runtime mémoire natif assisté par le
 * compilateur) :
 *   MemoireAllouer<T>(nombre) -> Pointeur<T>
 *   MemoireLiberer(pointeur) -> vide
 *   MemoireReallouer<T>(pointeur, nombre) -> Pointeur<T>
 *   MemoireTaille(pointeur) -> long
 *   MemoireCopier(destination, decalageDestination, source, decalageSource, nombre) -> vide
 *   MemoireDeplacer(destination, decalageDestination, source, decalageSource, nombre) -> vide
 *   MemoireRemplir(destination, decalage, nombre, valeur) -> vide
 *
 * Ces noms sont des noms de bibliothèque, pas des mots-clés réservés.
 * L'alias anglais est memory.eh / MemoryAllocate / MemoryFree /
 * MemoryReallocate. Il existe un seul module canonique et un seul runtime.
 */
