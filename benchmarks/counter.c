#include <seahorn/seahorn.h>

extern int nd_int(void);

int main(void) {
    int limit = nd_int();

    if (limit < 0 || limit > 10) {
        return 0;
    }

    int i = 0;

    while (i < limit) {
        ++i;
    }

#ifdef INDUCTIR_BUG
    sassert(i < limit);
#else
    sassert(i == limit);
#endif

    return 0;
}
