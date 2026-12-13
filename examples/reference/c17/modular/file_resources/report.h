#ifndef REPORT_H
#define REPORT_H
#include <stdbool.h>
#include <stddef.h>
bool write_report(const char *path, const char *first, const char *second,
                  size_t first_length, size_t second_length, size_t *completed);
#endif
