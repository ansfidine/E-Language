#!/usr/bin/env python3
"""Development-only registry architecture prototype for DO025 A8.

Compares the production-style linear identity registry with hash-indexed and
generation-indexed slot models. This is a simulation, not a production
replacement. It preserves identity lookup, duplicate detection and stale
generation rejection while measuring time and approximate memory.
"""

import time
import tracemalloc

COUNTS = [1, 10, 100, 1000, 10000]
LOOKUPS = 10


class LinearRegistry:
    def __init__(self):
        self.entries = []

    def insert(self, identity):
        if any(entry[0] == identity for entry in self.entries):
            raise ValueError("duplicate identity")
        self.entries.append((identity, identity))

    def lookup(self, identity):
        for entry in self.entries:
            if entry[0] == identity:
                return entry[1]
        raise KeyError(identity)

    def remove(self, identity):
        for index, entry in enumerate(self.entries):
            if entry[0] == identity:
                self.entries.pop(index)
                return
        raise KeyError(identity)

    def memory(self):
        return len(self.entries) * 16


class HashRegistry:
    def __init__(self):
        self.entries = {}

    def insert(self, identity):
        if identity in self.entries:
            raise ValueError("duplicate identity")
        self.entries[identity] = identity

    def lookup(self, identity):
        return self.entries[identity]

    def remove(self, identity):
        del self.entries[identity]

    def memory(self):
        # Approximate CPython dict entry plus key/value references.
        return len(self.entries) * 104


class GenerationRegistry:
    def __init__(self):
        self.slots = []

    def insert(self, identity):
        for index, slot in enumerate(self.slots):
            if slot is not None and slot[0] == identity:
                raise ValueError("duplicate identity")
            if slot is None:
                self.slots[index] = (identity, 0, identity)
                return
        self.slots.append((identity, 0, identity))

    def lookup(self, identity):
        for slot in self.slots:
            if slot is not None and slot[1] == 0 and slot[0] == identity:
                return slot[2]
        raise KeyError(identity)

    def remove(self, identity):
        for index, slot in enumerate(self.slots):
            if slot is not None and slot[1] == 0 and slot[0] == identity:
                self.slots[index] = (identity, 1, None)
                return
        raise KeyError(identity)

    def memory(self):
        return len(self.slots) * 24


def exercise(registry, count):
    identity = 0x1000
    tracemalloc.start()
    start = time.perf_counter()
    for _ in range(count):
        registry.insert(identity)
        identity += 1
    inserted = time.perf_counter()
    model = registry.memory()
    state = 1
    for _ in range(count * LOOKUPS):
        state = (state * 6364136223846793005 + 1) & 0xFFFFFFFFFFFFFFFF
        registry.lookup(0x1000 + state % count)
    looked_up = time.perf_counter()
    for _ in range(count):
        registry.remove(0x1000 + _)
    removed = time.perf_counter()
    _, peak = tracemalloc.get_traced_memory()
    tracemalloc.stop()
    return inserted - start, looked_up - inserted, removed - looked_up, peak, model


def main():
    print("registry\tcount\tinsert_ms\tlookup10x_ms\tremove_ms\tpeak_bytes\tmodel_bytes")
    for name, constructor in [
        ("linear", LinearRegistry),
        ("hash", HashRegistry),
        ("generation", GenerationRegistry),
    ]:
        for count in COUNTS:
            registry = constructor()
            insert, lookup, remove, peak, model = exercise(registry, count)
            print(
                f"{name}\t{count}\t{insert * 1000:.3f}\t{lookup * 1000:.3f}\t"
                f"{remove * 1000:.3f}\t{peak}\t{model}"
            )

    # Failure behavior: duplicate identity and stale generation slot.
    for name, registry in [
        ("linear", LinearRegistry()),
        ("hash", HashRegistry()),
        ("generation", GenerationRegistry()),
    ]:
        registry.insert(7)
        try:
            registry.insert(7)
        except ValueError:
            duplicate = "rejected"
        else:
            duplicate = "accepted"
        registry.remove(7)
        try:
            registry.lookup(7)
        except KeyError:
            stale = "rejected"
        else:
            stale = "accepted"
        print(f"failure\t{name}\tduplicate={duplicate}\tstale={stale}")


if __name__ == "__main__":
    main()
