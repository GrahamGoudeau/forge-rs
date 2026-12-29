#!/bin/bash
# chain.sh: when the scenario recording finishes, record whole games between real decks on cores 0-19 (leaving 20-23 for measurements).
cd "$(dirname "$0")"; until grep -q FINISHED record.log; do sleep 30; done
exec taskset -c 0-19,24-43 python3 record.py games games.jobs 36 > record-games.log 2>&1
