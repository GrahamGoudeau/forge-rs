# How it's fast

Java Forge spends about 90 million CPU cycles on a turn of Magic. forge-rs spends about 9,100.

## The game is one struct

All game state lives in one `Copy` struct of fixed arrays. Objects point at each other by small integer index. Nothing is on the heap. Saving a position is a memcpy, and so is undoing a move. Search does that millions of times, at about 90 cycles each.

The rule is enforced. Engine code can't use `Box`, `Vec`, `String`, `HashMap`, `Rc`, `dyn` or `RefCell`, and the test build's allocator panics if a game allocates.

## Cards are compiled

Forge's card scripts compile ahead of time into tables: selectors, amounts, actions, triggers, statics, replacements, costs. Play never reads card text. A script word the compiler doesn't know fails that card.

## Sets are bitmasks

A set of permanents is a mask with one bit per battlefield slot. "Untapped creatures an opponent controls" is a few ANDs. Zones, selectors and combat all work this way. AVX-512 builds masks over all 64 slots at once, and mana planning uses PDEP.

## References carry a zone counter

A reference is an entity id plus a zone change counter. When a card changes zones the counter moves and old references stop matching. That is rule 400.7 in one integer compare. Slots are reused in rotation, so a permanent that just left can still be read for last known information.

## One dirty flag for the layer system

Anything that can change characteristics sets one flag. The next read rebuilds every permanent, about 110 cycles for the whole battlefield. That is cheaper than tracking dependencies, and there is nothing to get out of sync.

## Events check a bit first

Each event type has a bit in a mask of live listeners. Most events have no listener and cost one test.

## Choices suspend by rerunning

Effects are straight-line code that calls `choose`. In a rollout the pilot answers on the spot. At a search root `choose` returns `Suspend`. To resume, the engine restores the state from the start of the action and reruns it with the answers so far. No coroutines, no continuations. Restoring is a memcpy, so rerunning is cheap.

## Libraries have no order

A library has no order until a card in it is seen. Each draw samples a card, so every rollout reshuffles hidden information for free.

## Dead steps are skipped

Each player has a quiet bit, cleared by anything that could make an action legal. When both bits are set, the step is skipped.

# How it stays correct

## Recordings of Forge

Java Forge games were recorded with every action, choice, shuffle and random number, and the full state at every priority point. Replay feeds the same decisions to forge-rs and stops at the first mismatch. 1,596 of 7,915 replayable whole games match to the end. So do 86.2% of 131,671 single-card scenarios.

## The fingerprint

The benchmark hashes every game it plays. A speed change has to leave the hash identical.

## Refusals

If the engine can't play a card right, the card doesn't compile, and the compiler counts why. 22,129 of 34,465 cards compile. No card compiles with an option that is silently ignored.

# Who wrote it

AI coding agents wrote most of the effect, keyword and selector code, one family per job, from Forge's Java source and the failing recordings. A job merged only if held-out recordings improved, nothing regressed and the cycle budget held.
