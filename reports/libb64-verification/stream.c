#include <b64/cencode.h>
#include <seahorn/seahorn.h>

extern int nd_int(void);

int main(void)
{
    char input[512], output[704];
    base64_encodestate state;
    int lines = nd_int(), groups = nd_int(), tail = nd_int();
    int cut = nd_int();

    assume(lines >= 0 && lines <= 8);
    assume(groups >= 0 && groups < 18);
    assume(tail >= 0 && tail < 3);
    int n = 54 * lines + 3 * groups + tail;
    assume(cut >= 0 && cut <= n);

    for (int i = 0; i < n; ++i) {
        input[i] = (char)nd_int();
    }

    base64_init_encodestate(&state);
    int first = base64_encode_block(input, cut, output, &state);
    int second = base64_encode_block(input + cut, n - cut, output + first, &state);
    int end = base64_encode_blockend(output + first + second, &state);
    sassert(first + second + end == 73 * lines + 4 * groups + (tail ? 4 : 0) + 1);
    return 0;
}
