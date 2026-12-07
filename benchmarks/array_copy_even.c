#include <limits.h>
#include <stdint.h>
#include <stdlib.h>

#include <seahorn/seahorn.h>

extern int nd_int(void);

int main(void) {
    int n = nd_int();

    if (n <= 0 || n > INT_MAX / 2 || (size_t)n > SIZE_MAX / (2 * sizeof(int))) {
        return 0;
    }

    size_t input_count = 2 * (size_t)n;
    int *src = malloc(input_count * sizeof(*src));
    int *dst = malloc((size_t)n * sizeof(*dst));

    if (src == NULL || dst == NULL) {
        free(src);
        free(dst);
        return 0;
    }

    for (size_t i = 0; i < input_count; ++i) {
        src[i] = nd_int();
    }

    for (int i = 0; i < n; ++i) {
        dst[i] = src[2 * i];
    }

    for (int i = 0; i < n; ++i) {
        sassert(dst[i] == src[2 * i]);
    }

    free(src);
    free(dst);
    return 0;
}
