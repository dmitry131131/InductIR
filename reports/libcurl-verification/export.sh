set -eu
src=curl-8.14.1
sea_inc="$(dirname "$(dirname "$(command -v sea)")")/include"
for unit in escape easy curlx/warnless curlx/strparse; do
    clang -O1 -Xclang -disable-llvm-passes -fno-discard-value-names -DHAVE_CONFIG_H -DBUILDING_LIBCURL -Iconfig/lib -I"$src/include" -I"$src/lib" -emit-llvm -c "$src/lib/$unit.c" -o "${unit##*/}.bc"
done
clang -O1 -Xclang -disable-llvm-passes -fno-discard-value-names -I"$src/include" -I"$sea_inc" -emit-llvm -c unescape.c -o harness.bc
llvm-link harness.bc escape.bc easy.bc warnless.bc strparse.bc -o all.bc
opt -internalize -internalize-public-api-list=main -globaldce -globalopt -globaldce -O1 all.bc -o linked.bc
sea fe -m64 -O0 linked.bc -o normalized.bc > frontend.log 2>&1
sea horn --step=small normalized.bc --oll normalized.ll -o unescape.smt2 > export.log 2>&1
