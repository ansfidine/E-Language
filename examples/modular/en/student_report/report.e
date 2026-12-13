@lang en;
#include "report.eh"
#include<file.eh>

function boolean saveReport(
    string path,
    string content
) {
    return write(path, content);
}
