#ifndef POINT_H
#define POINT_H

#include <stdint.h>

typedef struct Point {
    int32_t x;
    int32_t y;
} Point;

Point createPoint(int32_t x, int32_t y);
int32_t sumPoint(Point point);

#endif
