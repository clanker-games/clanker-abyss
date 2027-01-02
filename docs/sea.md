# The sea

Two drowned craters side by side, 9,216 units from west to east and 6,144 from north to south, 8 units to a metre, so 1,152 m by 768 m and 136 m deep. North is up the map and deeper. The west one was the whole sea until v0.8 and every place in it is where it was; between the two its old east rim stands as a ridge of islands with three ways through, `heights::GATES`. `src/heights.rs` is its shape, `src/seabed.rs` what stands on it, `src/dens.rs` who lives in it. `python scripts/sea_map.py` draws it from above, and `cargo run -q --release --example view -- list` from its best places.

## Zones, and what each is for

Depths are of the floor, but for the shallowest and the deepest twentieth.

| Zone | Depth in units | What it looks like | What it gives | What lives there | The tier it feeds |
| --- | --- | --- | --- | --- | --- |
| Sunlit reef | 45 to 115 | Corals of every color, sand lanes 92 deep, arches, a cay | Scrap, silica, copper, most of it loose; a little garnet | Drifters, skates, jellies, turtles, crabs on the sand; a few snappers at its edge | The first contracts, by hand from the rig |
| Flats | 75 to 180 | Grass, sponges, rocks; the level ground for a first base | Copper, silica, garnet | Snapper packs, skates, a clamper, a few turtles | The first base and suit |
| Kelp forest | 105 to 180 | Groves of giant kelp nearly to the surface, green water | Kelp, copper, garnet | Snappers in packs, a coiler, sharks | Weave |
| Ship graveyard | 170 to 265 | A freighter in three, swum through hold by hold; plates and pipes; torn nets, beds of sea pens | Scrap in heaps, cobalt, jade | Clampers, lancers, sharks, a great one | Hulls and the first sub |
| Blue hole | 65 to 330 | A round shaft in the reef, fans up its walls and a bed of sponges on its floor; its throat leads to the wall | Silica, cobalt, a little jade | Lights, a coiler | A short way down for a good suit |
| The wall | 200 to 675 | Terraces, spires, whips; fans and shelves of coral up to 100 wide; small gardens on some ledges | Cobalt, jade, torn hulls low down | Lancers that charge; sharks, two great ones; the whale shark, passing; the giant squid, over the ground between it and the trench | Alloy |
| The hollows | 210 to 550 | Caves and a great hall of columns; a door the large sub fits | Cobalt and silica, as thick in the caves as on the rock over them; jade | Coilers, clampers, lights | Alloy, with nowhere to flee |
| The vents | 480 to 670 | Smoke, tube worms, hot rock; the kiln under them | Sulfur, a little lumen | Cinders, emberwings | The thermal suit's tier |
| The trench | 420 to 1090 | Black water, lit trees 366 to 460 tall, great skeletons, an arch over the lane | Lumen | Maws, lancers in packs, and one warden | The last tier, in the large sub |

## The east

What a crew needs first and in the middle of the game lies here a second time, so that not all of it is round the rig; the vents' sulfur, the trench's lumen and the warden are only in the west. Its zones look and give as those of the west do and have names of their own, `Zone::title_at`.

| Part | Where, in units | Depth | What is there |
| --- | --- | --- | --- |
| Lantern reef, `Zone::Lantern` | An atoll round (7680, 4470) | 12 to 60, its lagoon 45 | A ring of rose, candle, antler, dome, plume and lantern corals, `scripts/art_atoll.py`; three mouths a boat goes in by, the widest toward the Gate; twice the garnet of the first reef, more loose scrap; jellies, skates, turtles, hardly a snapper |
| The light's isle | (7215, 4180), on the ring | Dry | The old lighthouse, which flashes twice in seven seconds and is seen from past the Gate, and the keeper's hut, where one mends as at the camp of the cay |
| East flats | Round the atoll | 90 to 150 | Level ground for a base at `heights::EAST_SITE`, (6960, 5330); copper, silica, garnet |
| Amber kelp | (8560, 4760) | 105 to 160 | Kelp, copper, garnet |
| The barges | (7060, 3330) | 236 | Two old wrecks: scrap, cobalt, jade |
| The east drop | North of y 3000 | 200 to 620 | Cobalt, jade, torn hulls |
| The galleries | A massif round (7980, 2260) | 320 to 440 | Three halls and passages, doors south, west and east |

- The Gate, about (6070, 4600), is the boat's way: between two tall islands, 130 deep. The shoals, (6100, 3490), are a narrow way for a PIKE. The deep gate, (6060, 2260), is the large sub's, 330 deep.
- Nine minutes into a world a crew that has not been there is told of the light, `World::told_of_the_light`.

## Lists that a save goes by

A save names a spot and a den by its place in its list. So the lists are laid in two passes, `seabed::Pass`: first the first crater's square as it was in v0.8, by the ground it had then, and after all of it what the sea has gained since. A test in `tests/seabed.rs` holds the first 11,664 spots and 396 dens to what v0.8 had. What stood where the old rim is open now went down with the ground.

On 2027-01-01 the owner found the first reef too near the surface to enjoy a swim over it, so all of it lies 4 m deeper, `LOWERED` in `src/heights.rs`; the blue hole's floor and the cay are where they were. The first pass still lays it by the ground it had, `seabed::floor_before`, so every spot and den kept its number and its place, and `seabed::settled` puts each on the ground there is. An extractor or a turret of an older save goes down with it, and a base stands on longer legs.

## Rules of the west

- The large sub's lane, `heights::LANE`, runs from the base's ground to the trench, 300 wide and free of anything that stands.
- The cay is the one place above the water to walk on, `src/shore.rs`: tanks fill there, one on the sand mends, by the camp as fast as aboard, and nothing hunts who has stood up in the shallows. The land round the crater is a wall.
- The rig, `rig::AT`, (3780, 4330), stands where the first reef ends: 68 deep off its west side and 125 to 140 under its drydock. What the seed grew where its legs stand is cleared and keeps its number, `rig::takes`, and a den of hunters within 480 of it holds jellies.
- Nothing that hunts lives within 480 units of where the boat starts, or 340 of the base's ground.

## The edge

The rim is a coast, `src/rim.rs`: beach, grass, woods and rock in layers, up to eight streams that fall to the sea, foam along the shore, hills behind it and peaks up to 1,100 units high behind those. Nobody lands there but on the cay. Under the water its wall is one dark rock with gardens on it: table corals and fans to 75 units down, great fans, sponges and whips to 190, black coral and glass sponges below, to 620. They are soft, stop nobody, and are not spots, so no save knows of them. All of it is worked from the shape of the sea and follows the map where that changes.

## Taking things

A node of ore is cut, a shard at a time and loudly. A loose piece, scrap and kelp are taken by hand with `use`, and nothing hears it. `Mining` keeps only what has been touched. A torn hull of the deep, `Stands::Hulk`, is cut like a node, and each of its four plates is three pieces of scrap. Kelp has grown again after 8 minutes and the rest after 48, where nobody is near.

`seabed::spots` lays the even grids, and after them `src/gardens.rs` what comes in clumps: seams of garnet and jade, the torn hulls, and what grows round the cobalt, from the graveyard to the hollows. Sea pens, great fans, glass sponges, black coral and tube anemones stand in gardens, thicker on a ledge and by the cobalt; feather stars sit on the rocks, and soft coral hangs from the roofs of the caves. The blue hole, too steep and too small for these, has a bed of its own, and fans flat against its walls. All of that growth is soft: it stops nobody. A save names a spot by its place in the list, so a new grid goes at the end, and a test in `tests/seabed.rs` holds the first ones where they were.

## Giants

`src/giants.rs` places what is as large as a sub or larger, from the shape of the sea and in no state, so every machine has the same: `giants::all`. Its solids are `giants.mesh`, by `scripts/art_giants.py`. A giant is no spot: it gives nothing, a save does not name it, and none may stand in the lane, on a site, in a landmark, by a box or in a creature's home. `cargo run -q --release --example giants` draws fourteen views of them with a sub for scale to `out/giants/`, `-- map` where they all are, and `-- film NAME` a drive ahead from one as twelve pictures.

| What | How many | Where | What stops a sub |
| --- | --- | --- | --- |
| Giant kelp | about 1,060 stalks in groves | The kelp forest, to a little under the surface | Nothing: it parts round a hull and before the eye, `giants::stalk` |
| Fans and shelves of coral | about 40 and 30 | The wall | A fan's stem and blade; a shelf's trunk and plates, with room for a PIKE under each |
| Lit trees | 45 | The trench, none within 290 units of the warden's home | Trunk and boughs |
| Skeletons | 4 | One in the trench, one by the vents, two at the wall | Each rib, joint and skull; a PIKE drives through all four, the GRAMPUS through three |

What is small stands thinner in the giants' zones, `thins` in `src/seabed.rs`, in patches, so there is bare ground between them. A spot that is thinned, or that a site or a skeleton cleared, keeps its place in `all_spots`, so saves hold, but does not stand: `stands_there(id)`, and `standing()` for all that do. `tests/giants.rs` holds all this.

## Four places worth a base

`src/sites.rs`, `SITES`: a field of 13 to 19 large nodes, against fewer than one on as much ground elsewhere, beside level ground where nothing stands. What it grows is laid last, after all the spots of v0.8.

| Site | Open ground, units across | What the field gives |
| --- | --- | --- |
| The copper field, flats | 340 | Copper, silica, garnet |
| The cobalt ledge, wall | 168 | Cobalt, jade |
| The sulfur pan, vents | 220 | Sulfur, some lumen |
| The lumen beds, trench | 220 | Lumen, some cobalt |

## The earlier crew's boxes

Two in every zone of the west, placed by hand in `src/finds.rs`, and seven in the east, where a keeper of the light had theirs: twenty-five in all, a white box and a flag, with a lamp that blinks twice and waits, seen from 640 units near the surface and 460 at the trench's floor. `use` opens one, once for the whole world: its goods go to whoever opened it, what does not fit floats by it, and the crew reads the two lines in its lid. Read in their order they tell how four divers went down and one was left. `cargo run -q --release --example finds` draws each.

| Zone | Boxes and what they hold |
| --- | --- |
| Sunlit reef | The mooring, beside the boat: flares, a patch kit. Under the cay: fins |
| Flats | Survey stakes: a hand lamp, glass. The drums: medgels, a cell |
| Kelp forest | The kelp cutters: a satchel, weave. The drowned buoy: air flasks, wire |
| Ship graveyard | The purser's box, in the middle hold: cells, plate. The blue container: a bolt gun, alloy |
| Blue hole | The bottom step: an arc lamp. The throat, in the tunnel north: cobalt, a cell |
| The wall | The pod that missed: alloy, torpedoes. Rope's end: alloy, medgels |
| The hollows | The dry camp, in the great hall: a shock lance. The crack: jet fins |
| The vents | The drill: alloy, cells. The warm place: a core, sulfur |
| The trench | Inside the ribs: two cores. The last lamp, by the old stern: a rail spear, a core |
| Lantern reef | The keeper's locker, in the lagoon by the isle: a steel tank, flares. The keyhole, in the swim under the ring: garnet, medgels |
| The east's others | The keeper's garden, on the flats: plate, glass. The drying line, in the kelp: weave, air flasks. The bargeman's box: cells, alloy. The long line, on the drop: torpedoes, alloy. The blue rooms, in the galleries: cobalt, a core |

## Creatures

Each kind has one way of going about it, `Kind::way`:

- Snapper, coiler, maw: swim at their prey, bite, fall back, come again. A pack comes from both sides.
- Lancer, warden: hold off, line up with their jaws open, then charge along a line. Whoever steps across the line is missed. A lancer keeps to the deep: it hunts for 4 seconds in the reef, the flats or the kelp, or at one who is there, `life.shallow_stay`, then swims home and lets all be for 15 seconds more, `shallow_rest`, unless one who came down after it strikes it there. One in the deep it goes for before one in the shallows. None starts after what is in the shallows, or comes to a noise there.
- Shark, great shark: rings its prey, `Way::Ring` in `src/sharks.rs`, drawing in for 9 seconds, turns in, goes through and is round it again. With blood within 170 units it waits two seconds and no more. Every bite on a diver and every death leaves some, `Life::blood`, for 12 seconds, and a shark smells it 360 off. With twice as many of them and more blood, hands of code went out cold 8 times a game alone; now it is 3. Over ground less than 170 deep a gray one only circles till there is blood. It hunts nobody on the reef or by the blue hole, unless it was sent, and nobody a leviathan is at.
- Giant squid: `Way::Grapple`, `src/squid.rs`. See Leviathans.
- Clamper: walks the floor, and springs at what is near over it.
- Cinder: walks, and spits embers from afar. Emberwing: flies over and lets them fall.
- Jelly and glow: drift, and sting what touches them. Skate and drifter: flee.
- Turtle and whale shark: the calm ones, `Kind::calm`, in `src/calm.rs`. They harm nobody, nothing harms them, and no sentry aims at them. A turtle glides about its home by the reef and the flats, no deeper than 90 units, comes up for a breath every 72 seconds, and lets a diver swim beside it; it flees from a blow or from a hull that comes at it faster than 34 units a second. There is one whale shark, some 185 units long, on a round of seven minutes: along the wall and the graveyard's edge and back by the open water, 105 to 320 units down, by the step alone, `calm::round_at`, so it is never put in sight. It rises over a base and slides aside from a hull or a diver. A test fails when the round comes within 8 units of rock, so look at `ROUND` after a change to the heights. It is as a wall to a diver and a PIKE, and a diver can push it no more than about 50 units off its line.

What charges into rock lies dazed, `Mood::Dazed`: a lancer or the warden, for 130 steps, and takes every hit twice. A coiler that bites a diver goes round them and squeezes until it has taken `[life.grip] coil_frees` or 4 seconds are over.

### Leviathans

The warden and the giant squid, `Kind::leviathan`, `src/leviathans.rs`. There is one of each, `Life::elders`, kept in the save: its hits, where it is, whether it is dead and for how long. One out of sight mends a hit in 10 seconds.

- They give nobody up nearer than 1,500 units that they have seen in the last 40 seconds, `[life.leviathan]`, so one who swims is caught: the squid has somebody who swims flat out in jet fins after some 23 seconds. They do not go into a cave less than 128 high, nor at anybody by the boat, on the cay, or in rooms.
- A diver's own weapon does half to them. Flares do not turn them.
- A dead one stays so for three days, 72 minutes, and then the crew is told of another. Orbit pays 2,500 for the warden, and 3,500 and three cores for the squid.
- The squid goes round what it hunts for 5 seconds and a half, flares its arms for most of one, and comes in a line. It takes hold of a diver, a craft or a hull by its nearest ball. A diver is loose after 18: a hit is worth 3 or its damage, and a pull of `a` 1. A small craft is let go of after 36, the large sub after 72, and any hull after 18 seconds or a shock from the arc ring. Its eyes, `squid::EYES`, take a hit three times. At 35% it flees once behind its ink, `Life::ink`.
- `World::hang_bait(at)` puts a maw's heart, `Good::Bait`, in the water, and `Life::call_squid` brings the squid to it from wherever it is, unless it is dead. A diver does it from the pack.
- Near the waves its arms, and the back fins of sharks, are drawn out of the water by `Life::draw_dry`.
- Whatever hurts a creature calls `Life::bury` after, and takes the hits from `creature.worth_at(place)`.

Small crabs live on the sand of the reef and the flats and on the cay, `src/crabs.rs`: only drawn, and in no state. They run sideways from who comes near, and dig themselves in.

Only a maw and what is larger take on the large sub, `Kind::takes_on_large`: nothing smaller hunts her, stings her or burns her in passing. The warden goes for a hull before a diver, and every hunter for a decoy before either. A creature sees nobody through rock, goes round rock, wrecks, a base and the large sub, and gives up when something has held it for 4 seconds.

A noise calls only what lives no more than 50 units under it, so nothing of the deep comes up to the reef for the first ore cut there. A diver just bitten is let be for 20 steps by all of them, `life.spare`, so a pack does not land its bites at once; a craft for 75, `spare_hull`, and one creature comes at a large hull once in 5 seconds, `hull_wait`. A GRAMPUS with the best plating that only lies there floods in about three minutes on the wall and in about one by the warden; a PIKE has most of a minute. An ember, a charge and a creature's sight are stopped by a rock.

`Life::send_wave` sends hunters at a place, of its zone's kinds: about as many as take the hits it is asked for, from one side or, where they are many, two or three. They wake out of sight, come whatever is between, and go for what of the crew's is within 420 units of the place, `life::RAID`, and for what is prey as `Quarry::Works`, which nothing else in the sea minds. With nothing left there they lose heart, and with nobody near they sleep as all do.

The crew's fishing boat, the MARLIN, calls hunters up herself: what answers goes by the zone and by how deep her pot hangs, `hunt::answers`. It is sharks first of all, with snappers to 130 units and lancers or coilers below that; from 320 it is lancers with a great shark, and maws over the vents and the trench. A maw's heart on her hook brings the giant squid.

Where they live is worked out from the sea, some 1,300 creatures in all. Only the dens within 1,060 units of somebody are awake, 760 for one at the trench's floor, which is always past what they see, and a den that was thinned fills again after 5 minutes, unseen. Turtles wake only while 24 places of `life.most` stay free, so they never keep a hunter out.

## The surface and the day

`surface::swell(at, tick)` is the height of the waves anywhere, a unit or three. A day is 24 minutes, a fifth of it night; the game starts in the morning. Both are worked from the step, so every machine has the same.

## Light and color

How far one sees is `water::look`, from `[water]` and the zone: some 870 units on the reef by day, 730 on the flats, 500 in the kelp, 560 in the graveyard, 650 to 700 at the wall, 470 at the vents and 370 on the trench's floor, up to a fifth less at night, most near the surface, and in the dark up to 180 more by a lamp. From over the water one sees 600 units into it, `surface::SEEN_BELOW`. Past that all is the dark of deep water, `surface::draw_dark`, which the floor comes out of, and shadows over the water are cast no farther than 280 units, or those on a deck are coarse. Nothing is left out nearer than that, but what is out of view, `water::Cone`.

What gives light has a halo in its own color: crystals, lumen and ember, the lit plants, jellies and fish of the deep, the maw's lure, the heat of the emberwing and the cinder, hot vents, lamps, screens, fire, beams and blasts. Copper, garnet, jade, cobalt, silica, sulfur and scrap have none. The halo is faint at noon by the surface, `GLOW_BY_DAY` in `src/water.rs`, whole at 320 down or at night, `GLOW_IN_DARK`, and fainter still in rooms, where the lamps are near: a little stronger in one with a window, `GLOW_WINDOWS`, than in one with none, `GLOW_WALLS`. Lights go out over the last 45% of the way to the murk's end.

Where it is dark most of these also light what is near them, though not the fish or the screens, and so do the lamps of divers, crafts and bases: `docs/lights.md`. By day down to 170 units none does but a flare or a blast. Below that, and at night, what no lamp lights sinks into a dark blue, and the far water is blacker than the rock before it.

The grade goes with the depth of the eye, from `GRADE_TOP` to `GRADE_DEEP`: more color, and more pale green on what is light. The contrast falls, and the blue on what is dark hardly grows, since both sink the rock at the edge of sight. In the air, over the water and in dry rooms, there is no green, so white paint stays white. The HUD, the ore's glints and the marks are drawn after it and keep their colors.
