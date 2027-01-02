# The sounds

Every sound of `assets/sounds.toml` and each `assets/*.wav`, where it belongs, and how a voice is
moved. An event's sound is named by `Game::sound` and heard from where it
happened; a voice's is named by `Game::voices` on every frame it goes on. A
creature has no call: a call is a recording, and the engine's library of them
is on the owner's machine.

## Events

| Sound | When |
|---|---|
| `fire`, `dry`, `blast` | a torpedo leaves, a walking suit's small one too, none is left, it bursts, as TNT does |
| `rivet`, `slug`, `burst` | the PIKE's rivet gun, nine steps apart; the brimstone gun, and its slug going off. Not yet heard by the owner, nor is the new `blast` |
| `throw`, `rattle` | a diver throws something; a noise maker calls, `Event::Rattled`. Not yet heard by the owner |
| `find` | a box of the earlier crew is opened |
| `mined`, `gather`, `banked` | a shard is cut loose, a thing is picked up, sold or sent up, goods go into the stores |
| `alerted`, `bitten`, `killed` | a creature heard that, a hull is bitten, a creature is done for |
| `stirs`, `leviathan_dead` | a leviathan has found somebody, or another has come: a shudder in the water that the whole crew hears, and no call; one is dead |
| `stunned`, `seized`, `let_go`, `ink` | one that charged ran into rock; arms or coils close on somebody, and open; the squid's cloud |
| `lost`, `breach`, `weld`, `creak` | a hull gives way, is holed, is mended; deep water leans on it, now and then past nine tenths of what it bears |
| `ping`, `arc`, `arc_fizz`, `decoy` | the sonar, the arc ring as it strikes, and with nothing near it to strike, a decoy |
| `clamp`, `unclamp`, `board` | a vessel goes into a berth or the cradle, leaves it; a hatch is climbed through |
| `horn` | the boat's horn: a friend has come aboard |
| `order`, `drop_seen`, `splash`, `pod_open`, `send_up` | supplies: ordered, seen in the sky, down, opened; the lifter leaves with what was sold and sent up |
| `float` | the large sub's float leaves with what was sold from her, humming. Not yet heard by the owner |
| `contract`, `tier`, `made`, `wear`, `use` | a contract or a request met, a tier opened, a thing made, put on, used up |
| `page_open`, `page_tick`, `page_deny` | the terminal's pages: up or away, the mark moves, not now. The last is a pin the chart does not take, too |
| `knife`, `bolt`, `lance`, `spear`, `struck` | a diver's weapons, and one of them going home |
| `boost`, `shot`, `jolt` | what a suit bay fitted does its part: the booster, the shoulder gun, the jolt coil. The echo mask has the sonar's `ping`. Not yet heard by the owner |
| `fitted` | a suit bay's arm sets a thing on a suit; `remove` as it takes one off. Not yet heard by the owner |
| `harpoon`, `repeater`, `hooked`, `chum` | the MARLIN's bow gun and the guns of her ball turret, `HuntEvent::Shot`; the harpoon's line holds something; the pot or the big bait goes on the winch's hook. None heard by the owner yet |
| `hurt`, `air_low` | a diver is bitten; a quarter of the air is left, and again each ten seconds under an eighth |
| `wake` | a diver out cold is awake again, in a berth or by a friend |
| `splash_in`, `surface`, `step` | a diver goes in, comes up, sets a boot on a deck. The first is a PIKE's canopy too, as it comes out of the water and goes under: `VesselEvent::Surfaced` and `Submerged` |
| `slap`, `wade` | a fin comes down on the sand, and in the shallows, of one who walks ashore: `Event::Stepped`. Not yet heard by the owner |
| `scanned` | the scanner has it; a diver marks a thing, `Event::Marked`, or pins a place, `Event::Pinned`, which all of the crew hear. A pin taken off is silent |
| `walker_step`, `walker_land`, `walker_fist` | the GURNARD puts a foot down, comes down on both out of the water, strikes: `VesselEvent::Strode`, `Landed` and `Punched`. Not yet heard by the owner |
| `place`, `remove`, `power_down`, `power_up` | a base's part set down or taken away; its power goes and comes back |
| `drill_up`, `drill_down`, `wave_horn` | an extractor or a rig starts, or is mended; it stops, or is full; hunters come for it: `WorksEvent`. Not yet heard by the owner |

## Voices

Levels are times the sound's own, which is already set for one that goes on.

| Voice | While | Level and pitch |
|---|---|---|
| `boat_engine` | the TENDER or a MARLIN is under way or idling | 0.4 to 1, 0.7 to 1.4 with her speed |
| `drum` | what hangs from a MARLIN's winch calls, `Rig::calls`, at its place under her | 1 |
| `jet_engine` | a jetski is ridden | 0.4 to 1, 0.7 to 1.5 with her speed |
| `sub_motor` | the PIKE is driven | 0.3 to 1, 0.7 to 1.6 with her speed |
| `walker_motor` | the GURNARD is driven | 0.4 to 1, 0.7 to 1.5 with its speed. Not yet heard by the owner, nor the two after it |
| `walker_jets` | its jets burn | 1 |
| `walker_drill` | its drill is out: whole while it cuts, in place of `cutter` | 0.5 to 1 |
| `great_motor` | the GRAMPUS is under way | 0.4 to 1, 0.8 to 1.25 with her speed |
| `cutter` | a laser is on | 1; pitch 1.1 while it cuts |
| `drill` | an extractor or a rig is at work | 1; pitch 0.85 to 1.15 as the next wave nears |
| `flare` | a flare burns: the nearest | 1, by its place |
| `glider` | not named by the game yet: a diver holds one that runs | 1 |
| `breath` | a diver is under water | 1 for their own, 0.5 for a friend's |
| `breath_short` | the same, with little air | takes the place of `breath` over the last quarter of a tank, or the last 30 s of a big one |
| `bubbles` | not named by the game yet: a pod sinks, a hull leaks, a vent is near | by its place |
| `waves` | the ear is in the air | 1, falling to 0 in the first 10 units down |
| `laps` | the same, by the TENDER's side | less the farther, gone at 120 units; a fifth of it at her full speed |
| `shallows`, `deep` | the ear is under water | crossed by depth: `shallows` whole to 60 down and gone by 200, `deep` whole from 260 |
| `trench` | far down | takes the place of `deep` from 420 down to 640 |
| `vents` | a vent is within 160 units: all of them near, as one | by how near and how many, from the middle of them |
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
water: `vents` and `flooding` have grains of 16 to 30 ms, a quarter
of the sound or less, under a rush of noise. A band of noise over a hum
was static in `base_hum`, and in `sub_motor`, first called good, a whirr that was
"off and too loud". `flooding` was tried with more gurgle, and the engine's ear put
that far under it.

On 2026-12-23, in play: "ocean sounds very "windy" and has a weird clunky roll
sound in it". Which of the sea's sounds was not said. What was done, not yet
heard by the owner:

| Sound | Was | Is |
|---|---|---|
| `waves` | two gusts in 8 s, 20 dB up and down, their pitch sliding up; between them nothing but low noise, a rumble | eight swells in 9 s that run into one another, each at one pitch, over water that tumbles; no low noise; 4.5 dB down |
| `laps` | not there | water on the boat's side, seven laps in 6.7 s, so it and `waves` do not come round together |
| `shallows` | steady low noise | half of it, under slow swells at one pitch each; as loud |
| `flooding`, `vents`, `bubbles` | grains that climbed in pitch and level through the whole sound and dropped back each time round | the same grains at four pitches that stay, as much of the sound or a little less |
| `boat_engine` | a partial that did not fit its loop | one that does |

A layer of grains with `pace` goes from the first of its `hz` and `each` to the
last over the whole sound. In a sound that goes round both numbers of each are
the same: `tests/art.rs` holds that, and that the sea's noise never slides up.

Heard the same day: "above water is good, just a little loud", so `waves` and
`laps` went 3 dB down, which the table counts. Something under the water, heard
while floating still, is "annoying"; so each of the sounds was put on a page alone,
and its layers one by one. What was said of them, and what was done, the new
ones not yet heard:

| Sound | The owner's words | Is |
|---|---|---|
| `breath`, its grains | "bubbles are terrible" | gone: 46 grains of 22 ms, a quarter of the sound, which had been called good on the page of all the sounds |
| `breath`, in and out | "too loud both ways" | the same two breaths, each 9 dB down |
| `sub_motor`, its band of noise at 420 Hz | "Motor idle whirr is off and too loud" | gone; the hum as it was, over a little low noise, 2% of the sound |

Then, of those: "deep water sounds too loud, breathing (especially in) sounds to
loud as well". `deep` went 7 dB down, `loud` -46 for -39, and of the breath the
way in 10 dB more and the way out 5. Not yet heard.

On 2026-12-23, of v0.4: the ocean on the boat was "barely" too loud. So `waves`
and `laps` went 3.5 dB down together, `energy` -36.9 for -33.4 and -42.9 for
-39.4: a little, and as loud beside each other as they were.

So what a player hears for as long as they are in a place has no grains, in
water either, and no band of noise over a hum.

Then: "shallow sounds good, deep sounds bad and breath sounds bad", and free
recordings were asked for. Of nine from Freesound, heard on a page as they
were: "b2, d1, d2 are all good sets. b1 could be good for almost out of air".
So four sounds are recordings, all CC0, named in `CREDITS.txt` and cut from
Freesound's MP3 previews to 22,050 samples a second and one channel. Not yet
heard as cut, nor at these levels:

| Sound | Of | Cut | Joined over | `loud` |
|---|---|---|---|---|
| `breath` | B2, a diver with a regulator, bubbles and all | 21.28 to 48.96 s, away from a boat at 66 s | 0.25 s, in a pause | -46 |
| `breath_short` | B1, a man in a gas mask | 0.66 to 7.06 s | 0.12 s | -44 |
| `deep` | D2, a hydrophone and soft noise | 20 to 64 s | 4 s | -48 |
| `trench` | D1, dives with all but the low taken out | 60 to 104 s | 4 s | -50 |

The bubbles that were "terrible" were grains of noise; a diver's own were good.

On 2027-01-01, of v0.12: the ocean in the water and out of it should be "about 30%
more quiet, too loud atm". An ear calls 10 dB half as loud, so 30% is 5: `waves`,
`laps`, `shallows`, `deep` and `trench` went 5 dB down together, the two recordings in
their files, so `deep` is `loud` -53 and `trench` -55. Breath, vents and engines are as
they were. Not yet heard.
