# forge-rs

forge-rs is a rewrite of [Forge](https://github.com/Card-Forge/forge), the open-source Java Magic: The Gathering rules engine, in Rust. It is built for simulation and search. A game turn costs about 9,100 CPU cycles on one core. Java Forge takes about 90 million, so that's about 9,900 times fewer.

![9,900x faster than Java Forge](speed.png)

[TECHNIQUES.md](TECHNIQUES.md) explains how. [DESIGN.md](DESIGN.md) has the design rules, the measurements and the known gaps.

## Status

- **Speed.** About 9,100 to 9,300 cycles per turn on the frozen benchmark pool, one core of an AMD Threadripper 9960X (Zen 5). The rewrite itself gave 5,800x. One night of tuning gave another 1.7x. Trying a move and taking it back costs about 90 cycles.
- **Search.** A transposition table makes end-of-turn searches 19 to 64 times faster. One position that the plain search gave up on after 23 seconds solves in 3.6 seconds.
- **Cards.** 22,129 of 34,465 Forge cards compile (64.2%). If the engine can't play a card right, it refuses the card at compile time and counts the reason. No card compiles with an option that is accepted but ignored.
- **Match against Forge.**
  - 7,915 recorded whole games replay. 1,596 of them match Forge at every priority point to the end.
  - Of 131,671 recorded single-card scenarios that replay, 86.2% match to the end.

## Build and run

The build targets the machine it runs on (`target-cpu=native`). The code uses AVX-512 directly, so it needs a CPU with AVX-512.

```
cargo build --release
taskset -c 21 ./target/release/bench 300 50 21      # plays the frozen pool; prints cycles per turn and a game fingerprint
./target/release/cover 40                           # the most common reasons cards do not compile
./target/release/cover 0 @names.txt                 # why the named cards do or do not compile
./target/release/replay [-v] oracle/cases/games-*.gz   # replays Forge recordings; stops each at the first difference
```

`data/` holds Forge's card and token scripts, one file each. `oracle/decks/` holds the decks the recordings use.

## Recordings

The test bed is recordings of Java Forge games. Each one logs every action, choice, shuffle and random number, plus the full expected state at every priority point. They are 2.3 GB, so they are published as release assets, not in git. Unpack them into `oracle/cases/`.

The recorder is in `oracle/` (`build.sh`, `rec.sh`, `stream.sh`). It needs a Forge 2.0.16 build in `$FORGE_LAB/engine/forge`, plus some local speed patches to Forge that are not in this repository.

## Limits

forge-rs is a rules engine and card compiler with a simple random pilot and a search harness. It has no user interface, no AI opponent worth playing, and no game modes. About a third of all cards are refused. DESIGN.md lists the known rule gaps.

## How it was built

AI coding agents wrote most of the effect, keyword and selector code, one effect family per job, against Forge's Java source and the failing recorded cases. A job was accepted only if held-out recorded cases improved, nothing regressed and the cycle budget held. The `tools/` scripts make and merge those jobs.

## License and credit

GPL-3.0-or-later. forge-rs is derived from Forge: the card scripts in `data/` are Forge's, and the effects follow Forge's Java code. Credit for them goes to the Forge project and its contributors.

Magic: The Gathering is a trademark of Wizards of the Coast. This project is not affiliated with or endorsed by Wizards of the Coast.
