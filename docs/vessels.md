# Vessels and bases

How the crew's craft and bases work: what holds a diver, how one walks in a thing that moves, how parts attach. The numbers are in `tuning.toml`, the lists in the code named here. Units: 8 to a metre. A diver is 14 tall.

## A craft holds divers

A craft is a `Frame`, a place in the sea and a heading, and it is always level to whoever is inside: only the small sub, whose divers sit, is drawn tilted. A diver is in the water, on a craft's deck, or at one of its stations, and aboard a diver is kept by a place in the frame's own axes, x ahead, y right, z up. So:

- Nobody is carried. The craft moves; the places in it do not. A turn, a bump or a step made again by a rollback match cannot slide a diver through a wall.
- Where a diver is in the sea is worked from the frame when it is needed: to draw them, to hear from, for a creature to bite.
- Everything is plain data of the `World`, stepped the same on every window. There is no parent and child, and no physics engine: a deck is boxes and arithmetic, a few hundred comparisons a step for four divers.

The order of a step: divers' input, then crafts move, then hulls (water, power, breaches) and docked ones follow their host, then bases, then divers walk by the frames as they now are: `Crafts::step`, then `World::step_vessels`. Seats act in seat order, and a station one diver holds is refused to the next.

## Walking inside

`src/craft/deck.rs`. A `Deck` is rooms (boxes of air), doors between two rooms on one floor, ladders between two floors, and stands, what one cannot walk through. A walker may stand where `Deck::stands` says, so `check_invariants` can ask the same question. Doors shut by a bit each: a shut door stops divers and water. The crafts' decks are consts, the bases' are made from their pieces.

The view inside is from the diver's own eyes: walls 26 units off leave no room for a camera behind the back. Inside, the hull's outside is not drawn, and the sea shows through the windows, which are openings in the walls.

Most of the sea is behind a wall from any one place, so `src/craft/sight.rs` works out what the eye sees through each window, pool, passage and open door, and the rest is not drawn: `World::sight_out` for the sea and `Inside::looks` for the rooms beside. What it leaves out can never be seen, which `tests/craft_sight.rs` checks by following straight lines. Anything new drawn under the water asks `Hides` with its middle and how far it reaches, or it costs its whole price to an eye aboard. A new kind of opening in a wall goes in `Inside::sight` too, or it shows an empty sea.

## The hull

`src/craft/hull.rs`. A hull has points, power, and a share of water in each room.

- Damage takes points, and as it adds up it opens breaches, each at a place on a wall. A breach lets water in faster the deeper the craft is.
- Water levels out through open doors and falls down ladders. Shutting doors keeps it to one room. Pumps, which take power, drain every room slowly.
- A diver holds `use` at a breach to weld it. Water weighs the craft down: past a share she sinks whatever the helm says.
- Under her depth rating the hull is crushed, a little at a time and faster the deeper.
- With no power there is no drive, no pumps, no lights but the red ones, and the air goes stale. Every craft makes a trickle of power, so none is stuck for good.
- A large sub at 0 points is a wreck: flooded, dark and on the floor. She is not lost. Divers patch her from outside, holding `use` by her hull, and at 60 points she lives again, with a little power, to be pumped out. One who stands at the damage console patches a hull with no breach open, on its power. A small sub at 0 points is gone.
- She is a row of balls to rock, to other hulls and to what bites, and a bite opens its breach in the room by the ball it was at. Her plates turn part of every bite, `thick`, so small teeth do little. A creature is pushed out of any hull or base it would swim into.

## Fittings and looks

`src/craft/fit.rs`, `src/craft/look.rs`. A kind of craft has slots, each of one sort: hull, engine, core, lights, sonar, weapon, store, room, bay. A fitting names its sort and the kinds it fits, and has effects, a table in `tuning.toml`. `Fits::stats` is the craft's numbers with everything fitted, and is the only place an effect is applied. A fitting is a good that Supply sells and drops; fitting one takes it from the crew's stores, and taking it off puts it back. Looks are paint, trim and a name made of two words, free, changed at the same console.

## At the posts

`src/vessels/hands.rs`. The helm of the large sub rings orders, astern to full, that stand with nobody there, so one diver alone can set her going and walk aft. With nobody of the crew aboard she stops. The rudder and the ballast are held. Her torpedoes and her shock are the gunner's while one is at the guns, by a periscope over the hull, and the pilot's while none is. `ping`, `decoy` and `lamp` work at the helm of any craft fitted for them, and `view` shows her from outside.

A small sub docks from below, in the large one's bay or a base's pool, with `use` at its helm within reach of the berth. Docked it is fed, mended, loaded and refitted, goes where its host goes, and is boarded from inside. A large sub lying still by a pool room is moored, which feeds and mends her too. What feeds it all is the base's own power.

A refit console works on the craft it stands in and on whatever is docked or moored by it. The TENDER's, in the wheelhouse, works on every craft beside her.

## The jetski

`src/jetski.rs`, and `src/vessels/ride.rs` for what `use` does by her. She is the first craft a crew buys: one rider astride, seen by friends and by themselves from behind, on the water and never under it, with no arms, no cutter and no hold.

- She moves after every other craft, in `World::step_vessels`, and gives way: she stops at or slides along the ground, rocks, hulls and bases, and what comes over her shoves her to the nearest free water. So nothing else asks where she is, but the large sub, who keeps clear of one on the hook.
- Her keel's places reach deeper than she does, so there is always water for one who gets off her. She may not go where a swimmer has no room.
- `Craft::vel`, `turn` and `lean` tell all that is drawn: the bars, her lean and her spray. Her wake, `jetski::Wakes`, is a `Decor`: foam that stays where it was laid.
- The boat's crane has a hook for one: `jetski::hook` is a `Berth` like a bay's, but it takes jetskis alone, `Berth::takes`. A rider within reach of it hooks her with `use` and stands on the deck by the crane; from there, `Does::Crane`, or from the water under her, `use` rides her again and she falls to the water. She hangs clear of the boat's ladders, which are found first by a swimmer who is not right under her. `Craft::swing` is what is left of her way up to it: the picture's ease, but in the state, since her place follows from it.
- `CraftKind::closed` is whether a pilot is shut up inside, as in the PIKE; `walked` whether there is a deck. She is neither.

## Bases

`src/base/`. A base is a frame set on the floor and turned as its first piece was, and a lattice of cells 48 by 48 and 26 high. A piece fills cells and has ports, sides that join. Two pieces side by side join when both have a port there, and the join is a door, with nothing for the player to line up.

- Placing: `build` takes a kit in hand, straight from the crew's stores, and `use` goes to the next kind. The builder looks and a ghost stands at the nearest cell that touches the base. Green says it may be placed, red says why not in a line: too deep, in the ground, nothing to join, blocked.
- Taking away gives the kit back, and is refused where it would cut the base in two or drop a diver or a craft in it.
- Strength: each piece loads the base by the depth, windows most, and foundations and plates bear it. Under 0 it leaks until that is put right. That is the depth limit.
- Power is made by turbines and heat taps, kept in cells, and used by what stands inside. With power the base makes air. Without, its air is used up.
- A sentry outside shoots the nearest thing that hunts, on the base's power: `src/base/sentry.rs`.
- A dock pool holds a craft from below, charges and mends it. A sub must fit under it, so it goes on a slope's edge or up a shaft.
- Who sleeps in a bunk wakes there after a loss and comes in there the next session, while the base has air. With no bunk one wakes in the rooms of the large sub or the base they were last in, unless they have been on the boat since: `Diver::quarters`.
- Who leaves the match or the session aboard a sub or in a base comes back where they stood, and one who has never been here comes in where the crew is, when that is far from the boat: `World::come_back`.

## What a match and a save cost

A craft is under 1 KB as data and a base of 40 pieces about 4 KB. Decks of bases are made once a step for each base with a diver in it. What only shows, drips, sparks, a lamp's swing, is worked from the step count.
