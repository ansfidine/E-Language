/* ELib file module — English public header (DO019/DO020).
 *
 * Canonical module: elib.file
 *
 * Beginner API:
 *   write(path, content) -> boolean
 *
 * Explicit native resource:
 *   FileInit() -> File
 *   FileOpen(Pointer<File>, string, FileMode) -> FileStatus
 *   FileClose(Pointer<File>) -> FileStatus
 *   FileWrite(Pointer<File>, string, Pointer<long>) -> FileStatus
 *   FileExists(string, Pointer<boolean>) -> FileStatus
 *   FileSize(Pointer<File>, Pointer<long>) -> FileStatus
 *
 * Modes: ReadMode, WriteMode, AppendMode.
 * Statuses: FileSuccess, FileInvalidPath, FileNotFound, FileAccessDenied,
 *   FileResourceExhausted, FileIOError, FileCloseError,
 *   FileUnsupportedOperation, FileInvalidKind, FileSizeOverflow.
 *
 * Deferred: FileRead, FileEnd, read, dynamic strings, standard input.
 * These names are library API names, not global language keywords.
 */
