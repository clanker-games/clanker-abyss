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

A ladder is `use`, `Prompt::Ladder`: one press sets `Diver::climbs`, and `Aboard::taken` brings the diver to the ladder and all the way to its other floor, 40 units a second, `CLIMB` in `src/vessels/hands.rs`: 0.65 s for a base's. The line on screen says up or down by the floor they are on; on a middle floor, with a ladder each way, it is down for who looks down. A press on the way turns them back. `a` and `b` still climb by hand, for one who wants to hang there, and take over from it. One by a ladder welds a breach only while they look at it, so a flooded room is climbed out of. `tests/ladders.rs` holds this.

A floor has a hole where a ladder goes through it, `interior::WELL`, and so has the ceiling under it: what of the slab is left is drawn round it, `round_holes`, and the well is lined. The game's walker does not know of it, for a diver walks over it: a grating lies in it, which one sees through, and it slides aside for who climbs, `lid_for`, `Inside.lids`. `Inside::sight` looks through wells as it does through doors, up to eight floors one way. So an eye on a ladder is never in a floor or out in the sea between two: `tests/climb.rs`, `cargo run -q --release --example climb`, the start `shaft`.

The GRAMPUS has two ways out: the pool in her dive room, and the hatch in her back over the command room, `grampus::TOP_HATCH`, whose inside is a ladder, `What::TopHatch`. `grampus::way_by` says which one a diver outside is at, and `ways_from` where one comes out: over her back, or in the water by her shoulder where her back is out of it, for a diver swims and does not walk there. `src/passage.rs` is how it is seen, `Way::Shaft`. `tests/hatch.rs` holds both.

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
- With `Fitting::SelfRepair` in a room slot the GRAMPUS mends herself, `src/craft/mender.rs`, `[vessels.mender]`: the oldest breach first, one at a time, each in 10.5 s where a hand takes 1.5, then 2 points a second while none is open. It takes power for both and leaves her a quarter of all she holds, does nothing for a wreck, nor where she is deeper than she is rated for. The panel and the damage console say what it does now, and a small crawler is seen at the breach, `World::mends`. It is for the way home: only hands close breaches as fast as a fight opens them.
- She is a row of balls to rock, to other hulls and to what bites, and a bite opens its breach in the room by the ball it was at. Her plates turn part of every bite, `thick`, so small teeth do little. A creature is pushed out of any hull or base it would swim into.

## The rig

`src/rig.rs`, drawn by `scripts/art_rig.py`. It is a craft that never moves, `CraftKind::Rig`, so walking, stations, ladders and prompts are those of a boat. Every world has one, `Crafts::rig`, at `rig::AT`: a work deck 9 units over the water with a deck on top of it, and beside it the drydock, a channel 110 wide and 300 long between a quay and a pier, open in the north, with a gantry over its south end.

- A new crew stands on it with no boat, `start = "platform"`. `Crafts::tender` is the boat, if there is one, and `Crafts::home` the boat or else the rig. `World::home_of` is the one of the two that is nearer to a member: who goes out cold wakes there.
- It has what the TENDER has for a crew: orders, bench, stores, chart table, full tanks, and it mends, loads and empties the craft within `[boat] reach` of it, hauls in pods and lifts base parts. It has no cranes: a PIKE's davit and the jetski's hook are the boat's. It cannot be hurt, and nothing hunts by it.
- `use` takes one over from a deck to a craft that lies beside it, `World::step_across`, where that one's ladder is in reach and both lie still. Its ladders inside the drydock stand where a boat's middle is, so change them with `rig::CRADLE`, where she comes down.
- Boats meet its decks as a box, `rig::meets`; swimmers, subs and creatures its legs and bars as capsules, `rig::in_rig`, part of `seabed::solid`. A PIKE goes under it between the legs, and the GRAMPUS fits the drydock at any depth.
- In every start but `platform` it is the last of the crafts, and a save with none gets it at the end, so a place in the list still names the same craft. `tests/platform.rs` holds all this and `cargo run -q --release --example rig` draws it to `out/rig/`.

## Fittings and looks

`src/craft/fit.rs`, `src/craft/look.rs`. A kind of craft has slots, each of one sort: hull, engine, core, lights, sonar, weapon, store, room, bay. A fitting names its sort and the kinds it fits, and has effects, a table in `tuning.toml`. `Fits::stats` is the craft's numbers with everything fitted, and is the only place an effect is applied. A fitting is a good that Supply sells and drops; fitting one takes it from the crew's stores, and taking it off puts it back. Platings lie one over another, `Fits::layers`: "Platings go one over another" in `docs/supply.md`. Looks are paint, trim and a name made of two words, free, changed at the same console.

## At the posts

`src/vessels/hands.rs`. The helm of the large sub rings orders, astern to full, that stand with nobody there, so one diver alone can set her going and walk aft. With nobody of the crew aboard she stops. The rudder and the ballast are held. Her torpedoes and her shock are the gunner's while one is at the guns, by a periscope over the hull, and the pilot's while none is; the gunner has a second eye under her keel, below. `ping`, `decoy` and `lamp` work at the helm of any craft fitted for them, and `view` shows her from outside.

`src/vessels/guns.rs` is the gunner's two eyes. `view` at the guns goes from the periscope over the sail to a glass eye in the keel, `grampus::BELLY_EYE`, and back; `Diver::outside` says which, so it is in the state and friends agree on it. Where the floor is too near, the belly view is shut and says so, and an eye that is there goes back up. The panel counts the hunters that only the other eye would show. A torpedo flies to what lies under the cross, `under_the_guns_cross`, and leaves a tube by the eye that aims it if the way is clear of her hull, else the bow or the stern, `torpedo_line`; the lock asks the same function. All of it is worked from the state, as shots go by it.

The arc ring, `craft/gear.rs`, answers each shot: `Gear::shock` gives what it struck or why it did not fire, and `hands.rs` tells the one who fired. Its line in the panel says how many are in reach. The bolts to each creature are drawn, from inside through the windows too. One whose eye is in the rooms saw nothing of it before.

The PIKE has a second weapon slot, the last of her slots, so that an old save's stay where they were, `Fits::grown`. With the rivet gun in one `fire` is the gun and `build` the torpedo; without it both are the torpedo. `Fitting::Warheads` makes a craft's torpedoes `Shot::Sulfur`.

A small sub docks from below, in the large one's bay or a base's pool, with `use` at its helm within reach of the berth. Docked it is fed, mended, loaded and refitted, goes where its host goes, and is boarded from inside. The boat has a berth for one too, under her davit: "The boat's cranes" below. A large sub lying still by a pool room is moored, which feeds and mends her too. What feeds it all is the base's own power.

Craft are fitted out in the rig's drydock and by a base's dock pool, and nowhere at sea: `World::may_refit`. The rig's console, `Does::Refit`, works on every craft that lies still in the drydock, `Crafts::dry_docked`, and on what is docked or moored in one; the pool's on what is docked or moored by it. The GRAMPUS's own console paints and names her and what is in her bay anywhere, and refuses a fitting where she may not have it, with where she may, `hands::NOT_HERE`.

The chart is read at two places: the TENDER's chart table, to port as one comes into the wheelhouse, `Does::Chart`, and the round table of the GRAMPUS's chart room, `Post::Chart`. The boat's is read from anywhere near the table by one who looks at it, `Sight` of its station, which goes before the wheel and the refit console for them and for nobody else. Both open `Page::Chart`, which `src/chart.rs` works and draws: what the crew has charted, and the pins they set on it.

## The GURNARD, the walking suit

`src/walker.rs`; its numbers are `[walker]` and `[vessels.walker]`. Its name for players is `walker::NAME` and the three consts by it, so it can be called anything: the code and the saves say `walker`.

- It is `CraftKind::closed`, as the PIKE is, so its driver, its camera and its prey go the PIKE's ways; `CraftKind::small` is either. It moves after every hull that does not give way to it, `walker::step` in `World::step_vessels`, and stands on what a ball as wide as its foot finds under it: floor, rocks, the wreck, a base or the GRAMPUS.
- `Craft::legs` is all of its own state: where each foot stands, how far through its step the one is that is lifted, the pressure in its jets, a blow and the drill. A foot that is down is not moved until it is lifted, so it never slides; `walker::limbs` works hips, knees, arms and hull from that for the picture alone, and `tests/walker.rs` holds that no part jumps.
- Its weapon slot takes `Fitting::Launcher`, a shoulder launcher of `[vessels.walker]`'s `torpedoes` tubes: `build` fires one from its two mouths by turns, `World::launch`, at what is under the cross. It is a `Shot::Small`, with a burst of its own, `[walker.small]`, which reaches less than the PIKE's and is safe a little off from the suit. The boat and the rig load two of them out of each torpedo in the stores, `SMALL_A_TORPEDO`. The noise makers go in the same slot, so a suit has one or the other.
- A blow lands `LANDS` steps after the press, on the nearest thing before it. What has 30 hits or more is not thrown by one. The drill is a `Cutter` of its own, louder work than a laser's and faster, and takes a hit every `drill_every` steps from what it is held to. A landing faster than `STOMPS` hurts all round its feet.
- Aboard, it and the PIKE are boarded at their stations or by looking at them within `BOARDS_FROM`, `World::berthed_before`; one at the foot of the ladder climbs.
- It comes up no higher than `walker::TOP`, under the boat's keel. It has no crane on the boat, which mends and empties it as it stands near. It is fitted out standing on the floor of the rig's drydock, which it walks into from any side, or in a cradle or a pool that lies where that may be done.
- Its berths are a cradle in the fore corner of the GRAMPUS's bay, `dock::cradle`, which she has without a fitting, and a base's pool, which holds a PIKE or it. `Berth::free_for` says whether one has room for a kind. Where there is no water under the cradle it is let go beside the hull, the first free one of `grampus::CRADLE_DROPS`.

## The PIKE on the water

`src/sub.rs`. She has no state for it: how far she is up follows from `pos.z` alone, so a late input, a late friend and a save need nothing more.

- Under `SKIN`, 10 deep, she hangs where she is left. Over it she floats up by herself, with nobody in her and with no power too, to `AFLOAT`, where she rides the swell, more of it the higher she is, and lies nearly level however her pilot looks. She drives level there. A look more than `DIVES` down on the way she drives, or `b`, takes her under; a tap of `b` only dips her.
- The eye is on the side of the water her canopy is, `sub::up`: it hops through the waves' skin once each way, about 11 units, and is eased up or down on both sides of that. Where rock or the boat's hull stands behind her, or on the water any hull with decks or a PIKE on the davit, it comes nearer at once and goes back little by little, `World::free_sub`, on the line `sub::eye_line`. With a little more room than it needs it begins before that, slowly, so it does not swing from rock to rock. Nearer than 21 units she is not drawn for her own pilot.
- An eye over the water sees her whole through the water, and in the clear only what is out of it: her solids are cut at three heights by `scripts/pieces.py`, `pieces::DRY`. So whatever is drawn in the scene over the water lies on her lower half. The boat's ladders are cut at the waterline too, `boat_ladder_top` and `boat_rope_top`, and a diver's parts in the water are left out of that scene while she stands before them, `sub::covers`.
- What holds her over the water lets her fall, `pos.z` over 0: she drops on the water and keeps her way. `sub::HIGHEST` is as high as the checks let her be.
- The boat's hull is solid to her wherever either goes. After all have moved, `out_of_the_boat` puts her out by the nearest of three ways, her side, under the keel or past an end, 5 units a step at the most and never through a rock, and takes off only the speed she has into the hull, so she slides along it. Where the nearest is more than a step off, as over a floor with no room under the keel, she goes back to where she was before the step if that is clear of the boat; and where all three are shut by rocks, out by any way round about. It asks `boat::BLOCKS`, those that begin under the water. She passes under the keel from about 25 deep.
- A large sub or a base she is in at the surface shoves her out by the same 5 a step, `pushed_out`. Between one and the boat she is never put back to where she was if that is in the other, or the two would hold her: she goes on out of both, by 10 in a step at the most.
- Her torpedoes, and the large sub's, run level under the waves at `arms::RUNS` and do not leave the water. What hunts bites her on the water too.

## The boat's cranes

`src/craft/dock.rs`, `Crane`: `JETSKI` over her port side and `PIKE`, the davit, over the starboard quarter. `src/vessels/davit.rs` and `ride.rs` are what hands do by them. `tests/davit.rs` and `tests/jetski.rs` hold it all, and `examples/afloat.rs` draws the davit: `hoist`, `hung`, `dusk`, `lower`.

- Each is a `Berth` with `crane` set, and both have the boat for their `Host`: `Berth::takes` tells them apart, so ask for the host and the kind together, as `Crafts::taken` gives them. `docked_in` is the PIKE of a host and `hooked` the jetski.
- What is taken goes up by itself. `Craft::swing` is what is left of the way, in the boat's frame, and the only state there is: with nobody at her helm a PIKE is drawn up, `dock::hang`, and with a pilot let down, `dock::lower`, so a pilot who leaves half way, by the key or the match, has her drawn up again. A save does not keep the swing: she hangs at the top.
- A PIKE comes out from the boat's side first, turns as far as her nose and tail have room, and goes up then, or she would be hoisted into the hull. She is let go of `LETS_GO` over the water, with the boat's speed, and falls the rest: only where the water right under her is free too, and she goes along no farther than it is, for in the air nobody can steer her.
- Her pilot docks with `use` within `HOOK_REACH` of the place under the davit, but not from under the keel, and stands on the deck at `Does::Davit`. From there `use` boards her once she is drawn up, `DRAWN_UP`, so of two who press to lift her neither is put in her, and where there is no water under her the line under the cross says so, `kept_up_for`; or it lifts one that lies by the boat with nobody in it, `Prompt::Lift`.
- She is let down only where there is water for her, `dock::is_clear`, which goes by the boat as she lies level, for a wave would change its mind. Over a shoal nobody boards her, and one on the way down goes up again.
- While the crane has her she neither shoots, cuts, pings nor is bitten, and she is neither in the water nor a wall to anybody: what the land stops of her is `dock::hung`, which `boat::steer` counts as keel, unless it is in the land already.

## The jetski

`src/jetski.rs`, and `src/vessels/ride.rs` for what `use` does by her. She is the first craft a crew buys: one rider astride, seen by friends and by themselves from behind, on the water and never under it, with no arms, no cutter and no hold.

- She moves after every other craft, in `World::step_vessels`, and gives way: she stops at or slides along the ground, rocks, hulls and bases, and what comes over her shoves her to the nearest free water. So nothing else asks where she is, but the large sub, who keeps clear of one on the hook.
- Her keel's places reach deeper than she does, so there is always water for one who gets off her. She may not go where a swimmer has no room.
- `Craft::vel`, `turn` and `lean` tell all that is drawn: the bars, her lean and her spray. Her wake, `jetski::Wakes`, is a `Decor`: foam that stays where it was laid.
- The boat's port crane has a hook for one, `dock::JETSKI`. A rider within reach of it hooks her with `use` and stands on the deck by the crane; from there, `Does::Crane`, or from the water under her, `use` rides her again and she falls to the water. She hangs clear of the boat's ladders, which are found first by a swimmer who is not right under her. `Craft::swing` is what is left of her way up to it: the picture's ease, but in the state, since her place follows from it.
- `CraftKind::closed` is whether a pilot is shut up inside, as in the PIKE; `walked` whether there is a deck. She is neither.

## The MARLIN

`src/marlin.rs` is her hull, deck, steering and drawing, `src/hunt.rs` all that is done from her deck: the crew's armed fishing boat, 124 units long, bought beside the TENDER. `[marlin]` in the tuning holds how she handles and `[marlin.hunt]` the rest; her solids are `scripts/art_marlin.py`'s, to the same measures as `BLOCKS` and `MOUNTS`, so change them together. `tests/marlin.rs` holds it all, by the hands of `tests/hunters/`, and `examples/fishing.rs` draws a hunt as strips of film.

- She moves in `World::step_vessels` after the TENDER and the large subs and before the jetskis, and gives way to the larger hulls, `marlin::others`. `boat::go` is one step of a boat under a hand, hers and the TENDER's. The boats are solid to a PIKE alike.
- Her posts are `marlin::MOUNTS`: the harpoon, the ball turret under her keel, the winch. One who stands to one is `At::Mount`, and `marlin::stand_to` holds them behind it. The helm has the harpoon while nobody stands to it, `World::gun_of`, and rolls the charges, which are her `torpedoes`, loaded by the TENDER out of the stores.
- The ball, `marlin::BALL`, is a glass one with two repeaters, entered by the hatch in the deck behind the wheelhouse. `Rig::drop` is how far it is down: it goes down while somebody is in it and there is water for it, `marlin::ball_room`, and up again twice as fast, so over a shoal it is drawn up and does not shoot, and the strip says why. It looks all round and as far up as the keel lets it, `marlin::tilts`, and its eye is always under the water. With nobody at the helm its gunner steers her with the keys of the helm at half her speed, `[marlin.ball] creeps`: so one alone hunts from it. Nothing of what a gunner looks through may hide much: the frame is few and thin ribs, and the glass is drawn only for an eye outside.
- `Fitting::Tubes` gives her six torpedoes, half of what a large sub gets, fired from the ball by `mine`; `Fitting::Warheads` makes them sulfur. She has two weapon slots for them, the last of hers, which an old save gets empty. The TENDER loads them. A diver whom an old save has at a side gun stands on her deck.
- `World::deck_sight` is the eye of one at a post or her helm. It is worked from the state alone and never from a `Decor`, since shots go by it: what lies under the cross is shot at, a creature a little ahead of where it swims.
- `Craft::rig` is the state of her deck: each gun's aim, wait and heat, the harpoon's line, how much of the winch's is out and what hangs from it, and who came for it. Only the load is saved. `World::hunt` is what is on its way from her: shots and charges, and where the sea is fished out.
- The call: `World::call_heard` says whether what hangs there is heard, and why not, which the winch's strip shows. `hunt::answers` is the table of what comes, by the zone, the depth and the wave; a third more come for each more of the crew aboard. They come by `Life::send`, from out of sight, and run in shallow so that who is on deck sees them, with foam over their backs, `draw_risen`.
- She is prey only while a call is out or its hunters are about, and 10 seconds after, `Rig::prey`, with somebody aboard: a row of six balls as wide as her hull. At any other time nothing minds her, nor by the TENDER.
- A maw's heart on the hook, let down where the water is deep enough, brings the giant squid, `Life::call_squid`: the one there is, with the wounds it has, and nothing while it is dead. It takes hold of her by the side, `seize` in `src/squid.rs`, and not from under her keel, where the ball and the harpoon both bear on it. It lets go once it has been hit enough, flees once behind its ink and is back.
- A round or a harpoon in the squid's eye counts three times, as any hit there does. What her guns kill is buried by `Life::bury`, so a dead leviathan is remembered and paid for.
- What floats near her is gaffed into the stores, a pack that a diver lost too.
- Lost, she sinks as a PIKE does and is replaced for a quarter. The pump in her helm's seat mends her while `use` is held.

## Bases

`src/base/`. A base is a frame set on the floor and turned as its first piece was, and a lattice of cells 48 by 48 and 26 high. A piece fills cells and has ports, sides that join. Two pieces side by side join when both have a port there, and the join is a door, with nothing for the player to line up.

- Placing: `build` takes a kit in hand, straight from the crew's stores, and `use` opens a page of all the parts to pick from, `Page::Parts` of `src/supply/screens.rs`: its columns go by `Part::goes`, so a new part of `Part::ALL` is on it, and in the workshop's BASE shelf, by itself. The builder looks and a ghost stands at the nearest cell that touches the base. Green says it may be placed, red says why not in a line: too deep, in the ground, nothing to join, blocked.
- What stands outside and bears nothing, `Part::stands_alone`, a turbine, a heat tap, a lamp, a sentry or a rig, need not touch the base: on level ground within `near` of a cell of it, 30 m, it stands by itself where the builder looks, `Piece::alone`, its foot in the base's frame. It is on no cell and bears no depth, and is the base's in all else. A cable drawn along the floor ties the two, `draw_cable`. Who looks right at a free cell of the base sets it there as before. It is refused on steep ground, in a rock, on another, before a hatch and under a pool, and the last cell near one is not taken away. The start `outpost`.
- Taking away gives the kit back, and is refused where it would cut the base in two or drop a diver or a craft in it.
- Strength: each piece loads the base by the depth, windows most, and foundations and plates bear it. Under 0 it leaks until that is put right. That is the depth limit.
- Power is made by turbines and heat taps, kept in cells, and used by what stands inside. With power the base makes air. Without, its air is used up.
- A sentry outside shoots the nearest thing that hunts, on the base's power: `src/base/sentry.rs`. What it or a turret kills counts for a hunt and leaves no biogel, `LifeTuning::leaves_alone`, or a base left running would earn without end; a maw's heart is still there.
- A suit bay, `Part::SuitBay`, is a room of one cell whose rig stands in one of its corners, with a rack and shelves in the others: it takes hatches and windows in its walls and nothing in its corners. On the rig, `Post::Rig`, a diver sees themselves from in front while the arms work, `World::rig_view`; one at a time stands there, and it needs power. What it fits is in `docs/supply.md`.
- An uplink, `Part::Uplink`, stands in a corner of a room, one to a base, with a cable to a float on the surface: at it one orders and sells, `Post::Uplink`. `docs/supply.md` has the rules.
- A dock pool holds a craft from below, charges and mends it. A sub must fit under it, so it goes on a slope's edge or up a shaft.
- Who sleeps in a bunk wakes there after a loss and comes in there the next session, while the base has air. With no bunk one wakes in the rooms of the large sub or the base they were last in, unless they have been on the boat since: `Diver::quarters`.
- Who leaves the match or the session aboard a sub or in a base comes back where they stood, and one who has never been here comes in where the crew is, when that is far from the boat: `World::come_back`.

## Extractors, turrets and the rig

`src/works.rs`, its numbers in `[works]`. An extractor and a turret stand on the ground with no base; the rig is a part of a base, `Part::Rig`, and its drill is in `Works::drills` with the piece's id. All of them are set with `build`, as `Goes::Ground` parts, by `World::aim_works` and `place_works`.

- An extractor stands on a node that is cut by hand and takes ore as long as it runs and one of the crew is within `near`. It keeps `holds` pieces. A diver takes them with `use`; a PIKE or a GRAMPUS within `hose` of it takes them by itself, `World::hosed`.
- The rig cuts up to `rig_ores` nodes in `rig_reach`, needs `rig_uses` power a second, and gives to the crew's stores.
- While one runs its hum adds up, `Drill::hum`, and calls waves by `World::send_wave`: the first after 40 s, then one each 50 s, with (2 + 2 a wave) times 1 to 2 and more for the depth, 2 for a rig, and 0.6 more for each of the crew near but the first. After 14 waves they grow no more. Stopped, it forgets a wave each 30 s. The next waits while 10 of the last are about, so none may be stuck: a wave wakes in no cave, and one that swims into one and cannot get on wakes anew in open water, unseen, `Life::free_the_trapped`.
- What the waves do, by `tests/works.rs`: an extractor with nobody to defend it breaks after 101 s at copper, 87 at sulfur, 67 at lumen. Two turrets hold copper and sulfur for 12 minutes, four at lumen fall after 7. A rig with three sentries stood 12 waves in 10 minutes.
- Starts: `extract`, `rig`, `siege` on the sulfur pan, `outpost` for parts that stand by themselves, `shaft` and `tower` for rooms on rooms.

## What a match and a save cost

A craft is under 1 KB as data and a base of 40 pieces about 4 KB. Decks of bases are made once a step for each base with a diver in it. What only shows, drips, sparks, a lamp's swing, is worked from the step count.
