# How forge-rs is fast

A game turn costs about 9,100 CPU cycles, against about 90 million in Java Forge. Every speed change must leave the game fingerprint unchanged, and the engine is checked against recordings of Forge.

## 1. The whole game is one flat struct

The game state is one `Copy` struct: fixed arrays and integer indices, no pointers, no heap. Saving, forking and undoing a position are a memcpy. Engine code may not use `Box`, `Rc`, `Arc`, `Vec`, `String`, `HashMap`, `dyn` or `RefCell`, and a test allocator panics if a game allocates.

Why it matters: search tries a move and takes it back millions of times. Here that costs about 90 cycles. In the prototype, a clone of 28 objects behind pointers cost about 7,900.

## 2. Cards are compiled to tables

Forge's card scripts compile ahead of time into flat tables: selectors, amounts, actions, triggers, statics, replacements and costs. Nothing reads card text during play. An unknown word is a compile error for that card, never a silent skip.

Why it matters: play reads small integer tables instead of parsing text and walking objects. The compile step is also where unsupported cards get refused.

## 3. Sets are bitmasks

A set of objects is a bitmask over battlefield slots, not a list. Zones, selectors and combat are AND and OR over masks. AVX-512 works on all 64 slots at once, and PDEP is used in mana planning.

Why it matters: "every untapped creature an opponent controls" is a few instructions, not a loop over objects.

## 4. One id space, and new objects by counter

Players, cards, tokens and abilities share one id space. A reference is an entity plus its zone change counter. When the counter moves, the object is a new object, as rule 400.7 says. Battlefield slots are reused in rotation, so a permanent that left stays readable as last known information.

Why it matters: a stale reference is detected with one integer compare, and no bookkeeping is needed to keep last known information.

## 5. Characteristics are rebuilt behind one flag

Computed characteristics (the layer system) are rebuilt for the whole battlefield behind one dirty flag. A rebuild of every permanent costs about 110 cycles.

Why it matters: rebuilding everything is cheaper than tracking which effect depends on which object, and it is much harder to get wrong.

## 6. Events check one bit first

Each event tests one bit in a mask of live listeners before any trigger or replacement work.

Why it matters: most events have no listener, so most events cost almost nothing.

## 7. Effects are plain code that can be suspended

Effects are straight-line code that calls a choose function. Inside a rollout the pilot answers at once. At a search root the call returns `Suspend`. The saved state is the state at the start of the action plus the answers so far, and resuming runs the action again.

Why it matters: effects need no continuation machinery, yet search can stop at any choice. Because the state is one struct, the replay is cheap.

## 8. Libraries stay unordered until seen

A library is unordered until a card in it is seen. A draw samples the next card.

Why it matters: hidden information is resampled in every rollout without any shuffle code.

## 9. Quiet steps are skipped

A step in which neither player can act is skipped, using a quiet bit per player.

Why it matters: most steps of most turns have nothing to decide.

## Keeping it correct

**Recordings.** Java Forge games are recorded with every action, choice, shuffle and random number, plus the full expected state at every priority point. Replay compares each priority point and stops at the first difference, and the case gets credit for the steps before it. 7,915 recorded whole games replay. 1,596 match Forge to the end. Of 131,671 recorded single-card scenarios, 86.2% match to the end.

**The fingerprint rule.** The benchmark prints a fingerprint of all the games it plays. A change that only makes the engine faster must leave it identical, so tuning cannot change behaviour.

**Loud refusals.** A card the engine can't play right does not compile, and the reason is counted. 22,129 of 34,465 cards compile (64.2%). No card compiles with an option that is accepted but ignored.

## How it was built

AI coding agents wrote most of the effect, keyword and selector code, one effect family per job, against Forge's Java source and the failing recorded cases. A job was accepted only if held-out recorded cases improved, nothing regressed and the cycle budget held.
