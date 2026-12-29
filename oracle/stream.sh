#!/bin/bash
# stream.sh: after the first game batch, keep recording new batches of 30,000 games between random pairs of real decks (up to batch 21), on cores 0-19.
cd "$(dirname "$0")"; until grep -q FINISHED record-games.log 2>/dev/null; do sleep 30; done
for k in $(seq 2 21); do python3 ../tools/gamejobs.py 30000 $k games$k.jobs > /dev/null; taskset -c 0-19,24-43 python3 record.py games$k games$k.jobs 36 > record-games$k.log 2>&1; done
