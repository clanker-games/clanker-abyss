# Lights in the sea

**Changed on 2026-12-27**, after the owner said that dark water did not look like water: "The night by the moon" below. The numbers of this page were measured before that.

Lamps light the floor, the rock and whatever else is near them: the engine's A196, `d.lamp` in its guide. The owner agreed to it with look 1, medium dark. This page says what gives light, how dark it is without, why the numbers are as they are, and what is still open.

Units are the scene's, 8 to a metre. "Before" is the game at 2f6fe28, where a lamp lit all that was in sight a little and nothing in particular. Numbers were measured on 2026-12-23 on drawn frames at 640x360, on the processor unless it says so.

## How it works

`src/lamps.rs`. `World::lamps` is the list for one eye, worked from the state and in none, and `World::light` puts it in the scene. An eye in the air has two scenes, over the water and under it, and the TENDER's floods are in both, for a lamp lights its own scene alone.

- **By day and down to 170 units there are none**, but for flares and blasts: otherwise a frame has no lamp in it. From there they grow, and are whole at 450 units, `water::gloom`, by how dark it is where the lamp is and not where the eye is.
- **An eye in rooms gets none.** A lamp has no shadow, so it shines through walls. Rooms keep the look they had by numbers of their own, `[water.rooms]`, and have the soft light of v0.12 by theirs, `corner_rooms`, `reach_rooms` and `bounce_rooms` of `[water.soft]`. "In rooms" is one question, `crafts.within`, for the dark and the lamps both.
- **What a lamp reaches still pushes the murk back**, `World::lamp`: how far a diver sees is that and not the light on things.
- What newly gives light takes the place it is drawn at from the function that draws it, or the light comes apart from what sways.

## What gives light

`[lamps]` in `tuning.toml` has every number. Carried lamps are cones, whole to the first angle and gone at the second:

| Carried | Reach | Strength | Cone | Held |
|---|---|---|---|---|
| Hand lamp | 170 | 0.78 | 14° to 45° | 14 over the head, 16 behind it, tipped 14° under the look |
| Arc lamp | 320 | 0.82 | 18° to 45° | the same |
| Headlamp, from a suit bay, beside either | 200 | 0.66 | 26° to 62° | 12 over the head and 14 behind it, 12° under the look |
| PIKE | 208, and less of it from 15 over the water down, on the davit | 1.0 | 26° to 56° | 26 over the nose and 26 behind it, 18° under |
| GRAMPUS, bow | 338 | 1.0 | 24° to 60° | 30 over and behind, 24° under |
| GRAMPUS, keel | 140 | 0.6 | 30° to 60° | under the dive hatch, straight down |
| TENDER | 160, 288 with floodlights | 0.9 | 22° to 46° | over the bow, 31.5° down |
| JETSKI | 130, more with floodlights | 0.9 | 22° to 46° | at her nose, as the TENDER's |

They are held over and behind because a lamp in the hand skims the floor and shows nothing on it, and one a hand's breadth from a rock lights a spot. The tip fades as the look goes up or down. A friend's lamp is held over them and not behind: from behind it washed out the paint on their back, which tells who they are.

All round, by reach and strength:

| What | Reach, strength |
|---|---|
| Lumen, a node, less as it is cut, and a loose piece | 56, 0.8 and 24, 0.5 |
| Crystals; lantern stalks, bulbs and glow caps; glow weed | 56, 1.0; 56, 0.8; 34, 0.5 |
| A giant tree's lights, in its crown and up its trunk | 190, 0.8 |
| A vent, a small one, ember rock | 90, 1.0; 50, 0.7; 36, 0.5 |
| The glowing jelly, the maw's lure, cinder and emberwing, the warden | 50, 0.7; 60, 0.9; 44, 0.7; 110, 1.0 |
| A flare, a torpedo's blast and more or less by its reach, a lance's or rail spear's strike, a spat ember | 200, 0.9; 220, 1.1; 80, 0.6; 50, 0.9 |
| A cutter's beam, a weld in the water, the GRAMPUS's arc ring | 50, 0.7; 50, 0.8; 110, 0.9 |
| Her sides, the TENDER's deck, from the mast and from the davit | 90, 0.4; 90, 0.5 each |
| A base's lamp post, dock pool, windows and hatches | 120, 0.9; 90, 0.6; 60, 0.35 |
| Decoys, a pod's buoy; the fire of what falls from orbit | 50, 0.6; 160, 1.0 |

A flare and a blast burn by day too, at `least`, 0.3 of what they are in the dark.

What shines and lights nothing: the lit sea pens, one pen in five, which stand many together; bolts and their sparks, which at three a second would make the floor flicker; lamps and welds in rooms; the strips on a suit, shoals, vent smoke and beads, which are small or many. Sentries, the lifter's flame, the markers by an earlier crew's boxes and the lens of a diver who has bought no lamp were left out and not decided.

## Lamps that meet

Lamps within `shared`, 60 units, of one another share a strength of `whole_at`, 1.0: four divers at one ore are little brighter than one. Who weakens whom goes by `Sort`, in this order: what is carried, what stands, what works (a beam, a weld, a decoy) and what is passing (a blast, a spark, an ember). A lamp is weakened by its own sort and those before it, never by a later one, so nothing that stands pales in the step a blast or a beam comes.

The engine lights a scene by 32 lamps. The game keeps the nearest 28 that show, `most`, and fades the last of them over 80 units, so that they come and go at nothing. Four places more are for what is passing. What is carried, and flares, count as 200 units nearer than they are, so that what grows goes first. The most in 909 views of the sea with a diver in it was 27. In a fight in the most crowded place all 28 are taken, in 11 steps of 240.

A lamp goes in by a hatch with its diver and goes out in the dark of the wall, and it goes out little by little as one climbs aboard. A friend's lamp follows their look by a fifth of the way a step, since a late input puts their look right at once.

## The dark

`[water.dark]` for an eye in the sea, `[water.rooms]` for one in rooms or in the air, which is what was before.

| | Rooms, and before | The sea |
|---|---|---|
| `most`, the share of the dark with no lamp | 0.85 | 0.9 |
| `lift`, what a lamp of 260 takes off it | 0.7 | 0.12 |
| `night`, the same at night near the surface | 0.7 | 0.4 |
| `color` the light sinks to | 8, 22, 56 | 6, 17, 44 |
| `lit` and `shade`, how strongly | 176, 196 | 185, 203 |
| `clear`, the share of the way that is clear water | 0 | 0.25, 0.3 before 2026-12-27 |
| `water`, how much darker the water itself is | 0 | 0.2, 0.35 before |

Look 1 alone took a third of what tells far rock from the water. `clear` and `water` give it back. The edge of sight is how far apart the water is and what stands just before the murk's end, the middle of all such pixels, before the finish:

| | Before | Now |
|---|---|---|
| deep, arc lamp | 31 | 29 |
| deep, lamp off | 18 | 24 |
| a PIKE in the trench | 26 | 27 |
| dusk, in the blue hole | 34 | 39 |
| vents | 22 | 19 |
| cave | 12 | 20 |
| four divers and a fight | 30 | 28 |
| reef at night | 34 | 42 |

With the murk pushed back on 2026-12-24 the edge is elsewhere and what stands there is other rock. At the places `tests/lamps.rs` looks from now, before and after: over the deep's open floor with an arc lamp 14 and 23, with none 24 and 15, a PIKE in the trench 27 and 22, the foot of the wall 40 and 26.

**At night on the reef and the flats** lamps are weak, `night` 0.15 of the deep's, and the lift is most of what a lamp does. The sand is pale: a pool on it strong enough to see as one burned out before the engine's rule, and no stronger one was tried since. So a better lamp makes the whole view lighter there, as before, and has no crisp pool.

## The night by the moon

At night the reef looked like dry land: brown sand, clear as air for 200 units, with nothing that moved on it. By day the blue, the murk from near by and the net of light say that it is water, so the night now has the same three, by `[water.moon]`:

- **Blue.** What no lamp lights sinks into `color`, a blue, and not into the deep's near black. `moonlit` in `draw_scene` is how much of the dark at the eye is the night's, so it goes over into the deep's by 420 units down.
- **Murk from the eye on**, `from`, and none of the deep's `clear` water. How far one sees is as it was.
- **The moon's net and shafts**, 0.3 and 0.3 strong where the sun's are 0.5 and 0.52. Shafts are 38 units wide: at 18 a level look through the shallows met so many that nearly all of the water was at the most, and the gaps showed as dark stains. So an eye near the surface has the engine's waves at night too, at the graphics card's cost of a day's frame, 0.8 to 1.1 ms on an RTX 3070. A screenshot by the processor takes the 60 to 70 ms more that a day's does.

From over the water one sees 330 units into it at night, `seen`, and more of the waves' facets. The moon stands in the west and its path of glints runs from it, some 150 to 250 solids that stay in place and come and go. From under the water it is a patch of the same.

**In the deep** the water is navy where it was black: `FAR_DEEP` and the trench's color are bluer, `water` is 0.2 and `clear` 0.25. There are three times the specks where it is dark, a third larger, and they sway. What tells rock from water at the edge of sight stays within the four fifths that `tests/lamps.rs` holds. The carried lamps are a little less warm, `warm`, so lit rock is less like the moon's.

**Sparks** light where a diver, a small craft or a torpedo goes through dark water, up to 220 in a frame, none for one who holds still. They tell nothing that is not seen already.

**What it costs** by the processor, at 640x360, before and with it and the coast (`src/rim.rs`): the deck by day 12.0 and 12.6 ms, over the water by day 7.9 and 9.7, close by the coast by day 8.4 and 11.2, there at night 8.3 and 21.6, most of that the halos of the moon and its path, which a window that falls behind drops first; a dive by day and the trench as before. No graphics card was timed.

## What a better lamp buys

How far something still stands out from the water, in the deep: **none 260, hand lamp 340, arc lamp 400**. Before it was 240, 340 and 400. On 2026-12-24 the murk was pushed back everywhere, in the deep by about a fifth: over its open floor it is now 340, 420 and 520, where it was 280, 340 and 400.

The light on the frame, of 255, at 24 places in the deep, 24 units over the floor:

| Look | Before: none, hand, arc | Now |
|---|---|---|
| level | 50, 65, 76 | 50, 64, 74 |
| a little down, 0.25 | 55, 81, 90 | 59, 79, 94 |
| down, 0.6 | 61, 95, 106 | 71, 97, 110 |

At night, looking a little down, 20 places each: the hand lamp adds 22 on the reef and 24 on the flats, the arc lamp 33 and 37. Before it was 26 and 27, and 39 and 40.

The pool of an arc lamp, as the share of the middle of the frame that is more than 40 lighter for it: 42% in the start `deep`, 37, 44 and 52% from 8, 24 and 60 units over the floor, and 13, 30 and 37% before a rock at 5, 15 and 25 units.

By day above 170 units a lamp does nothing, as before. A pilot at the wheel in the GRAMPUS sees no lamplight on the sea floor, only what the push shows: she is in rooms. From outside, with `view`, she does.

## Burning out

The engine lays ever less of a lamp's light on a color as it nears the top, past 176 of 255, and all three channels take the same share, so nothing goes flat and a color keeps its hue. The owner agreed to that rule on 2026-12-23. Before it a lamp's light was added and cut at 255: a purple maw turned hot pink. **What lamps burn** is the share of the middle of a frame with a channel at 254 or more that had none before.

| Added, % of the middle | Light cut at 255 | The engine's rule |
|---|---|---|
| deep, vents, four at one lumen | 0.65, 0.90, 1.31 | 0.36, 0.31, 0.47 |
| four divers and a fight | 2.87 | 1.09 |
| a fight in the crowded place | 5.43 | 0.79 |
| a whale's ribs, shells, the worst of the wall | 9.15, 6.49, 7.40 | 0.02, 0.09, 0.04 |
| 909 views of the sea: middle, a tenth over, worst | 0.21, 0.95, 7.40 | 0.00, 0.19, 1.00 |
| the same, views over 1% | 85 | 0 |
| four fights, 67 frames each: middle of three of them | 2.5 to 2.7 | 0.2 to 0.4 |
| the same three, worst: a maw that bites, before the eye | 20, 50 and 21 | 1.3, 2.7 and 2.1 |
| 300 views of the reef and flats at night, over 1% | 12.3% | 1.3% |

Before there were lamps, 14.7% of those 300 views had over 1% at the top. These were measured with the rule as it was first written here. In the 21 scenes of the test the engine's own gives the same to 0.01%.

`tests/lamps.rs` holds those 21 scenes, the worst known places among them, at 0.5 to 1.5%, but for one: a maw that bites in the light of four lamps is at 6.6%, limit 8. That is its teeth, which are all but white with no lamp, and its skin stays purple.

## Colors that must be told apart

- Ores under a lamp: the nearest two, copper and scrap, are 56 apart, as by day. The players' paints: 64 to 66, where they are 64 with none.
- Of a friend's paint seen at 35 to 90 units, 2 to 4% of the pixels lose two fifths of their color, and none of the three friends close ahead in one picture lose any to speak of.
- Hunters at 60 and 120 units stand out from what is behind them more than before, but for the emberwing at 60: 45 where it was 53.
- The ore's name and a mark's words have a dark plate under them, since a lit ore is as light as the letters.

## What it costs

The middle time of a frame on the processor, on a machine other sessions were using:

| | Before | Now |
|---|---|---|
| deep | 9.8 ms | 10.3 |
| vents | 10.1 | 10.6 |
| four divers and a fight | 10.1 | 11.1 |
| the crowded fight | 10.1 | 10.8 |
| reef at night | 13.1 | 13.6 |

Making the list is not in these: 6 µs on the reef by day, 32 in the deep, 38 in a fight. It is made in drawing and never in a step, so a late input costs none of it.

On an RTX 3070 frames take 1 to 9 ms at 1920x1080 with 4 samples, first frames among them, and they differ from the processor's by more than 8 levels in 0.07 to 0.41% of the middle, along edges. The lamps are 0.1 to 0.2 ms of that in the deep and in a fight. The browser was not timed with this game.

## The tests

`tests/lamps.rs`, 28 of them, and one in `tests/marks.rs` for the plates. They hold: the frame by day and in rooms as it was; nothing lit by what is off, out cold, docked or without power; no lamp that changes by 0.2 or more in a step in swims through the crowded places, nor at a hatch, over the rail, beside a base's wall, or as a pod lands; 28 and 4 at most; the edge of sight at 0.8 of what it was; the burn; the tiers by tilt and at night; the pools; ores, paints and hunters apart. Eighteen things were broken on purpose, one at a time, and each made a test fail.

## Still open

- **Lamps shine through rock and hulls.** In the engine's own study 2 to 5% of the lit pixels in the open should have been dark, and 12 to 15% at vents and in a cave. A friend's lamp over a tunnel lights the tunnel's floor.
- A cutter's beam comes on in one step, and so does its light: up to 21.6 levels on a tile of the frame.
- The PIKE over open floor has no pool the pilot can point to: her lamp lights the floor evenly there.
- What only a person can judge: whether the reef at night should have a clear pool, whether lights that swing and fade look right in play, and whether light through walls is noticed.
