#!/usr/bin/env bash
# Tests a runtime zip in a clean container, with only the packages a user needs:
#   docker run --rm -v "$PWD/engine/scripts/linux-runtime/test.sh:/test.sh:ro" -v "$PWD/out:/out:ro" debian:12 bash /test.sh
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
. /etc/os-release
echo "== $PRETTY_NAME, $(ldd --version | head -1)"

# What the runtime needs, then what only this test needs.
apt-get update -qq
apt-get install -y -qq --no-install-recommends libstdc++6 libgomp1 libvulkan1 > /dev/null
dpkg-query -W libc6 libstdc++6 libgomp1 libvulkan1
apt-get install -y -qq --no-install-recommends curl unzip > /dev/null

mkdir /rt
unzip -q /out/*-vulkan.zip -d /rt
cd /rt

echo "== ldd"
missing=$(for f in sd-server sd-cli *.so; do ldd "$f" 2>&1 | grep -E "not found|not a dynamic" | sed "s/^/$f: /" || true; done)
[ -z "$missing" ] || { echo "$missing"; exit 1; }
echo "nothing missing in $(ls sd-server sd-cli *.so | wc -l) files"

for exe in sd-server sd-cli; do
  echo "== $exe --help"
  ./$exe --help > /tmp/help.txt
  head -5 /tmp/help.txt
  echo "($(wc -l < /tmp/help.txt) lines, exit 0)"
done
./sd-cli --version

echo "== sd-server without a model"
mkdir /models
./sd-server --listen-ip 127.0.0.1 --listen-port 8421 --model-dir /models > /tmp/server.txt 2>&1 &
pid=$!
for _ in $(seq 40); do
  curl -s -o /dev/null http://127.0.0.1:8421/ && break
  kill -0 $pid || { cat /tmp/server.txt; exit 1; }
  sleep 0.25
done
for path in / /v1/models; do
  curl -sS --fail -o /tmp/body -w "GET $path: HTTP %{http_code}, %{content_type}, %{size_download} bytes\n" "http://127.0.0.1:8421$path"
done
head -c 300 /tmp/body; echo
kill $pid
echo "== log"; head -20 /tmp/server.txt
# The Vulkan library has to load and open a device. Mesa's software driver stands in for a GPU here; ggml
# only uses a CPU device when it's named explicitly.
echo "== Vulkan, with a software driver"
apt-get install -y -qq --no-install-recommends mesa-vulkan-drivers > /dev/null
GGML_VK_VISIBLE_DEVICES=0 ./sd-cli --list-devices > /tmp/devices.txt 2>&1
cat /tmp/devices.txt
grep -q "^Vulkan0" /tmp/devices.txt

echo "== passed on $PRETTY_NAME"
