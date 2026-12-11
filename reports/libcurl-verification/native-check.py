import ctypes as C
from pathlib import Path
from urllib.parse import unquote_to_bytes

lib = C.CDLL(str(Path("libunescape.dylib").resolve()))
lib.curl_easy_unescape.argtypes = [C.c_void_p, C.c_void_p, C.c_int, C.POINTER(C.c_int)]
lib.curl_easy_unescape.restype = C.c_void_p
lib.curl_free.argtypes = [C.c_void_p]
lib.curl_free.restype = None

def decode(payload):
    written = C.c_int(-1)
    result = lib.curl_easy_unescape(None, payload, len(payload), C.byref(written))
    assert result
    try:
        expected = unquote_to_bytes(payload)
        assert written.value == len(expected)
        assert C.string_at(result, written.value) == expected
        return C.string_at(result, written.value)
    finally:
        lib.curl_free(result)

def check(payload):
    once = decode(payload)
    assert once
    twice = decode(once)
    assert 9 * len(twice) >= len(payload)
    return twice

assert check(b'%25%34%31') == b'A'
for first in range(256):
    for second in range(256):
        check(bytes((0x25, first, second)))

pattern = b'%00%aF%Z9\x00%%41%+x%a%'
for length in range(1, 513):
    check((pattern * (length // len(pattern) + 1))[:length])
print('66049 inputs passed two byte-for-byte reference checks and the 9:1 bound. The 9-byte boundary case decoded to one byte.')
