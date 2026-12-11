import base64
import ctypes as C
from pathlib import Path
lib=C.CDLL(str(Path("libb64.dylib").resolve()))
class State(C.Structure):
    _fields_=[("step", C.c_int),("result",C.c_char),("stepcount",C.c_int)]
lib.base64_encode_block.argtypes=[C.c_void_p,C.c_int,C.c_void_p,C.POINTER(State)]
lib.base64_encode_blockend.argtypes=[C.c_void_p,C.POINTER(State)]
lib.base64_init_encodestate.argtypes=[C.POINTER(State)]
tested=0
for data in [bytes(512), bytes((i*71+29)%256 for i in range(512))]:
    src=C.create_string_buffer(data)
    for n in range(486):
        raw=base64.b64encode(data[:n])
        wraps=n//54
        expected=b''.join(raw[i*72:(i+1)*72]+b'\n' for i in range(wraps))+raw[wraps*72:]+b'\n'
        for cut in range(n+1):
            state=State()
            lib.base64_init_encodestate(C.byref(state))
            out=C.create_string_buffer(704)
            a=lib.base64_encode_block(src,cut,out,C.byref(state))
            b=lib.base64_encode_block(C.byref(src,cut),n-cut,C.byref(out,a),C.byref(state))
            e=lib.base64_encode_blockend(C.byref(out,a+b),C.byref(state))
            assert a+b+e==len(expected) and out.raw[:a+b+e]==expected,(n,cut)
            tested+=1
print(f'{tested} checks passed, n=0..485, all cuts, two payloads, byte-for-byte reference comparison')
