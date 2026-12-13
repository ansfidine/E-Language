@lang en;
#include "report.eh"
#include<file.eh>
#include<string.eh>

function boolean readReport(
    string path,
    Pointer<DynamicString> content
) {
    return read(path, content);
}
