# Supply: goods, contracts, drops and dive gear

How the crew goes from a rig over a reef to a great sub in the trench. The code is `src/supply/`, the numbers a person tunes are `[supply]` in `tuning.toml`, and the rules are held by `tests/supply_*.rs`.

## The loop

1. Dive and gather: scrap, kelp, silica and copper on the reef, richer goods deeper. A pack holds little, and air is short, so a trip is a choice.
2. Come up on the rig, or aboard the boat once there is one: ore and parts go into the crew's stores by themselves.
3. At the terminal, send goods up for a contract, or sell what is spare.
4. A contract pays, and opens goods. Order them, and they drop from orbit: a light high up, a chute, a splash and a beacon. Swim out and open the pod, or bring the boat beside it.
5. Wear or fit what came, and dive deeper.

## Bought or made

- **Made**, at a workshop: parts (plate, wire, glass, weave, cell, alloy, core), simple dive gear (fins, lamp, satchel, steel tank, ribbed suit, cutter, bolt gun), torpedoes, and the rail spear, which orbit does not sell. Garnet, from the shallows, goes into a hatch, floodlights and an arc lamp, and jade, from the cobalt's depth, into a plated suit, a cargo harness and a shock lance: ways to what orbit sells, for a crew with more ore than credits. No contract wants either. Medgel, flares and patch kits are made by hand, anywhere, from the pack. A making whose parts are short makes them first, and one press on a contract makes all the parts it wants, so nobody presses a button forty times. The parts of a base are not made here but as a builder sets them, `World::makes_part`; the workshop's BASE shelf lists them all with what each takes, and only tells.
- **Bought and dropped**: whatever needs a yard. Better suits, tanks and tools, every vessel, every fitting, the parts of a base but the simple ones. Most simple gear can be bought too, for those with more credits than scrap. Scrap is sold on the shelf of parts once the fleet is refitted, at 5 apiece: a third cheaper than the plate it makes, and dear enough that nothing made of bought goods alone sells for more than it cost, which a test holds.
- **Made at a base alone**, at its fabricator, `Recipe::at_base`: the GRAMPUS's keel section, hull rings and great drive. So a base comes before her. `World::next_at_base` leads there. A save that had sent goods up for the old contract gets them back, `Contracts::refund`.
- Foundations, rooms, tubes, shafts, windows, lockers and lamps are made as they are set, from the stores.
- Orbit keeps the pattern of gear it has sold, `Supply::patterns`: a copy costs a quarter, `COPIES`, for everybody and for good, and sells for no more than that. It hangs on the crew and not on who is here, so nothing is gained by coming or going. By the model all of a crew have the abyssal suit after 162 minutes alone, 130 as two and 106 as four; before it was 154, 147 and 145.
- Selling a part always pays a little more than selling what it is made of, and never more than it costs to buy.

## Contracts

Contracts stand in five tiers. All of a tier may be worked at once, a few goods at a time, by anyone in the crew. The next tier opens when all of a tier are met.

| Tier | Contract | Wants | Opens |
|---|---|---|---|
| 1 Reef | First claim | scrap, copper | steel tank, satchel, hand lamp; the noise maker is open from the start |
| | Working kit | plate, wire, glass | the TENDER, the crew's first boat, the jetski, cutter, bolt gun, ribbed suit |
| | Footing | kelp, silica, plate | foundation, room, tube, hatch, shaft, extractor |
| 2 Shelf | Sea legs | plate, wire, glass | the Pike, torpedoes, her rivet gun, floodlights, sentry, turret |
| | Deeper lungs | weave, biogel | the Marlin, twin tank, plated suit, cells, brace, bunk, suit bay, headlamp, spare lung, TNT |
| | Power up | wire, glass, biogel | window, locker, fabricator, turbine, lamp, power cells, magnet, drill rig |
| 3 Slope | Slope survey | cobalt, biogel | alloy, arc lamp, shock lance, cargo harness, dock pool, uplink, shoulder gun, booster, the GRAMPUS's main parts |
| | Fleet refit | alloy, cells | thermal suit, composite tank, Pike plating and hold, heavy cutter, twin screws, cell bank, scrap by the pod |
| | Heavy keel | a keel section, two hull rings, a great drive | the Grampus, its first fittings, torpedo tubes for her and the Marlin, the Gurnard and its suit launcher, the dome |
| 4 Vents | Vent works | sulfur, alloy | heat tap, plating II, medbay, reactor, jolt coil, muffler, brimstone gun, sulfur warheads |
| | Long ears | sulfur, cells, glass | sonar, docking bay, jet fins, arc ring, echo mask |
| | Deep breath | alloy, weave, sulfur, biogel | abyssal suit, rebreather, Gurnard plating |
| 5 Trench | Lightfall | lumen, alloy | cores, rail spear, plating III, the Grampus's self-repair |
| | Quiet water | cores, cells | silent drive, decoys, Pike ribs |
| | Abyss charter | cores, alloy, sulfur | nothing: it is the end of the list |

A contract that wants parts says on its page what is still to be picked up for them, under TO FIND.

## The first boat

A new crew has none: it starts on the rig, and all that the first contracts want lies within a swim of it. `Good::Tender` opens with Working kit and costs the 250 that contract pays, so whatever the first contract's pay went on, she can be had at once. The two pay 370. There is one a crew, `Supply::has_boat`: ordered once, she is off the shelf, and a second is refused, `Refusal::OneBoat`. Ordered from the rig she comes down in its drydock, `Place::dock`, and nowhere else. `World::next_for` says to order her before anything of the third contract, Footing, whose 8 kelp grow 110 m off and farther: a long swim, and what the boat is for. She costs a lone crew some time: the hands of `tests/whole_game.rs` are through the whole game 5 minutes later alone, 3 as two and 1 as four than when she was given, after 42, 29 and 23 minutes. Nobody can be left with no boat and no way to one: ore by the rig grows back, sells from the rig, and `tests/platform.rs` counts it.

## Requests

Beside the contracts orbit asks for small jobs that never end, `src/supply/requests.rs`: something to earn by all game long, and the main thing once the last contract is met. They begin with the second tier, on the REQUESTS tab of the contracts' page, which is where the page opens when no contract is left.

- One of each sort stands open at a time: goods to send up, hunters to kill and, from the fifth tier on, a big one: the warden, six maws or a heavy order, with goods of its own beside the pay. The list is a table, `REQUESTS`: what is asked for is of the tier that is open or the one under it, and from the third up once all contracts are met. A part is asked for only when it can be made.
- Goods go up all at once or not at all, so nothing is ever half given. A hunt counts every kill of the crew's from when it is asked for, by hand, torpedo, arc ring, sentry or turret, `Requests::slain`, and is paid for by itself.
- They pay 1.5 to 2 times what their goods sell for. What orbit sells of them costs more than they pay, with what must be gathered counted at twice its worth, so no request is a way to print credits: `tests/supply_requests.rs` holds both. A cheap plate made of bought scrap is why none asks for plate.
- After one is met the next of its sort comes in 2 minutes; one let go, by two presses of LET GO, in 5: `[supply.request]`. The same never comes twice in a row. Which comes is worked from a count and a number taken as the first one comes, and not from the world's `Rng`, so every machine has the same and nothing else changes by it.
- No contract waits on them, and neither the panel over the scene nor the line of what is next tells of one while a contract is open. By the model of `tests/supply_balance.rs` a crew that meets every one on its way has the GRAMPUS no sooner. The hunters that come at a crew anyway count too, and that pays a little: the hands of `tests/whole_game.rs` have the GRAMPUS 2 minutes sooner than with no requests, after 31 minutes alone and 22 as four, and one alone the PIKE after 20 and not 28.
- How many were met gives the crew a rank, five in all, `RANKS`, from one to sixty. It is a title and nothing else.

## What to do next

A new crew always has a line of what is next, with how far it is and a mark at it: `src/lessons.rs` up to the first piece of gear, then `World::next_for` in `src/supply/needs.rs` to the last contract, by way of the PIKE and the GRAMPUS. It is worked out from the stores, the packs and the contract in hand (`gauges::current`: the first that is open, unless another is much nearer to done), so whatever they do first, it says the next thing. After the last contract it tells of the request in hand, `Supply::request_in_hand`, picked in the same way: what to gather for it, or which hunters to strike and where the nearest of them live. `Supply::needs` is a contract's raw goods and parts yet to come. Gear better than what a diver wears, at hand, comes before all of it.

From the first PIKE on, the line knows her too. Her pilot is told what she can cut, by her rating and her hold; a diver whose suit is not good for the ore that is short is sent to take her down or to order the suit. Aboard the boat it asks for torpedoes when her racks are nearly empty, and for a first base once its kits can be paid for. What it says of a base, once one is founded, is said within 27 m of it: the rest of the crew goes on with the contracts.

The jetski, 400 credits from the second contract on, is never asked for: what she costs is a third of a PIKE, and the line is the way to the PIKE. One who rides her is told where to ride.

The MARLIN, 1,600 credits from Deeper lungs on, is never asked for either: she is a second way to earn, by fighting. A hunt of three waves takes a pot of chum, 8 biogel, and leaves one alone 22 to 27 biogel and 2 to 4 prime catch over that, about 370 to 500 credits, and a crew of four twice that. By hands that never miss it is over in 60 to 90 seconds without the way there; nobody has timed people at it. The same water, 112 m round, gives nothing more for 8 minutes. The giant squid pays 3,500 and its cores, once in three of the game's days. Prime catch and the maw's heart are `Good::hunted`: they lie nowhere in the sea and nothing is made of them.

A PIKE, a jetski or a MARLIN that is lost is replaced for a quarter of her price, `Supply::price`. With no PIKE left that comes before the contracts: a crew that lost her with an empty purse had her whole price to earn again.

## Drops

- An order is paid for as it is sent. Every pod costs a fee, whatever is in it, so it pays to fill one: a pod takes 16 places of goods, a fitting or a base part being 4.
- A pod lands 130 to 230 units from the boat, off other pods, where the water is clear. It floats till it is emptied; nothing on the water is ever lost.
- A diver takes what fits their pack. Aboard, gear in a pack that is no better than what its diver wears goes to the stores, so a friend can put it on. Base parts and fittings are too big to carry: a diver puts a line on the pod with `use`, and the boat hauls it in from up to 52 m off, or it lies beside the pod for a second and a half. So a pod that came down among corals is never out of reach.
- A vessel comes down alone in a cradle, which lets it go on the water and is gone. `SupplyEvent::Arrived` says where, and the vessel's own code puts it there.
- Goods sold or sent up are paid for at once, and go in one lifter from the deck when the diver who sent them closes their page, `Supply::send_off`.

## Platings go one over another

Each plating is laid over the one before it and costs only the step: I, II and III for the GRAMPUS are 900, 1,300 and 2,300 credits, 4,500 for all three, and the PIKE's plating and ribs 700 and 2,900. So the first is worth buying on the way to the last. `Fitting::over` says what each is laid over, and the slot holds the outermost, whose effect is as it always was.

- An order for II with no I anywhere, fitted, in the stores, falling or in the basket, puts I in the basket too: `Supply::lies_bare`.
- Fitting II asks for I under it, "WANTS PLATING II" on the console, and lays on all that the stores hold. Taking the plating off gives back every layer, `Fits::change`.
- A save from before had III for one price and pays nothing more: `Supply::lay_platings` gives it, once, the layers under what it has. `Supply::layered` says it was done.

## Trade under the water

`uplink.rs`. Four places call orbit, and `World::supply_place`'s `Place` says what each may do:

| From | Orders | Sells and sends up | Where it lands |
|---|---|---|---|
| The boat, the rig | yes | yes | round the one of them its buyer is on; a first boat in the drydock |
| A base's uplink, `Part::Uplink`, 600 credits from Slope survey on | yes, with power | yes, with power | down its cable, into the stores |
| The GRAMPUS, at her stores | no | yes, on a float | |

- `Place::lands` is the one place that decides where a pod or a vessel comes down, but for the first boat, which has `Place::dock`. A pod with a fitting in it goes down the cable only when the base has a dock pool, where it can be fitted, and else to the rig, which has the drydock; the page says which before it is paid for. A vessel comes down on the water round the cable's float.
- An uplink stands in the corner of a room or a dome with nothing over it up to the surface, "blocked over it", and one to a base. A cable pod takes about as long as a pod by the boat and then goes down at 75 units a second: `Drop::cable` is the height of its foot. If the uplink is taken away meanwhile the pod floats, like any other.
- Everything sold and sent from the GRAMPUS while one page is open goes on one float, which leaves as the page is closed; the next is ready a minute later, `[supply.float] every`. It goes up from any depth, and is paid for at once.
- Its hum is heard by what is awake within `heard`, and calls a wave as an extractor does, of `strength`, twice that at `deep` and more for a larger crew aboard. By the boat and the rig nothing comes, as it never does there. So it is worth a full hold, and not a handful.

## Gear

Seven slots: suit, tank, fins, lamp, straps, tool, weapon. Each piece is a level of its slot, and each level is better in every way than the last. A diver's `Stats` are all another module reads. Below 240 units the water is cold and air goes faster without a warm suit; below what the suit is good for the deep wears the diver down, slowly at first.

## What a suit bay fits

`rig.rs`. Beside the seven slots a suit takes attachments, at the rig of a suit bay in a base and nowhere else. There are four places on a body and two things for each, so a diver chooses:

| Place | One | Or the other |
|---|---|---|
| Helmet | Headlamp: a lamp of 200 units where one looks, beside the one in the lamp slot | Echo mask: `ping` shows ore and creatures within 420 for a while, every 10 s |
| Shoulder | Shoulder gun: one hit of 1 every 1.25 s at the nearest hunter in 150 that it has a clear line to | Jolt coil: stuns what bites for 2.5 s, 0.4 s for what has 40 health or more, once in 25 s |
| Back | Booster: `boost` pushes at 165 units a second for 0.6 s, once in 8 s | Spare lung: 30 s of air after the tank and before any flask, filled again where one breathes |
| Belt | Magnet: pulls in loot within 80, and picks up what lies on the floor within 60 | Muffler: a cutter and weapons are heard half as far |

- How many work at once goes by the suit, `[supply.rig] holds`: 1 with none, then 2, 2, 3, 3. Who goes back to a lesser suit keeps all they had, and the last ones fitted stand idle.
- An attachment is made as it is fitted, from the stores, and goes in the stores when it comes off. None is sold, bought or in a workshop's list. The jolt coil, the muffler and the echo mask take sulfur.
- What is on is `Kit::rig`, saved by its `on` and `spare`; waits are not kept. Ask `kit.works(good, tuning)`, never `rig.on`.
- The gun is small on purpose: it kills a snapper in 1.3 s and a warden not in 90. It shoots nothing that does not hunt, and is heard within 40 units.

## Weapons and what floats loose

`hands.rs`. The knife and the shock lance reach a little ahead; a bolt flies to the first thing it meets; the rail spear strikes everything on its line. None is loaded: the wait between strokes and the noise are what they cost. The lance stuns, which is how one diver gets away from a maw. The brimstone gun's slug is one of `src/arms.rs`'s shots: it flies, and bursts on what it meets. `World::would_strike` says whether what is in hand would hit now, for the cross.

Three goods are thrown, `src/thrown.rs`, with `decoy`, and `ping` goes to the next: a noise maker, which is prey to all that hunts for 15 s and draws them off the crew; TNT, 3.5 s from the hand to the blast; and a flare. The last kind picked is `Kit::throws`. What each weapon is worth is measured by `cargo test --test combat better -- --nocapture`: four hunters at one diver take 12 s and nearly all their health with the knife, 5 s with the bolt gun, 8 with the lance, 4 with the brimstone gun and 6 with the rail spear. A kill leaves biogel in the water, but not one by a sentry or a turret, and a diver takes it up by swimming to it. A lost diver's pack stays where they fell until someone fetches it.

## Several players

The purse, the stores, the contracts and the drops are the crew's. The pack and what is worn are each diver's, by member. Every act is a `Command` given to `Supply::act` with who asks and where they stand, so two players may order in one step, and the second is told when the purse is empty.

## In play

`src/supply/world.rs` is where the game calls all of it: `World::supply_step` once a step, `World::supply_turn` for each diver, `World::supply_place` for what they may do where they stand. Orbit is called from the boat, the rig, a base's uplink and, to sell, the large sub: "Trade under the water". The stores and the pack's page are at hand in the large sub and in a base too, and a workshop where there is a bench. An event of supply is `Event::Supply`, heard from the diver or the drop it is about, or by the whole crew.

- Torpedoes and patch kits come out of the stores: the boat loads a sub beside it with what there is, and a patch kit used beside a craft mends 60 points of its hull.
- A lamp lights the dark: with none, what is near grows dim below 170 units and at night. `World::lamp` is the reach of a diver's lamp, of a craft's, or of a flare that burns near, and it pushes the murk back; what a lamp lights is `docs/lights.md`.
- `tests/first_hour.rs` plays the first hour with a player's inputs alone, and orders both subs. `HOUR_SHOTS=out/hour cargo test --test first_hour` draws each part of it. Its hands do in a minute and a half what `tests/supply_balance.rs` gives a crew seven minutes for.
- `tests/first_sub.rs` plays from the deck to the first PIKE, alone and as four, all by inputs: 9 to 12 and 5 to 9 minutes, by the luck of the game, for hands that never stop to think, where the model says about an hour for people. It holds that no wait is long, that the line of what is next is never empty and that it fits. `cargo test --test first_sub -- --nocapture` prints both evenings (`EVENING=7` is another game), with what each diver's time went to and what they were told.
- `tests/whole_game.rs` goes on from there. What it said of the way from the PIKE to the GRAMPUS on 2026-12-22, three seas each: alone 41, 38 and 41 minutes in all, 10 of them saving after the last contract with nothing else to do, before cobalt paid 30 for 22 and the GRAMPUS cost 4,000 for 4,800; 31 each and 4 of saving after. As four 30, 29 and 32, then 24, 27 and 31. On 2026-12-27, with a base to build and the GRAMPUS's main parts to make there first: 33 and 32 alone, and 51 in a sea where the hands spent 16 minutes of it caught on the sand cay; 28, 23 and 25 as four. With all of that night's work in one game, six seas each: 34 to 40 minutes alone, 24 to 27 as two and 20 to 26 as four, and out cold 0 to 4 times on the way; v0.8 by the same hands takes 32 to 35 alone and 20 to 22 as four, out cold 0 to 3 times.
- To try it: `cargo play` with `start = "shop"` in `tuning.toml`, on the boat with credits, full stores and three tiers met; `dusk` and `deep`, a diver in the gear for the slope and for the trench.
