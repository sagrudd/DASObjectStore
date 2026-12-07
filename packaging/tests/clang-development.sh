#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
source "$root/packaging/clang-development.sh"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export fixture="$tmp/tool chain" PATH="$tmp:$PATH"
resource="$fixture/lib/clang/19"
export libdir="$fixture/lib64"
lib="$libdir/libclang-19.so"
mkdir -p "$resource/include" "$libdir"
touch "$resource/include/"{stdarg,stddef}.h
make_elf() { printf 'void clang_disposeIndex(void *p) {(void)p;}\n' | cc -shared -fPIC -x c - -Wl,-soname,"$1" -o "$2"; }
make_elf libclang.so.19 "$lib"
cat > "$tmp/clang" <<'STUB'
#!/usr/bin/env bash
set -eu
case "$1" in
  --version) echo 'Debian clang version 19.1.7' ;;
  -print-resource-dir) echo "${test_resource:-$fixture/lib/clang/19}" ;;
  -print-file-name=*) echo "$libdir/${1#*=}" ;;
  -nostdinc)
    [[ "$3" == "$fixture/lib/clang/19/include" && -f "${9}" &&
       "${11}" == /dev/null ]] || exit 1
    grep -F 'clang_disposeIndex(NULL)' >/dev/null
    ;;
  *) exit 1 ;;
esac
STUB
# Probe invocation: -nostdinc -isystem DIR -x c - -x none LIB -o /dev/null
chmod +x "$tmp/clang"
unset LIBCLANG_PATH
[[ $(das_clang_development_library) == "$lib" ]]
[[ $(LIBCLANG_PATH="$libdir" das_clang_development_library) == "$lib" ]]
[[ $(LIBCLANG_PATH="$lib" das_clang_development_library) == "$lib" ]]
refuse() { if "$@" >/dev/null 2>&1; then echo 'unexpected acceptance' >&2; exit 1; fi; }
LIBCLANG_PATH="$tmp/missing" refuse das_clang_development_library
mv "$lib" "$lib.19"
refuse das_clang_development_library
LIBCLANG_PATH="$lib.19" refuse das_clang_development_library
mv "$lib.19" "$lib"
# Real ELF metadata, inert compiler probe; none of the fixtures is executed.
mkdir "$tmp/candidates"
candidate="$tmp/candidates/libclang.so"
for wrong in libclang-18.so.1 libclang.so.18.1; do
  cp "$lib" "$tmp/candidates/$wrong"
  ln -sf "$wrong" "$candidate"
  LIBCLANG_PATH="$candidate" refuse das_clang_development_library
done
rm "$candidate"
make_elf libclang.so.18 "$candidate"
LIBCLANG_PATH="$candidate" refuse das_clang_development_library
printf 'INPUT(%s)\n' "$lib" > "$candidate"
LIBCLANG_PATH="$candidate" refuse das_clang_development_library
rm "$candidate"
ar cr "$candidate" "$lib"
LIBCLANG_PATH="$candidate" refuse das_clang_development_library
rm "$candidate"
printf 'int fixture;' | cc -c -x c - -o "$candidate"
LIBCLANG_PATH="$candidate" refuse das_clang_development_library
make_elf libclang.so.19 "$candidate"
[[ $(LIBCLANG_PATH="$candidate" das_clang_development_library) == "$candidate" ]]
rm "$resource/include/stdarg.h"
refuse das_clang_development_library
mkdir -p "$fixture/lib/clang/18/include"
touch "$fixture/lib/clang/18/include/"{stdarg,stddef}.h
test_resource="$fixture/lib/clang/18" refuse das_clang_development_library

# Both real wrappers must stop before Cargo or other packaging prerequisites.
printf '#!/bin/sh\ntouch "$fixture/cargo-ran"\nexit 97\n' > "$tmp/cargo"
chmod +x "$tmp/cargo"
for wrapper in debian/build-deb rpm/build-rpm; do
  if bash "$root/packaging/$wrapper.sh" >"$tmp/out" 2>&1; then exit 1; fi
  grep -F 'Missing matching clang 19 resource headers' "$tmp/out" >/dev/null
  [[ ! -e "$fixture/cargo-ran" ]]
done
echo 'PASS: split lib64/resource paths, explicit file/directory and matching ELF SONAME'
echo 'PASS: both resolved major mismatches, SONAME mismatch, linker script, archive and relocatable object refused'
echo 'PASS: runtime-only names, invalid explicit path, missing/mismatched resource headers and both wrapper early exits'
