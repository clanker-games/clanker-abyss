# The sounds

Every sound of `assets/sounds.toml`, where it belongs, and how a voice is
moved. An event's sound is named by `Game::sound` and heard from where it
happened; a voice's is named by `Game::voices` on every frame it goes on. A
creature has no call: a call is a recording, and the engine's library of them
is on the owner's machine.

## Events

| Sound | When |
|---|---|
| `fire`, `dry`, `blast` | a torpedo leaves, none is left, it bursts |
| `find` | a box of the earlier crew is opened |
| `mined`, `gather`, `banked` | a shard is cut loose, a thing is picked up, goods go into the stores |
| `alerted`, `bitten`, `killed` | a creature heard that, a hull is bitten, a creature is done for |
| `lost`, `breach`, `weld`, `creak` | a hull gives way, is holed, is mended; deep water leans on it, now and then past nine tenths of what it bears |
| `ping`, `arc`, `decoy` | the sonar, the arc ring, a decoy |
| `clamp`, `unclamp`, `board` | a vessel goes into a berth or the cradle, leaves it; a hatch is climbed through |
| `horn` | the boat's horn: a friend has come aboard |
| `order`, `drop_seen`, `splash`, `pod_open`, `send_up` | supplies: ordered, seen in the sky, down, opened; goods sent up |
| `contract`, `tier`, `made`, `wear`, `use` | a contract met, a tier opened, a thing made, put on, used up |
| `page_open`, `page_tick`, `page_deny` | the terminal's pages: up or away, the mark moves, not now |
| `knife`, `bolt`, `lance`, `spear`, `struck` | a diver's weapons, and one of them going home |
| `hurt`, `air_low` | a diver is bitten; a quarter of the air is left, and again each ten seconds under an eighth |
| `wake` | a diver out cold is awake again, in a berth or by a friend |
| `splash_in`, `surface`, `step` | a diver goes in, comes up, sets a boot on a deck |
| `scanned` | the scanner has it |
| `place`, `remove`, `power_down`, `power_up` | a base's part set down or taken away; its power goes and comes back |

## Voices

Levels are times the sound's own, which is already set for one that goes on.

| Voice | While | Level and pitch |
|---|---|---|
| `boat_engine` | the TENDER is under way or idling | 0.4 to 1, 0.7 to 1.4 with her speed |
| `sub_motor` | the PIKE is driven | 0.3 to 1, 0.7 to 1.6 with her speed |
| `great_motor` | the GRAMPUS is under way | 0.4 to 1, 0.8 to 1.25 with her speed |
| `cutter` | a laser is on | 1; pitch 1.1 while it cuts |
| `glider`, `flare` | not named by the game yet: a diver holds one that runs | 1 |
| `breath` | the player's own diver is under water | 1; pitch 1.2 when air is low |
| `bubbles` | not named by the game yet: a pod sinks, a hull leaks, a vent is near | by its place |
| `waves` | the ear is in the air | 1, falling to 0 in the first 10 units down |
| `shallows`, `deep` | the ear is under water | crossed by depth: `shallows` whole to 60 down and gone by 200, `deep` whole from 260 |
| `vents` | not named by the game yet: near the vents | by its place |
| `base_hum` | in a base or aboard the GRAMPUS, with power | 1 |
| `flooding` | water comes into the room, or next to it | by how fast |
| `alarm` | a hull is holed, or too deep | 0.8 |

## What the owner heard

On 2026-12-22, in play: "some are good, there is just a random clicking going
on all the time under the water that is annoying, and the ocean sound on the
boat is a little loud too". Which are good was not said. What was done:

| Sound | Was | Is |
|---|---|---|
| `shallows` | soft water under nine ticks a second, up to 14 dB over it: the clicking | the water alone, 4 dB up; `tests/art.rs` holds that no water voice ticks |
| `waves` | `loud` -37 | 5 dB down |
| `creak` | slipping `grains`, a recipe the owner had dropped in another game: "a wooden block rolling on an old wash board" | two long groans, the second lower |
| `contract`, `tier` | chords whose notes stood 110 to 150 hertz apart, which the owner called "raspy" in bells | the same start and length, on notes 220 hertz apart or more |

Then, the same day, all 65 on the page of `cargo sim sound --page`: 56 good,
`shallows`, `waves`, `contract` and `tier` among them as they are above, and
nine bad.

| Sound | The owner's words | Was | Is |
|---|---|---|---|
| `mined` | "sounds more like a bell" | the `glass_ring` preset, low | a crunch of stone: noise that falls, short grains, a little weight, and nothing that rings |
| `creak` | "to much like a bell" | two groans of `modes` | two groans of noise in a narrow band, one sliding up and one down |
| `wear` | "the beep is off" | cloth, then two notes for a buckle | cloth, twice |
| `hurt` | no word | `body_hit` under a spray of bubbles, half of it | `body_hit`, and a wet one close behind it |
| `boat_engine` | "to much "tapping" sounds like" | twelve grains a second over a hum | the hum, and the low wash of the screw |
| `cutter` | "the constant hum is good, the "rattle" going on is off" | a hum under 45 grains a second | the hum alone |
| `bubbles` | "to loud and not sure what this is" | 22 grains a second | fewer, lower and rounder, over moving water, and 11 dB down |
| `base_hum` | "to loud and static" | a hum under a band of noise at 520 Hz | the hum alone, `loud` -53 for -42 |
| `flare` | "weird crackle thing" | a hiss and 32 grains a second | a low rush that flutters, with no grains |

Heard again the same day: "all good now".

So a machine's hum, or a room's, has no `grains` over it. They are good in
water: `breath`, `vents` and `flooding` have grains of 16 to 30 ms, a quarter
of the sound or less, under a rush of noise. A band of noise over a hum is good
in `sub_motor` and was static in `base_hum`, which is heard for as long as one
is indoors. `flooding` was tried with more gurgle, and the engine's ear put
that far under it.
