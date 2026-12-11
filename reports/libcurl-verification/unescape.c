#include <curl/curl.h>
#include <seahorn/seahorn.h>

extern int nd_int(void);

int main(void)
{
    char input[512];
    int length = nd_int();
    int written = 0;
    assume(length >= 1 && length <= 512);

    for (int i = 0; i < length; ++i) {
        input[i] = (char)nd_int();
    }

    char *result = curl_easy_unescape(NULL, input, length, &written);

    if (result != NULL) {
        int twice_written = 0;
        char *twice = curl_easy_unescape(NULL, result, written, &twice_written);

        if (twice != NULL) {
            sassert(9LL * twice_written >= length);
            curl_free(twice);
        }

        curl_free(result);
    }

    return 0;
}
