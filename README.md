# forge-rs

[Forge](https://github.com/Card-Forge/forge), the open-source Magic: The Gathering engine, rewritten from Java to Rust. A turn takes about 9,100 CPU cycles. Java Forge takes about 90 million.

![9,900x faster than Java Forge](speed.png)

**Run it in your browser: [mtg.acyclic.sh](https://mtg.acyclic.sh).** The same engine, compiled to WebAssembly, plays hundreds of thousands of games a second across your CPU cores, with a live table that replays one game card by card.

[TECHNIQUES.md](TECHNIQUES.md) explains how. [DESIGN.md](DESIGN.md) has the design rules, measurements and known gaps.

## Status

- **Speed:** 9,100 to 9,300 cycles per turn on one Zen 5 core (Threadripper 9960X), over a fixed benchmark of 15,000 games. Taking a move back costs about 90 cycles.
- **Search:** a transposition table makes end-of-turn search 19 to 64 times faster. One position went from a 23-second timeout to solved in 3.6 seconds.
- **Cards:** 22,129 of 34,465 compile. The rest are refused, with a counted reason, rather than played wrong.
- **Against Forge:** forge-rs replays recordings of Java Forge games and compares the game state at every step. Of 7,915 recorded games that use only compiled cards, 1,596 match Forge to the end. Of 131,671 recorded single-card tests, 86.2% match to the end.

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

`web/` is the browser build. `web/build.sh` picks the decks that compile completely, fetches card images from Scryfall and compiles the engine to WebAssembly into `web/site/`. Any static file server can host that folder. The desktop build gets part of its speed from AVX-512, processor instructions that work on 64 values at once. Browsers can't run them, so the WebAssembly build uses plain versions of the same code. `cargo build --features scalar` builds those plain versions natively, and the benchmark's game fingerprint matches the AVX-512 build, so both make every decision the same way.

## Recordings

The recordings are 2.3 GB, so they're [release assets](https://github.com/GrahamGoudeau/forge-rs/releases/tag/recordings-2026-12-29), not in git. Unpack all three into `oracle/cases/`.

To make new recordings you need Java Forge. The recorder (`oracle/build.sh`, `rec.sh`, `stream.sh`) expects a Forge 2.0.16 build at `$FORGE_LAB/engine/forge`. The recordings here were made with some speed patches to Forge that aren't in this repo.

## What it isn't

There's no interface, no opponent worth playing and no game modes. It's a rules engine, a card compiler, a player that picks random legal moves, and code for searching ahead.

## License

GPL-3.0-or-later. The card scripts are Forge's and the effects follow Forge's Java, so credit goes to the Forge project and its contributors.

Magic: The Gathering is a trademark of Wizards of the Coast. This project is not affiliated with or endorsed by Wizards of the Coast.
