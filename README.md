# forge-rs

[Forge](https://github.com/Card-Forge/forge), the open-source Magic: The Gathering engine, rewritten from Java to Rust. A turn takes about 9,100 CPU cycles. Java Forge takes about 90 million.

![9,900x faster than Java Forge](speed.png)

[TECHNIQUES.md](TECHNIQUES.md) explains how. [DESIGN.md](DESIGN.md) has the design rules, measurements and known gaps.

## Status

- **Speed:** 9,100 to 9,300 cycles per turn on one Zen 5 core (Threadripper 9960X). Undoing a move costs about 90.
- **Search:** a transposition table makes end-of-turn search 19 to 64 times faster. One position went from a 23-second timeout to solved in 3.6 seconds.
- **Cards:** 22,129 of 34,465 compile. The rest are refused, with a counted reason, rather than played wrong.
- **Against Forge:** 1,596 of 7,915 replayable recorded games match Forge at every priority point. 86.2% of 131,671 single-card scenarios match.

## Build

Needs a CPU with AVX-512. The build targets the machine it's built on.

```
cargo build --release
taskset -c 21 ./target/release/bench 300 50 21          # benchmark: cycles per turn and a game fingerprint
./target/release/cover 40                              # top reasons cards don't compile
./target/release/cover 0 @names.txt                    # why these cards do or don't compile
./target/release/replay [-v] oracle/cases/games-*.gz   # replay Forge recordings, stop at the first mismatch
```

`data/` has Forge's card and token scripts. `oracle/decks/` has the decks the recordings use.

## Recordings

The recordings are 2.3 GB, so they're release assets, not in git. Unpack them into `oracle/cases/`.

The recorder (`oracle/build.sh`, `rec.sh`, `stream.sh`) needs Forge 2.0.16 in `$FORGE_LAB/engine/forge`, plus local speed patches to Forge that aren't in this repo.

## What it isn't

There's no interface, no opponent worth playing and no game modes. It's a rules engine, a card compiler, a random pilot and a search harness.

## License

GPL-3.0-or-later. The card scripts are Forge's and the effects follow Forge's Java, so credit goes to the Forge project and its contributors.

Magic: The Gathering is a trademark of Wizards of the Coast. This project is not affiliated with or endorsed by Wizards of the Coast.
