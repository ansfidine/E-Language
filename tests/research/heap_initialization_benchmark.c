/*
 * DO018 heap-initialization tracking research prototype.
 *
 * This is an isolated benchmark artifact, not production compiler output and
 * not a language runtime contract. It compares DO017-style untracked storage
 * with two bounded tracking models: a per-element bitmap and a sorted range
 * list. Build/run with scripts/heap_initialization_benchmark.sh.
 */

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

typedef struct {
    int32_t *data;
    size_t length;
    unsigned char *bits;
} BitmapArray;

typedef struct {
    size_t start;
    size_t end;
} Range;

typedef struct {
    int32_t *data;
    size_t length;
    Range ranges[2048];
    size_t range_count;
} RangeArray;

static volatile int64_t sink;

static double now_ms(void) {
    struct timespec value;
    clock_gettime(CLOCK_MONOTONIC, &value);
    return (double)value.tv_sec * 1000.0 + (double)value.tv_nsec / 1000000.0;
}

static int32_t *plain_new(size_t length) {
    return (int32_t *)malloc(length * sizeof(int32_t));
}

static void plain_workload(int kind, size_t length) {
    int32_t *values = plain_new(length);
    if (values == NULL) exit(2);
    if (kind == 0) {
        for (size_t i = 0; i < length; i++) values[i] = (int32_t)(i * 3);
        int64_t sum = 0;
        for (size_t i = 0; i < length; i++) sum += values[i];
        sink += sum;
    } else if (kind == 1) {
        size_t stride = length / 1024;
        if (stride == 0) stride = 1;
        for (size_t i = 0; i < length; i += stride) values[i] = (int32_t)i;
        int64_t sum = 0;
        for (size_t i = 0; i < length; i += stride) sum += values[i];
        sink += sum;
    } else if (kind == 2) {
        size_t initial = length / 4;
        for (size_t i = 0; i < initial; i++) values[i] = (int32_t)i;
        int32_t *grown = realloc(values, length * sizeof(int32_t));
        if (grown == NULL) exit(3);
        values = grown;
        for (size_t i = initial; i < length; i++) values[i] = (int32_t)i;
        sink += values[length - 1];
        int32_t *shrunk = realloc(values, (length / 8 + 1) * sizeof(int32_t));
        if (shrunk == NULL) exit(4);
        values = shrunk;
    } else if (kind == 3) {
        int32_t *destination = plain_new(length);
        if (destination == NULL) exit(5);
        for (size_t i = 0; i < length; i++) values[i] = (int32_t)i;
        memcpy(destination, values, length * sizeof(int32_t));
        memmove(destination + 1, destination, (length - 1) * sizeof(int32_t));
        sink += destination[length - 1];
        free(destination);
    } else if (kind == 4) {
        typedef struct { int64_t left; int64_t right; } Pair;
        Pair *pairs = (Pair *)malloc(length * sizeof(Pair));
        if (pairs == NULL) exit(6);
        for (size_t i = 0; i < length; i++) {
            pairs[i].left = (int64_t)i;
            pairs[i].right = (int64_t)(i + 1);
        }
        int64_t sum = 0;
        for (size_t i = 0; i < length; i++) sum += pairs[i].left + pairs[i].right;
        sink += sum;
        free(pairs);
    } else {
        for (size_t allocation = 0; allocation < 64; allocation++) {
            size_t count = length / 64;
            if (count == 0) count = 1;
            int32_t *block = plain_new(count);
            if (block == NULL) exit(7);
            for (size_t i = 0; i < count; i++) block[i] = (int32_t)i;
            sink += block[count - 1];
            free(block);
        }
    }
    free(values);
}

static int bit_get(const BitmapArray *array, size_t index) {
    return (array->bits[index >> 3] >> (index & 7)) & 1;
}

static void bit_set(BitmapArray *array, size_t index) {
    array->bits[index >> 3] = (unsigned char)(array->bits[index >> 3] | (1u << (index & 7)));
}

static void bitmap_workload(int kind, size_t length) {
    BitmapArray array;
    array.length = length;
    array.data = plain_new(length);
    array.bits = (unsigned char *)calloc((length + 7) / 8, 1);
    if (array.data == NULL || array.bits == NULL) exit(8);
    if (kind == 0) {
        for (size_t i = 0; i < length; i++) {
            array.data[i] = (int32_t)(i * 3);
            bit_set(&array, i);
        }
        int64_t sum = 0;
        for (size_t i = 0; i < length; i++) sum += bit_get(&array, i) ? array.data[i] : 0;
        sink += sum;
    } else if (kind == 1) {
        size_t stride = length / 1024;
        if (stride == 0) stride = 1;
        for (size_t i = 0; i < length; i += stride) {
            array.data[i] = (int32_t)i;
            bit_set(&array, i);
        }
        int64_t sum = 0;
        for (size_t i = 0; i < length; i += stride) sum += bit_get(&array, i) ? array.data[i] : 0;
        sink += sum;
    } else if (kind == 2) {
        size_t initial = length / 4;
        for (size_t i = 0; i < initial; i++) {
            array.data[i] = (int32_t)i;
            bit_set(&array, i);
        }
        int32_t *grown = realloc(array.data, length * sizeof(int32_t));
        unsigned char *grown_bits = realloc(array.bits, (length + 7) / 8);
        if (grown == NULL || grown_bits == NULL) exit(9);
        array.data = grown;
        array.bits = grown_bits;
        for (size_t i = initial; i < length; i++) {
            array.data[i] = (int32_t)i;
            bit_set(&array, i);
        }
        sink += array.data[length - 1];
    } else if (kind == 3) {
        BitmapArray destination = array;
        destination.data = plain_new(length);
        destination.bits = (unsigned char *)malloc((length + 7) / 8);
        if (destination.data == NULL || destination.bits == NULL) exit(10);
        for (size_t i = 0; i < length; i++) {
            array.data[i] = (int32_t)i;
            bit_set(&array, i);
        }
        memcpy(destination.data, array.data, length * sizeof(int32_t));
        memcpy(destination.bits, array.bits, (length + 7) / 8);
        memmove(destination.data + 1, destination.data, (length - 1) * sizeof(int32_t));
        sink += destination.data[length - 1];
        free(destination.data);
        free(destination.bits);
    } else if (kind == 4) {
        typedef struct { int64_t left; int64_t right; } Pair;
        Pair *pairs = (Pair *)malloc(length * sizeof(Pair));
        unsigned char *bits = (unsigned char *)calloc((length + 7) / 8, 1);
        if (pairs == NULL || bits == NULL) exit(11);
        for (size_t i = 0; i < length; i++) {
            pairs[i].left = (int64_t)i;
            pairs[i].right = (int64_t)(i + 1);
            bits[i >> 3] = (unsigned char)(bits[i >> 3] | (1u << (i & 7)));
        }
        int64_t sum = 0;
        for (size_t i = 0; i < length; i++) {
            if ((bits[i >> 3] >> (i & 7)) & 1) sum += pairs[i].left + pairs[i].right;
        }
        sink += sum;
        free(pairs);
        free(bits);
    } else {
        for (size_t allocation = 0; allocation < 64; allocation++) {
            size_t count = length / 64;
            if (count == 0) count = 1;
            int32_t *block = plain_new(count);
            unsigned char *bits = (unsigned char *)calloc((count + 7) / 8, 1);
            if (block == NULL || bits == NULL) exit(12);
            for (size_t i = 0; i < count; i++) {
                block[i] = (int32_t)i;
                bits[i >> 3] = (unsigned char)(bits[i >> 3] | (1u << (i & 7)));
            }
            sink += block[count - 1];
            free(block);
            free(bits);
        }
    }
    free(array.data);
    free(array.bits);
}

static void range_insert(RangeArray *array, size_t start, size_t end) {
    if (start >= end) return;
    size_t position = 0;
    while (position < array->range_count && array->ranges[position].start < start) position++;
    if (position > 0 && array->ranges[position - 1].end >= start) {
        if (end > array->ranges[position - 1].end) array->ranges[position - 1].end = end;
        return;
    }
    if (position < array->range_count && end >= array->ranges[position].start) {
        array->ranges[position].start = start;
        if (end > array->ranges[position].end) array->ranges[position].end = end;
        return;
    }
    if (array->range_count < 2048) {
        memmove(&array->ranges[position + 1], &array->ranges[position],
                (array->range_count - position) * sizeof(Range));
        array->ranges[position].start = start;
        array->ranges[position].end = end;
        array->range_count++;
    }
}

static int range_has(const RangeArray *array, size_t index) {
    for (size_t i = 0; i < array->range_count; i++) {
        if (index >= array->ranges[i].start && index < array->ranges[i].end) return 1;
        if (array->ranges[i].start > index) break;
    }
    return 0;
}

static void range_workload(int kind, size_t length) {
    RangeArray array;
    memset(&array, 0, sizeof(array));
    array.length = length;
    array.data = plain_new(length);
    if (array.data == NULL) exit(13);
    if (kind == 0) {
        for (size_t i = 0; i < length; i++) array.data[i] = (int32_t)(i * 3);
        range_insert(&array, 0, length);
        int64_t sum = 0;
        for (size_t i = 0; i < length; i++) sum += range_has(&array, i) ? array.data[i] : 0;
        sink += sum;
    } else if (kind == 1) {
        size_t stride = length / 1024;
        if (stride == 0) stride = 1;
        for (size_t i = 0; i < length; i += stride) {
            array.data[i] = (int32_t)i;
            range_insert(&array, i, i + 1);
        }
        int64_t sum = 0;
        for (size_t i = 0; i < length; i += stride) sum += range_has(&array, i) ? array.data[i] : 0;
        sink += sum;
    } else if (kind == 2) {
        size_t initial = length / 4;
        for (size_t i = 0; i < initial; i++) array.data[i] = (int32_t)i;
        range_insert(&array, 0, initial);
        int32_t *grown = realloc(array.data, length * sizeof(int32_t));
        if (grown == NULL) exit(14);
        array.data = grown;
        for (size_t i = initial; i < length; i++) array.data[i] = (int32_t)i;
        range_insert(&array, initial, length);
        sink += array.data[length - 1];
    } else if (kind == 3) {
        RangeArray destination;
        memset(&destination, 0, sizeof(destination));
        destination.length = length;
        destination.data = plain_new(length);
        if (destination.data == NULL) exit(15);
        for (size_t i = 0; i < length; i++) array.data[i] = (int32_t)i;
        range_insert(&array, 0, length);
        memcpy(destination.data, array.data, length * sizeof(int32_t));
        destination.ranges[0] = array.ranges[0];
        destination.range_count = array.range_count;
        memmove(destination.data + 1, destination.data, (length - 1) * sizeof(int32_t));
        sink += destination.data[length - 1];
        free(destination.data);
    } else if (kind == 4) {
        typedef struct { int64_t left; int64_t right; } Pair;
        Pair *pairs = (Pair *)malloc(length * sizeof(Pair));
        if (pairs == NULL) exit(16);
        for (size_t i = 0; i < length; i++) {
            pairs[i].left = (int64_t)i;
            pairs[i].right = (int64_t)(i + 1);
        }
        range_insert(&array, 0, length);
        int64_t sum = 0;
        for (size_t i = 0; i < length; i++) {
            if (range_has(&array, i)) sum += pairs[i].left + pairs[i].right;
        }
        sink += sum;
        free(pairs);
    } else {
        for (size_t allocation = 0; allocation < 64; allocation++) {
            size_t count = length / 64;
            if (count == 0) count = 1;
            int32_t *block = plain_new(count);
            if (block == NULL) exit(17);
            RangeArray tracked;
            memset(&tracked, 0, sizeof(tracked));
            for (size_t i = 0; i < count; i++) block[i] = (int32_t)i;
            range_insert(&tracked, 0, count);
            sink += block[count - 1];
            free(block);
        }
    }
    free(array.data);
}

typedef void (*workload_fn)(int, size_t);

int main(void) {
    const size_t sizes[] = {1000, 100000, 1000000};
    const char *workloads[] = {"sequential", "sparse", "resize", "copy_move", "structs", "multi"};
    const workload_fn models[] = {plain_workload, bitmap_workload, range_workload};
    const char *names[] = {"untracked", "bitmap", "ranges"};
    printf("model,workload,size,milliseconds\n");
    for (int model = 0; model < 3; model++) {
        for (int workload = 0; workload < 6; workload++) {
            for (int size = 0; size < 3; size++) {
                double best = 1e30;
                for (int repeat = 0; repeat < 3; repeat++) {
                    double start = now_ms();
                    models[model](workload, sizes[size]);
                    double elapsed = now_ms() - start;
                    if (elapsed < best) best = elapsed;
                }
                printf("%s,%s,%zu,%.4f\n", names[model], workloads[workload], sizes[size], best);
            }
        }
    }
    fprintf(stderr, "sink=%lld\n", (long long)sink);
    return 0;
}
