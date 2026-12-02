#!/usr/bin/env bash
set -euo pipefail
BIN="$1" LIBDIR="$2"
mkdir -p "$LIBDIR"
DLOPENED="libwayland-client.so.0 libwayland-egl.so.1 libwayland-cursor.so.0 libxkbcommon.so.0 libxkbcommon-x11.so.0 libxcb.so.1 libxcb-xkb.so.1"
EXCLUDE='^(linux-vdso|ld-linux|libc|libm|libdl|libpthread|librt|libresolv|libutil|libgcc_s|libstdc\+\+|libGL|libGLX|libGLdispatch|libEGL|libOpenGL|libvulkan|libgbm|libdrm|libnvidia|libX11|libX11-xcb)\.so'
LDCONFIG="$(command -v ldconfig || echo /sbin/ldconfig)"
resolve() { "$LDCONFIG" -p | awk -v n="$1" '$1==n && /x86-64/ {print $NF}' | head -n1 || true; }
declare -A seen
queue=()
for n in $(ldd "$BIN" | awk '/=>/ {print $1}') $DLOPENED; do queue+=("$n"); done
while [ ${#queue[@]} -gt 0 ]; do
  n="${queue[0]}"; queue=("${queue[@]:1}")
  [ -n "${seen[$n]:-}" ] && continue
  seen[$n]=1
  [[ "$n" =~ $EXCLUDE ]] && continue
  src="$(resolve "$n")"
  [ -n "$src" ] || { echo "bundle-libs: $n not found on build host" >&2; exit 1; }
  install -m644 "$(readlink -f "$src")" "$LIBDIR/$n"
  for d in $(ldd "$src" | awk '/=>/ {print $1}'); do queue+=("$d"); done
done
if command -v patchelf >/dev/null; then
  patchelf --set-rpath '$ORIGIN/../lib' "$BIN"
  for f in "$LIBDIR"/*.so*; do patchelf --set-rpath '$ORIGIN' "$f"; done
fi
ls "$LIBDIR"
