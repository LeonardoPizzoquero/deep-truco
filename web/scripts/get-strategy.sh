#!/usr/bin/env bash
# Download the first round of all 144 scores (73 MB) from the release and write it to web/public/first.
set -euo pipefail
cd "$(dirname "$0")/.."

tag=v0.1.0 sum=d8440e81081c02fa12a74992ddc418de4734bb43d60d103f33c53aa062929db0
url="https://github.com/LeonardoPizzoquero/deep-truco/releases/download/$tag/first-round.tar"
if [ "$(cat public/first/version 2>/dev/null)" = "$sum" ]; then exit 0; fi
file="$(mktemp)"
trap 'rm -f "$file"' EXIT
curl --proto '=https' --retry 3 -sSfL -o "$file" "$url"
echo "$sum  $file" | sha256sum --check --quiet
mkdir -p public/first
tar -xf "$file" -C public/first
echo "$sum" > public/first/version
