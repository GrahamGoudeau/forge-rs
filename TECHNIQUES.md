# How it's fast

Java Forge spends about 90 million CPU cycles on a turn of Magic. forge-rs spends about 9,100. The engine is built for search: an AI that plays thousands of games forward from a position to pick a move. So the costs that matter are playing a turn, copying a position and taking a move back.

## The game is one struct

All game state lives in one `Copy` struct of fixed arrays. Objects point at each other by small integer index. Nothing is on the heap. Saving a position is a memcpy, and so is undoing a move. Search does that millions of times, at about 90 cycles each.

The rule is enforced. Engine code can't use `Box`, `Vec`, `String`, `HashMap`, `Rc`, `dyn` or `RefCell`, and the test build's allocator panics if a game allocates.

## Cards are compiled

Forge's card scripts compile ahead of time into tables: selectors, amounts, actions, triggers, statics, replacements, costs. Play never reads card text. A script word the compiler doesn't know fails that card.

## Sets are bitmasks

Each permanent on the battlefield sits in one of 64 numbered slots, so a set of permanents is a 64-bit mask. "Untapped creatures an opponent controls" is a few ANDs. Zones, selectors and combat all work this way. On processors that have AVX-512 (instructions that work on 64 values at once), one instruction builds a mask over all 64 slots. Mana planning uses PDEP, an instruction that places bits into chosen positions, to pick which mana sources to tap.

## References carry a zone counter

A reference to a card is its id plus a counter of how many times it has changed zones. When a card changes zones the counter moves and old references stop matching. Magic's rules say exactly this (rule 400.7: a card that changes zones is a new object), and here it costs one integer compare. Battlefield slots are reused in rotation, so a permanent that just died can still be read. Rules like "when this dies, deal damage equal to its power" need that.

## One dirty flag for the layer system

A permanent's power, types and abilities depend on every effect around it (Magic calls this the layer system). Anything that can change them sets one flag. The next read rebuilds every permanent, about 110 cycles for the whole battlefield. That is cheaper than tracking dependencies, and there is nothing to get out of sync.

## Events check a bit first

Every event (a card drawn, damage dealt, a creature dying) might trigger an ability or be replaced by one. Each event type has a bit in a mask of the abilities in play that listen for it. Most events have no listener and cost one test.

## Choices suspend by rerunning

Card effects often ask a player to choose: a target, a mode, which cards to discard. Effects are written as plain straight-line code that calls `choose`. When a game is played out quickly, the code that plays for each player (the pilot) answers on the spot. When search wants to branch on a choice, `choose` returns `Suspend` instead, and the effect stops. To continue down a branch, the engine restores the state from the start of the effect and runs it again, feeding in the answers given so far. No coroutines, no continuations. Restoring is a memcpy, so rerunning is cheap.

## Libraries have no order

A library has no order until a card in it is seen. Each draw picks a random card from it, so every game that search plays forward sees a fresh guess at the hidden cards, with no shuffle code.

## Dead steps are skipped

Each player has a quiet bit, cleared by anything that could make an action legal. When both bits are set, the step is skipped.

# How it stays correct

## Recordings of Forge

Java Forge games were recorded with every action, choice, shuffle and random number, and the full game state each time a player got priority. Replay feeds the same decisions to forge-rs, compares the state at each of those points and stops at the first mismatch. 7,915 recorded games use only cards that forge-rs compiles, and 1,596 of them match Forge to the end. Of 131,671 recorded single-card tests, 86.2% match to the end.

## The fingerprint

The benchmark plays a fixed set of 15,000 games and hashes the results. A change made for speed has to leave the hash identical, so a speedup can't quietly change how the game plays.

## Refusals

If the engine can't play a card right, the card doesn't compile, and the compiler counts why. 22,129 of 34,465 cards compile. No card compiles with an option that is silently ignored.

# Who wrote it

AI coding agents wrote most of the effect, keyword and selector code, one family per job (all the ways to deal damage, say), from Forge's Java source and the recordings that failed. Some recordings were kept back, and the agents never saw them. A job merged only if those kept-back recordings improved, nothing else got worse and a turn still cost under 50,000 cycles.
