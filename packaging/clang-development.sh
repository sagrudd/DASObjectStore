# Native package preflight requires GNU readelf (binutils), clang, its resource
# headers and a development library. For split prefixes outside clang's search,
# supply LIBCLANG_PATH explicitly.
das_libclang_major() {
  if [[ $1 =~ ^libclang-([0-9]+)\.so(\.[0-9]+)*$ ||
        $1 =~ ^libclang\.so\.([0-9]+)(\.[0-9]+)*$ ]]; then
    printf '%s\n' "${BASH_REMATCH[1]}"
  fi
}

# Print the exact Linux development library to pass to clang-sys.
das_clang_development_library() {
  local version major resource leaf name candidate resolved input
  local header dynamic soname file_major soname_major
  local -a candidates=()
  command -v readelf >/dev/null || { echo "GNU readelf (binutils) is required" >&2; return 1; }
  version=$(clang --version) || return 1
  [[ $version =~ clang[[:space:]]version[[:space:]]([0-9]+) ]] || return 1
  major=${BASH_REMATCH[1]}
  resource=$(clang -print-resource-dir) || return 1
  leaf=${resource##*/}
  [[ $resource = /* && ${leaf%%.*} == "$major" &&
     -f $resource/include/stdarg.h && -f $resource/include/stddef.h ]] || {
    echo "Missing matching clang $major resource headers in $resource/include" >&2
    return 1
  }

  if [[ -v LIBCLANG_PATH ]]; then
    input=$LIBCLANG_PATH
    [[ $input = /* ]] || { echo "LIBCLANG_PATH must be absolute" >&2; return 1; }
    if [[ -d $input ]]; then
      candidates=("$input/libclang-$major.so" "$input/libclang.so")
    else
      candidates=("$input")
    fi
  else
    # Ask the selected compiler for its distro's linker search paths.
    for name in "libclang-$major.so" libclang.so; do
      candidate=$(clang "-print-file-name=$name") || return 1
      [[ $candidate != /* ]] || candidates+=("$candidate")
    done
    candidates+=("${resource%/clang/*}/libclang-$major.so" "${resource%/clang/*}/libclang.so")
  fi

  for candidate in "${candidates[@]}"; do
    name=${candidate##*/}
    [[ $name == libclang.so || $name == "libclang-$major.so" ]] || continue
    [[ -f $candidate && -r $candidate ]] || continue
    resolved=$(readlink -f -- "$candidate") || continue
    # An archive can contain ELF members. Check the outer file before readelf.
    [[ $(od -An -N4 -tx1 -- "$resolved" | tr -d ' \n') == 7f454c46 ]] || continue
    header=$(LC_ALL=C readelf -hW -- "$resolved") || continue
    [[ $header =~ Type:[[:space:]]+DYN[[:space:]] ]] || continue
    dynamic=$(LC_ALL=C readelf -dW -- "$resolved") || continue
    [[ ! $dynamic =~ FLAGS_1[^$'\n']*PIE ]] || continue
    soname=$(sed -n 's/.*(SONAME).*\[\([^]]*\)\].*/\1/p' <<< "$dynamic")
    file_major=$(das_libclang_major "${resolved##*/}")
    soname_major=$(das_libclang_major "$soname")
    [[ -z $soname || $soname == libclang.so || -n $soname_major ]] || continue
    [[ -z $file_major || $file_major == "$major" ]] || continue
    [[ -z $soname_major || $soname_major == "$major" ]] || continue
    [[ $file_major == "$major" || $soname_major == "$major" ]] || continue
    # Parse the selected resource headers and link the selected file. Never run the result.
    if clang -nostdinc -isystem "$resource/include" -x c - -x none "$candidate" -o /dev/null <<'C'
#include <stdarg.h>
#include <stddef.h>
extern void clang_disposeIndex(void *);
int main(void) { clang_disposeIndex(NULL); return 0; }
C
    then
      printf '%s\n' "$candidate"
      return 0
    fi
  done
  echo "No linkable libclang development file for clang $major in the selected location" >&2
  return 1
}
