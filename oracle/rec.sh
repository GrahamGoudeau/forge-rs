#!/bin/bash
# rec.sh OUT.gz < jobs    or    rec.sh LIST
O=$1; [ "$O" = LIST ] || O=$(realpath "$O"); H=$(realpath "$(dirname "$0")"); L=${FORGE_LAB:?set FORGE_LAB}; cd $L/engine/forge
exec java -Xmx1400m -XX:+UseSerialGC -XX:CICompilerCount=2 -Djava.awt.headless=true -Dfile.encoding=UTF-8 -cp $H/cls:$L/java/fast5:$L/engine/forge/forge-gui-desktop-2.0.16-jar-with-dependencies.jar Record "$O"
