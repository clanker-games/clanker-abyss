# Vessels and bases

How the crew's craft and bases work: what holds a diver, how one walks in a thing that moves, how parts attach. The numbers are in `tuning.toml`, the lists in the code named here. Units: 8 to a metre. A diver is 14 tall.

## A craft holds divers

A craft is a `Frame`, a place in the sea and a heading, and it is always level to whoever is inside: only the small sub, whose divers sit, is drawn tilted. A diver is in the water, on a craft's deck, or at one of its stations, and aboard a diver is kept by a place in the frame's own axes, x ahead, y right, z up. So:

- Nobody is carried. The craft moves; the places in it do not. A turn, a bump or a step made again by a rollback match cannot slide a diver through a wall.
- Where a diver is in the sea is worked from the frame when it is needed: to draw them, to hear from, for a creature to bite.
- Everything is plain data of the `World`, stepped the same on every window. There is no parent and child, and no physics engine: a deck is boxes and arithmetic, a few hundred comparisons a step for four divers.

The order of a step: divers' input, then crafts move (docked ones follow their host), then hulls (water, power, breaches), then bases, then divers walk by the frames as they now are. Seats act in seat order, and a station one diver holds is refused to the next.

## Walking inside

`src/craft/deck.rs`. A `Deck` is rooms (boxes of air), doors between two rooms on one floor, ladders between two floors, and stands, what one cannot walk through. A walker may stand where `Deck::stands` says, so `check_invariants` can ask the same question. Doors shut by a bit each: a shut door stops divers and water. The crafts' decks are consts, the bases' are made from their pieces.

The view inside is from the diver's own eyes: walls 26 units off leave no room for a camera behind the back. Inside, the hull's outside is not drawn, and the sea shows through the windows, which are openings in the walls.

## The hull

`src/craft/hull.rs`. A hull has points, power, and a share of water in each room.

- Damage takes points, and as it adds up it opens breaches, each at a place on a wall. A breach lets water in faster the deeper the craft is.
- Water levels out through open doors and falls down ladders. Shutting doors keeps it to one room. Pumps, which take power, drain every room slowly.
- A diver holds `use` at a breach to weld it. Water weighs the craft down: past a share she sinks whatever the helm says.
- Under her depth rating the hull is crushed, a little at a time and faster the deeper.
- With no power there is no drive, no pumps, no lights but the red ones, and the air goes stale. Every craft makes a trickle of power, so none is stuck for good.
- A large sub at 0 points is a wreck that floods and settles on the floor. She is not lost: weld her breaches, pump her out and mend her.

## Fittings and looks

`src/craft/fit.rs`, `src/craft/look.rs`. A kind of craft has slots, each of one sort: hull, engine, core, lights, sonar, weapon, store, room, bay. A fitting names its sort and the kinds it fits, and has effects, a table in `tuning.toml`. `Fits::stats` is the craft's numbers with everything fitted, and is the only place an effect is applied. A fitting is a good that Supply sells and drops; fitting one takes it from the crew's stores, and taking it off puts it back. Looks are paint, trim and a name made of two words, free, changed at the same console.

## Bases

`src/base/`. A base is a craft that does not move: a frame set on the floor and turned as its first piece was, and a lattice of cells 48 by 48 and 26 high. A piece fills cells and has ports, sides that join. Two pieces side by side join when both have a port there, and the join is a door, with nothing for the player to line up.

- Placing: the builder carries a kit, looks, and a ghost stands at the nearest cell that touches the base. Green says it may be placed, red says why not in a line: too deep, in the ground, nothing to join, blocked.
- Taking away gives the kit back, and is refused where it would cut the base in two or drop a diver or a craft in it.
- Strength: each piece loads the base by the depth, windows most, and foundations and plates bear it. Under 0 it leaks until that is put right. That is the depth limit.
- Power is made by turbines and heat taps, kept in cells, and used by what stands inside. With power the base makes air. Without, its air is used up.
- A dock pool holds a craft from below, charges and mends it.

## What a match and a save cost

A craft is under 1 KB as data and a base of 40 pieces about 4 KB. Decks of bases are made once a step for each base with a diver in it. What only shows, drips, sparks, a lamp's swing, is worked from the step count.
