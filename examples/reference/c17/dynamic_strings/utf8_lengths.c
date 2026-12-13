#include <stdio.h>

int main(void) {
    static const unsigned char bonjour[] = "Bonjour";
    static const unsigned char cafe[] = { 0x63, 0x61, 0x66, 0xC3, 0xA9 };
    static const unsigned char chinese[] = { 0xE4, 0xB8, 0xAD, 0xE6, 0x96, 0x87 };
    static const unsigned char arabic[] = {
        0xD9, 0x85, 0xD8, 0xB1, 0xD8, 0xAD, 0xD8, 0xA8, 0xD8, 0xA7
    };
    static const unsigned char emoji[] = { 0xF0, 0x9F, 0x98, 0x80 };
    printf("%zu\n", sizeof(bonjour) - 1);
    printf("%zu\n", sizeof(cafe));
    printf("%zu\n", sizeof(chinese));
    printf("%zu\n", sizeof(arabic));
    printf("%zu\n", sizeof(emoji));
    return 0;
}
