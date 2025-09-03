#include <stdio.h>

extern int meaning_of_life();

int main(void)
{
    int meaning = meaning_of_life();
    printf("hello, world, from example/src/main.c (linked lib: %d)\n", meaning);

    return 0;
}
