#!/usr/bin/env bash
set -o errexit -o nounset -o pipefail

################################################################################
#
# mdBook preprocessor that cleans up item URLs in `feed.xml` by removing
# trailing `index.html` (matching the clean URLs from `theme/script.js`)
#
################################################################################

# Answer `feed-postprocess.sh supports html` with a 0 for yes (this script
# doesn't touch the HTML but just needs to run)
if [[ "${1:-}" == "supports" ]]; then exit 0; fi

# Find the source directory
input=$(cat)
root=$(jq --raw-output '.[0].root' <<<"$input")
src=$(jq --raw-output '.[0].config.book.src // "src"' <<<"$input")

feed="$root/$src/feed.xml"

if [[ -f "$feed" ]]; then
  tmp=$(mktemp)

  # Strip trailing `index.html` from `<link>` and `<guid>` only (not post
  # content, which may link elsewhere). The `g` flag is needed because the whole
  # feed is written on one line.
  sed \
    -e 's|/index\.html</link>|/</link>|g' \
    -e 's|/index\.html</guid>|/</guid>|g' \
    "$feed" >"$tmp"

  # Only write when something changed
  if cmp --silent "$tmp" "$feed"; then
    rm "$tmp"
  else
    mv "$tmp" "$feed"
  fi
fi

# A preprocessor must print the book to stdout
jq '.[1]' <<<"$input"
