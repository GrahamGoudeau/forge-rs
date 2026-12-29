#!/bin/bash
# cards.sh: every card script in one file, data/cards.txt; each script starts with a line "@@ path"
cd "$(dirname "$0")/.."; mkdir -p data; T=$(mktemp -d); trap 'rm -r "$T"' EXIT
unzip -q "${FORGE_LAB:?set FORGE_LAB to the Forge lab checkout}"/engine/forge/res/cardsfolder/cardsfolder.zip -d "$T"
(cd "$T"; find . -name '*.txt' | LC_ALL=C sort | while read -r f; do printf '@@ %s\n' "${f#./}"; cat "$f"; echo; done) | tr -d '\r' > data/cards.txt
cp "${FORGE_LAB:?set FORGE_LAB to the Forge lab checkout}"/engine/forge/res/lists/TypeLists.txt data/types.txt
(cd "${FORGE_LAB:?set FORGE_LAB to the Forge lab checkout}"/engine/forge/res/tokenscripts; for f in $(ls *.txt | LC_ALL=C sort); do printf '@@ %s\n' "${f%.txt}"; cat "$f"; echo; done) | tr -d '\r' > data/tokens.txt
grep -c '^@@' data/cards.txt
