#!/usr/bin/env bash
# Runs inside the image built from the Dockerfile here: builds /src and writes the zip and its sha256 to /out.
set -euo pipefail
# Checked before the long compile: the folder has to be there and writable to receive the zip.
mkdir -p /out && touch /out/.write-test && rm /out/.write-test || { echo "Can't write to /out. Run with -v <folder>:/out." >&2; exit 1; }
cd /src

# Upstream's flags for its Linux Vulkan zip: every CPU variant is its own library, picked at run time.
cmake -S . -B build -DSD_BUILD_SHARED_LIBS=ON -DSD_VULKAN=ON -DGGML_NATIVE=OFF -DSD_BUILD_SHARED_GGML_LIB=ON \
  -DGGML_BACKEND_DL=ON -DGGML_CPU_ALL_VARIANTS=ON -DCMAKE_BUILD_WITH_INSTALL_RPATH=ON -DCMAKE_INSTALL_RPATH='$ORIGIN' \
  -DVulkan_GLSLC_EXECUTABLE="$VULKAN_SDK/bin/glslc" \
  -DSD_OPENSSL=ON -DOPENSSL_USE_STATIC_LIBS=TRUE -DCMAKE_REQUIRE_FIND_PACKAGE_OpenSSL=TRUE
cmake --build build -j "${JOBS:-$(nproc)}"
bash scripts/ci-vulkan.sh check build build/bin/libggml-vulkan.so

# The newest symbols Ubuntu 22.04 and Debian 12 both have: glibc 2.35, libstdc++ 3.4.30.
newest() { objdump -T build/bin/sd-* build/bin/*.so | grep -oE "\b$1_[0-9.]+" | sort -Vu | tail -1; }
for limit in GLIBC_2.35 GLIBCXX_3.4.30; do
  found=$(newest "${limit%%_*}")
  echo "newest ${limit%%_*} symbol: $found (limit $limit)"
  if [ "$(printf '%s\n' "$found" "$limit" | sort -V | tail -1)" != "$limit" ]; then
    echo "The build needs $found, which is newer than $limit." >&2
    exit 1
  fi
done

# Upstream's layout: everything flat, library links as real files, licences as .txt.
pack=$(mktemp -d)
cp -L build/bin/* start-server.sh start-server.bat "$pack/"
cp LICENSE "$pack/stable-diffusion.cpp.txt"
cp ggml/LICENSE "$pack/ggml.txt"
cp thirdparty/libwebm/LICENSE.TXT "$pack/libwebm.txt"
cp thirdparty/libwebp/COPYING "$pack/libwebp.txt"
cat /usr/share/doc/libssl-dev/copyright /usr/share/common-licenses/Apache-2.0 > "$pack/openssl.txt"
# Compiled in, but missing from upstream's zip.
cp thirdparty/oniguruma/COPYING "$pack/oniguruma.txt"
cp thirdparty/utf8proc/LICENSE.md "$pack/utf8proc.txt"
cp thirdparty/LICENSE.darts_clone.txt "$pack/darts-clone.txt"
tr -d '\r' < /header-libraries.txt > "$pack/header-libraries.txt" # a Windows checkout may add CRs
web=examples/server/frontend
{
  echo "The web page inside sd-server (sdcpp-webui) and the packages bundled into it."
  pnpm --ignore-workspace -C "$web" list --prod --depth Infinity --parseable | sort -u | while read -r dir; do
    printf '\n==== %s\n\n' "$(node -p 'const p = require(process.argv[1] + "/package.json"); p.name + " " + p.version' "$dir")"
    cat "$dir"/LICENSE*
  done
} > "$pack/sdcpp-webui.txt"

# Fixed modes, times and order, so the same inputs give the same zip.
chmod 644 "$pack"/*
chmod 755 "$pack"/sd-* "$pack"/*.so* "$pack/start-server.sh"
commit=$(git rev-parse HEAD)
name="sd-master-${commit:0:7}-bin-Linux-Ubuntu-22.04-x86_64-vulkan.zip"
find "$pack" -type f -exec touch -d "@$(git log -1 --format=%ct)" {} +
rm -f "/out/$name"
(cd "$pack" && find . -type f -printf '%P\n' | LC_ALL=C sort | TZ=UTC zip -q -X -9 "/out/$name" -@)
(cd /out && sha256sum "$name" | tee "$name.sha256")
