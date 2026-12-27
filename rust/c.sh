#!/bin/sh
# cargo con el compilador en la ruta: ./c.sh test, ./c.sh build --release…
L=$(ls -d "$HOME"/AppData/Local/Microsoft/WinGet/Packages/MartinStorsjo.LLVM-MinGW.UCRT*/llvm-mingw*/bin | tail -1)
export PATH="$HOME/.cargo/bin:$L:$PATH"
# Lo que se publica no lleva dentro las rutas de este equipo.
case " $* " in *" --release "*)
    export CARGO_ENCODED_RUSTFLAGS="$(printf '%s\037%s\037%s' -C target-feature=+crt-static "--remap-path-prefix=$(cygpath -w "$HOME")=~")";;
esac
exec cargo +stable-x86_64-pc-windows-gnullvm "$@"
