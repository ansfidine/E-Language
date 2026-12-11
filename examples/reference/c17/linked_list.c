/* Pedagogical traditional C17 equivalent of examples/{en,fr}/linked_list.e.
 * Hand-written documentation, not compiler-generated C17.
 *
 * Build: cc -std=c17 -Wall -Wextra -Werror -pedantic linked_list.c -o linked_list
 */
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

typedef struct Node {
    int32_t value;
    struct Node *next;
} Node;

Node *createNode(int32_t value) {
    Node *ptr = malloc(sizeof *ptr);
    if (ptr != NULL) {
        ptr->value = value;
        ptr->next = NULL;
    }
    return ptr;
}

void freeList(Node *head) {
    Node *current = head;
    while (current != NULL) {
        Node *next = current->next;
        free(current);
        current = next;
    }
}

int main(void) {
    Node *head = createNode(10);
    if (head == NULL) {
        return 1;
    }

    Node *second = createNode(20);
    if (second == NULL) {
        freeList(head);
        return 1;
    }
    head->next = second;

    Node *last = createNode(30);
    if (last == NULL) {
        freeList(head);
        return 1;
    }
    second->next = last;

    Node *current = head;
    while (current != NULL) {
        printf("%" PRId32 "\n", current->value);
        current = current->next;
    }

    freeList(head);
    head = NULL;
    second = NULL;
    last = NULL;
    return 0;
}
