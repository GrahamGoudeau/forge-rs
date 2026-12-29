# forge-rs: rewrite of Forge for speed

These are the working notes kept while building forge-rs, in the order things were decided and measured. They are dense and use the project's own terms. Read [TECHNIQUES.md](TECHNIQUES.md) first.

Scope: all of Forge. Order: rules engine and card compiler, then AI, then interface and game modes.
Budget: 50,000 cycles per turn inside a rollout, on one Zen 5 core. Stop and rethink above 200,000.
License: derived from Forge, GPL-3.

## Decisions
1. Cards are data. Forge scripts compile ahead of time to flat tables: selectors, amounts, actions, triggers, statics,
   replacements, costs. An unknown word is a compile error for that card, never a silent skip. Coverage is a counted number.
2. State is one Copy struct with fixed arrays and index references. No pointers, no heap. Sized by a const parameter:
   small (two players, 256 objects) and large (multiplayer, huge boards). Overflow is an error; the game reruns in large.
3. Choices. Effects are plain straight-line code that calls `g.choose(..)?`. Inside a rollout the policy answers inline.
   At a search root the call returns Suspend. The saved state is the state at the start of the action plus the answers so
   far; resume copies it and runs the action again. No continuation machinery in effects.
4. Computed characteristics (layers) are cached for the whole battlefield behind one dirty flag. A rebuild of every permanent costs about 110 cycles (measured below), so there is no dependency tracking.
5. Events test one bit in a mask of live listeners before any trigger or replacement work.
6. Libraries are unordered until a card is seen. Drawing samples the next card, so hidden information is resampled in
   every rollout for free. Known positions (scry, tutor to top) are kept as an ordered prefix/suffix.
7. The pilot is separate: legal choices in, choice out. A cheap policy for rollouts, search on top.
8. One game per thread, state in L1/L2. No shared writes.

## Memory (rule: no pointer nests, no allocation beyond stack frames, cache-friendly)
Every byte has one of four lifetimes. A longer-lived thing never refers to a shorter-lived one. References point up the
list only as a plain `&` argument; stored links are always small integer indices.

1. Program: compiled card tables for all of Magic. Flat arrays, built ahead of time, read-only, shared by all threads.
2. Match: the cards these decks can use (tokens too), copied out of Program into one compact block per thread. Ids become
   small and the hot rows sit next to each other. Built once per matchup, outside the timed path.
3. State: one `Copy` struct. Lives in the caller's frame, or in a search pool allocated once at thread start. Saving,
   forking and undoing are all a memcpy. Nothing to free, nothing to drop.
4. Action: scratch for resolving one thing. Stack frame only, fixed bounds.

Banned in engine code: Box, Rc, Arc, Vec, String, HashMap, dyn, RefCell, clone of anything not Copy. Allowed only in the
card compiler, the harness and the interface. Lifetime parameters: one, `&'m Match`. If a second seems needed, the
ownership is wrong; fix that instead.

Layout
- Hot and cold are separate. Hot: what a turn reads for most objects (zone, controller, tapped, power, toughness, keyword
  bits). Cold: rare things (chosen names, remembered objects, attachments chains), in small side tables behind a flag bit.
- One array per field, narrowest integer that fits, 64-byte aligned. No padding between fields that are read together.
- A set of objects is a 256-bit mask, not a list. Zones, selectors and combat are AND/OR over masks, then a loop over set bits.
- Card tables are read in order: a card's abilities are adjacent, and an ability's steps are adjacent to it.
- Copy only the live prefix of a state when saving it.

Limits (checked by tests, not by intention)
- Heap allocations during a game: 0. The test build uses a global allocator that panics while a game is running.
- Banned types: a source check over the engine directory.
- Hot state: 2 KB at most. Whole small state: 4 KB. Compile-time assertions on size and alignment.
- Working set per thread (state, match block, search stack top): under 24 KB, because two threads share a 48 KB L1d.
- Measured with `perf stat` on every benchmark: L1d misses, L1i misses, L2 misses, branch misses, all per turn. Hot rule code
  must fit the 32 KB L1i too, so rare effects stay in separate cold functions.

## Oracle (test bed)
A case starts from a clean scripted board (named cards in zones). Forge plays it, and every action, choice, shuffle and random
number is logged, with a full expected state at every priority point. Replay stops at the first difference and gets credit for
the steps before it. Cases are short, so one wrong rule hides little, and no case has to load a half-expired effect.
- per-card scenarios: every card, set up on seeded boards, cast and used
- whole games: real decks, and random decks over all of Magic
Cases are split by hash: `dev` (workers see them), `held` (only the gate sees them; workers get pass or fail counts).
Where Forge and the Comprehensive Rules disagree, the rules win; the case moves to `oracle/forge-wrong` with the rule number.

## Workers
A job is one effect, keyword or option family: interface, Forge source, scripts, failing dev cases. A job edits its own file only.
Accepted only if held cases improve, nothing regresses and the cycle budget holds. Results are spot-checked by reading.
Look for special-casing by card name or case: automatic reject.

## Measured before building (2026-12-29)
`poc/poc.rs` is a throwaway engine in the planned layout: 36 simple cards, random play, stack, priority, combat, triggers, anthems, until-end-of-turn effects. Threadripper 9960X, measured with `src/perf.rs` while the recorder also ran. Rebuild: `rustc --edition 2021 -O -C target-cpu=native poc/poc.rs -o target-poc`; `./target-poc 5` or `./target-poc scale`.

| What | Result |
|---|---|
| Whole random games | 3,100 cycles, 5,800 instructions, 69 branch misses per turn; about 0 L1 misses |
| Wall clock | 77,000 games/s on 1 thread, 1.5M on 24, 2.7M on 48 |
| Copy the 2.5 KB state | 88 cycles (a clone of 28 objects behind pointers: 7,900) |
| Selector on 28 permanents | 24 cycles (objects behind pointers with text types: 97) |
| Rebuild one permanent / all 28 | 29 / 110 cycles, with one static ability |
| All legal actions with all targets | 40 to 70 cycles |

A real turn, from 64 recorded Forge games (`oracle/stats.py`): 24 priority points, 22 passes, 1.9 actions, 5.6 logged choices, 0.8 attackers. Permanents: mean 13, p99 39, max 53. At most 1 object changes at 90% of priority points.

This is a floor, not a forecast: it has no pilot, no replacement effects, no real mana choices and only 36 cards. It says the layout leaves 16x of room under the 50,000 target.

`poc/poc2.rs` also skips every step in which neither player can act: a `quiet` bit per player, cleared by anything that can make an action legal, and a `chk` flag for state-based checks. Same 20,000 games (equal fingerprint), 2,600 cycles per turn, 107,000 games/s on 1 thread, 4.0M on 48.

**Targets from this:** engine alone 10,000 cycles per turn on real decks; 50,000 is the limit with a basic pilot.

What it changed:
- **One dirty flag for the whole battlefield, not dependency tracking.** Any change that can alter characteristics sets it; the next read point rebuilds every permanent.
- **Early exit before listing legal actions**: no untapped mana source, no free or activated ability, not a main phase. Saves 25%.
- **`quiet` and `chk` flags go into the real engine.** The risk is a missed clear, so the replay harness must also run with both flags disabled and compare fingerprints.
- Branch misses (about 69 per turn, roughly a third of the time) are the cost to watch, not cache misses.

## Engine details
**State.** One id space for players, cards, tokens and stack abilities. Per entity: face, zone, owner, zone change counter (`zcc`). `Ref{e, z}` names an object; if `zcc` moved on, it is a new object (rule 400.7). Permanents have slots: 64 in small, 256 in large, reused in rotation, so a permanent that left stays readable as last known information. Sets on the battlefield are slot masks. Libraries: an array and a count of known top cards; an unknown draw picks a random index and swaps. A cold relation table holds remembered, imprinted, exiled-with and chosen values; a second one holds counters other than +1/+1. The engine module is compiled twice (small, large), with no const generics.

**Card program** (`src/ir.rs`). `Match` is one fixed block of arrays linked by index: faces, abilities, ops, params, selectors, amounts, costs. An op is an effect id, its params `(key, value)` and the next op. Param names match Forge, so an effect ports line by line. A key that an effect does not declare makes the card fail to compile, with a counted reason. `build.rs` builds the vocabularies from `// @` header comments, so a new effect is one new file and no shared edit. The compiler expands keywords to script text.

**Runtime.** Triggers: a mask of live modes, then a scan of the permanents that have one. Replacements work the same way. Choices go through a pilot type parameter; `Err(Suspend)` propagates with `?`. Mana payment is scripted from the log in replay, and greedy with the least flexible source first in rollouts.

## Status 2026-12-29 morning (measured)
- Engine core is in `zone.rs` (moves, library, life, damage, counters), `event.rs` (triggers, replacements, waiting triggers), `play.rs` (legal actions, costs, mana, targets, cast, activate, resolve), `turn.rs` (steps, priority, state-based actions, combat), `layers.rs` (characteristics), `select.rs` (reading), `fx/*.rs` (effects, one function each).
- The pilot is a plain function pointer in `G` (`ask`), not a generic trait, so the generated function tables keep one type. Every question goes through `G::pick`.
- Each action copies the whole state first and puts it back if the action turns out impossible (not for casts and land plays that cannot fail).
- Benchmark `taskset -c 21 bench 300 50 21` on the frozen pool: about 9,000-9,200 cycles, 27,200 instructions, 70 branch misses per turn (15,500 cycles last evening; Java Forge about 90M). The profile is flat: legal actions 13%, characteristics 8%, the turn loop, mana planning, selectors and zone changes 4-5% each.
- Replay of 7,915 recorded whole games (of 86,000; the rest hold a card that does not compile): 45% of priority points match, 1,250 games match Forge to the end.
- Coverage: 22,105 of 34,465 cards compile (64.1%).

## Known gaps (2026-12-29)
- Rule: a card the engine cannot play right is refused, never compiled with an approximation. Refused on purpose: granted Prowess or Exalted (the grant would give the keyword without its trigger), RepeatEach DamageMap (simultaneous damage), Pump PumpZone (pumps outside the battlefield), ReplaceCounter ChooseCounter without ValidCounterType.
- Forge leaves a copy of a prepare spell (Improvised Act) in exile; the engine does not. About 250 replayed games stop there.
- Forge's recorder sends no change when a token ceases to exist; the replay takes a token the engine lost as gone in Forge too. The recorder should list such tokens.
- Replay: the order of cards put back on the library (Dig, surveil) is guessed; Forge's orderMoveToZoneList record is not read yet.
- Restricted mana ("spend this mana only on ..."): the automatic payer never uses such sources and the Mana effect refuses to run with RestrictValid outside replays. Replays copy Forge's payments exactly. Needs a tagged pool.
- Combat damage among several blockers: replays ask (as Forge's player chose); rollouts give lethal damage in order.
- Cards in other zones: statics there may only grant permission to play (MayPlay); other changes to cards outside the battlefield are refused by the compiler.
