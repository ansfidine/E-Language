@lang en;
#include "report.eh"
#include<file.eh>

function FileStatus writeReport(
    Pointer<File> file,
    string content,
    Pointer<long> bytes
) {
    return FileWrite(file, content, bytes);
}
