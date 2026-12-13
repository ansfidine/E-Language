/* ELib string module — English public header (DO021).
 *
 * Canonical module: elib.string
 *
 * Explicit owned type: DynamicString (UTF-8, byte length).
 *
 * Approved API:
 *   StringCreate() -> DynamicString
 *   StringAppend(Pointer<DynamicString>, string) -> boolean
 *   StringLength(DynamicString) -> long
 *   StringCapacity(DynamicString) -> long
 *   StringReserve(Pointer<DynamicString>, long) -> boolean
 *   StringClear(Pointer<DynamicString>) -> void
 *   StringFree(Pointer<DynamicString>) -> void
 *   StringCompare(DynamicString, DynamicString) -> integer
 *
 * Immutable string values remain distinct and unchanged. No automatic
 * conversion, implicit copy or automatic release is authorized.
 */
