#!/bin/bash
# Compile the recorder against a Forge build. FORGE_LAB holds engine/forge (Forge 2.0.16) and java/fast5 (local speed patches, not in this repo).
set -e; cd "$(dirname "$0")"; L=${FORGE_LAB:?set FORGE_LAB}; JB=$(dirname "$(command -v java)"); J=$L/engine/forge/forge-gui-desktop-2.0.16-jar-with-dependencies.jar
rm -rf cls; mkdir -p cls; $JB/javac -nowarn -cp $J -d cls java/Gen.java; $JB/java -cp cls:$J Gen > java/Rec.java
$JB/javac -nowarn -cp $L/java/fast5:$J -d cls java/RecBase.java java/Rec.java java/Record.java
