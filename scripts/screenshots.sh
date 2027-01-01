#!/usr/bin/env bash
# Downloads each entry's `screenshot` URL and saves a still WebP, at most 1200px wide, as
# data/screenshots/<slug>.webp. Skips entries that already have one; pass --force to redo them, or
# slugs to limit the run. Needs curl, ffmpeg and cwebp (from libwebp). The images are stored
# with Git LFS.
#
# For animated GIFs and videos, ffmpeg's thumbnail filter picks a representative frame rather
# than the first, which is often blank or a title card.
set -euo pipefail

cd "$(dirname "$0")/.."
out=data/screenshots
mkdir -p "$out"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

force=false
if [[ ${1:-} == --force ]]; then
  force=true
  shift
fi

if (($# > 0)); then
  files=()
  for slug in "$@"; do files+=("data/entries/$slug.toml"); done
else
  files=(data/entries/*.toml)
fi

# Downloads to $tmp/source, retrying once. raw.githubusercontent.com serves Git LFS files as
# their pointers, so those are fetched again from media.githubusercontent.com.
download() {
  local url=$1
  curl --fail --silent --show-error --location --retry 1 --max-time 180 \
    --output "$tmp/source" "$url" || return 1
  if [[ $(head -c 40 "$tmp/source" | tr -d '\0') == 'version https://git-lfs'* ]]; then
    url=${url/raw.githubusercontent.com/media.githubusercontent.com\/media}
    curl --fail --silent --show-error --location --retry 1 --max-time 180 \
      --output "$tmp/source" "$url" || return 1
  fi
}

failed=0
for file in "${files[@]}"; do
  slug=$(basename "$file" .toml)
  url=$(sed -n 's/^screenshot = "\(.*\)"$/\1/p' "$file")
  target="$out/$slug.webp"
  if [[ -z $url ]] || { [[ -e $target ]] && ! $force; }; then
    continue
  fi
  if ! download "$url"; then
    echo "warning: $slug: couldn't download $url" >&2
    failed=$((failed + 1))
    continue
  fi
  if ! ffmpeg -nostdin -loglevel error -y -i "$tmp/source" \
    -vf "thumbnail=60,scale='min(1200,iw)':-2:flags=lanczos" \
    -frames:v 1 "$tmp/frame.png" ||
    ! cwebp -quiet -q 80 -metadata none "$tmp/frame.png" -o "$target"; then
    echo "warning: $slug: couldn't convert $url" >&2
    rm -f "$target"
    failed=$((failed + 1))
    continue
  fi
  echo "$slug"
done

if ((failed > 0)); then
  echo "$failed screenshots failed." >&2
fi
