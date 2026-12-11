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
        sassert(((unsigned)(length - written) & 1u) == 0);
        curl_free(result);
    }

    return 0;
}
