#include <stdint.h>

#include <seahorn/seahorn.h>

extern int nd_int(void);

int main(void) {
    int limit = nd_int();
    int slot = nd_int();
    int64_t position = 0;

    while (position < limit) {
        position += 7;
    }

    sassert(position != 7 * (int64_t)slot + 3);
    return 0;
}
