@lang en;
#include<memory.eh>

struct Node {
    integer value;
    Pointer<Node> next;
}

function Pointer<Node> createNode(integer value) {
    define Pointer<Node> ptr = MemoryAllocate<Node>(1);

    if (ptr != null) {
        PointerValue(ptr).value = value;
        PointerValue(ptr).next = null;
    }

    return ptr;
}

function void freeList(Pointer<Node> head) {
    define Pointer<Node> current = head;

    while (current != null) {
        define Pointer<Node> next = PointerValue(current).next;

        MemoryFree(current);

        current = next;
    }
}

function main() {
    define Pointer<Node> head = createNode(10);

    if (head == null) { return 1; }

    define Pointer<Node> second = createNode(20);

    if (second == null) {
        freeList(head);
        return 1;
    }

    PointerValue(head).next = second;

    define Pointer<Node> last = createNode(30);

    if (last == null) {
        freeList(head);
        return 1;
    }

    PointerValue(second).next = last;

    define Pointer<Node> current = head;

    while (current != null) {
        display PointerValue(current).value;

        current = PointerValue(current).next;
    }

    freeList(head);

    head = null;
    second = null;
    last = null;

    return 0;
}
