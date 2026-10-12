#!/usr/bin/env sh
# Builds a release tarball that bundles yt-dlp and ffmpeg next to reindeer, so
# users need nothing installed beyond the desktop itself.
#
# Usage: scripts/package-linux.sh <path-to-yt-dlp> <path-to-ffmpeg>
set -eu

if [ "$#" -ne 2 ]; then
    echo "usage: $0 <path-to-yt-dlp> <path-to-ffmpeg>" >&2
    exit 2
fi
yt_dlp=$1
ffmpeg=$2

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
name="reindeer-$version-linux-x86_64"
out="dist/$name"

cargo build --release

rm -rf "$out"
mkdir -p "$out"
cp target/release/reindeer "$out/reindeer"
cp "$yt_dlp" "$out/yt-dlp"
cp "$ffmpeg" "$out/ffmpeg"
cp README.md LICENSE THIRD-PARTY-NOTICES.md "$out/"
chmod +x "$out/reindeer" "$out/yt-dlp" "$out/ffmpeg"

tar -C dist -czf "dist/$name.tar.gz" "$name"
echo "wrote dist/$name.tar.gz"
