#!/bin/bash
# nextbatch.sh N PREV : jobs/fxN from the current coverage: the next keywords, selector words and counts, extensions of effects missing the most options, fixes for batch PREV; then start it.
cd "$(dirname "$0")/.."; N=$1; P=$2; D=jobs/fx$N; mkdir -p $D; export COV=$D/cov.txt; ./target/release/cover 6000 2>/dev/null > $COV
K=$(grep -E "  keyword " $COV | head -40 | awk '{print $4}' | grep -v "^You$\|^CARDNAME$\|^For$" | sort -u | tr '\n' ' '); set -- $K; g=1; while [ $# -gt 0 ]; do a="$1 $2 $3 $4 $5 $6 $7 $8 $9 ${10}"; shift 10 2>/dev/null || shift $#; python3 tools/kwjobs.py $D n${N}g$g $a >/dev/null; g=$((g+1)); done
TAG=n$N UPTO=150 python3 tools/testjobs.py $D $COV >/dev/null
E=$(grep -E "  option " $COV | awk '{split($4,a,"."); s[a[1]]+=$1} END{for(k in s) print s[k], k}' | sort -rn | awk '{print $2}' | grep -v ":" | grep -v "^Effect$\|^Play$\|^CopyPermanent$\|^SetState$\|^Clone$\|^CopySpellAbility$\|^Mana$\|^Token$\|^Draw$" | head -14 | tr '\n' ' ')
MAXOPT=25 python3 tools/fxjobs.py --extend $D $E >/dev/null 2>&1
[ -n "$P" ] && python3 tools/fxjobs.py --fix jobs/fx$P >/dev/null && cp jobs/fx$P/fix/*.prompt $D/ 2>/dev/null
rm -f $D/core.prompt $D/core2.prompt $D/effect.prompt
echo "$(ls $D/*.prompt | wc -l) jobs in $D: extensions for $E"
nohup python3 tools/ds.py $D 32 > jobs/fx$N.log 2>&1 & echo $! > jobs/fx$N.pid
