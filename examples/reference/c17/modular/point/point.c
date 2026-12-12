#include "point.h"

Point createPoint(int32_t x, int32_t y) {
    return (Point){ .x = x, .y = y };
}

int32_t sumPoint(Point point) {
    return point.x + point.y;
}
