# The art

Written by `python scripts/models.py`, its first part from `scripts/art_notes.md`: change those, not this file.

## How it is made

- `scripts/mesh.py` is the toolkit: boxes, lathes, lofts, pipes, gems and flat fins, placed by `at`, mirrored by `both`. A solid holds at most 256 corners and 512 triangles, the engine's most, and the script stops at one that holds more: cut it in two.
- `scripts/colors.py` names the colors, so the boat, the subs, the bases, the suits and the pods read as one maker's: cream shells, dark steel frames, hazard yellow where a hand goes, lit cyan glass, and one painted color the player picks.
- A solid that comes in paints is `NAME_0` to `NAME_7`, in the order of `figure::PAINTS`: amber, coral, rose, violet, blue, teal, green, white. Draw it with the solid it goes on, at the same place.
- What gives light has a color made by `lit`, or `LAMP` or `SCREEN`: its triangles are marked `shine`, and the game draws them bright with a halo round them. Such a color takes no light from the room, so a pane that faces up needs a lighter one than a pane on a wall. Run `python scripts/pieces.py` after, which writes the table of the solids that have any.
- See any of them without a build of the game: `cargo run -q --release --example gallery -- OUT CELL...` draws them to `out/gallery/OUT.png` from the files as they are. `examples/gallery.rs` says how a cell is written; `--water DEPTH` shows one in the game's own light and water, `--figures PHASE` the divers and `--beasts PHASE` the creatures.

## Sizes

8 units are a metre. A diver is 14 tall with their eye at 13. A deck is 22 from floor to ceiling, a doorway 10 wide and 17 high. Everything faces +x, z is up, and what stands on the floor has its origin on it.

## Put together by code

- A diver: `figure::draw(d, at, turn, &gear, &stance, (lamp, rest), tag)`, the two how strongly the lamp and the rest shine. In the water `at` is the middle of them, out of it the ground under their feet. `figure::tool_tip` is where a held tool's beam leaves it.
- A creature: `beasts::draw(d, beast, at, turn, size, &motion, tag)`.
- The PIKE: `sub`, `sub_paint_N` and `sub_pods` at one place, `sub_prop` at (-17.2, 0, 0.4) spun about x, and `sub_plate` and `sub_hold` once they are fitted. Afloat its water comes to its middle, z = 0: `scripts/pieces.py` cuts what is over -1, 2 and 5, which is what is drawn out of the water.
- The GURNARD, the walking suit: `src/walker.rs` puts it together from its joints. `walker`, `walker_pack`, `walker_paint_N` and, plated, `walker_plate` at the waist; `walker_hips`; for each leg `walker_thigh`, 6.2 to the knee, `walker_shin` with `walker_guard_N`, 6.4 to the ankle, and `walker_foot`; for each arm `walker_arm`, 5.4 to the elbow, then `walker_fist` on the right and `walker_drill` with `walker_bit` on the left, drawn 1.2 times as large.
- The JETSKI: `jetski` and `jetski_paint_N` at one place, on the water, and `jetski_bars` at (4, 0, 8.3), turned about z as she steers.
- The TENDER, all at one place unless said: `boat_hull`, `boat_keel` (what of the hull is under the water), `boat_paint_N`, `boat_house`, `boat_desks` (what stands in it), `boat_glass` (only while the eye is outside the wheelhouse), `boat_rails`, `boat_gear`, `boat_stores`; `boat_screw` at (-90, 0, -8), `boat_radar` at (13.4, 0, 53.5), `boat_wheel` at (35, 0, 19), `boat_crane` at (-52, -20, 9) and `boat_davit` at (-67, 18, 9), turned a quarter to starboard, each with a `boat_hook` on its line, `life_ring` at (7.5, 16.8, 22.5) and (7.5, -16.8, 22.5), `terminal` at (-2, -20, 9), `bench` at (-14, 19, 9), `locker` at (-34, 20, 9).
- The giant clam: `clam_low` on the floor, and `clam_top` at the same place turned half round about x and tipped open about y.

## models.mesh

Abyss Miner's gear, pods, stations, items and the PIKE.

| Solid | Size, x y z | Lowest z | What it is |
| --- | --- | --- | --- |
| `sub` | 32 x 12 x 10 | -6 | The PIKE's hull but its painted plates. Its nose is at +x and its screw at (-17.2, 0, 0.4). |
| `sub_2` | 17 x 7 x 8 | 1 | The PIKE's canopy and its frame, drawn where `sub` is. |
| `sub_pods` | 25 x 23 x 5 | -3 | The PIKE's pods on their pylons, and its lamps. |
| `sub_pods_2` | 27 x 12 x 14 | -8 | The PIKE's skids, and the duct round its screw with the hub in it, drawn where `sub_pods` is. |
| `sub_paint_0` | 28 x 16 x 12 | -2 | The PIKE's painted plates and fins. In amber. |
| `sub_paint_1` | 28 x 16 x 12 | -2 | The PIKE's painted plates and fins. In coral. |
| `sub_paint_2` | 28 x 16 x 12 | -2 | The PIKE's painted plates and fins. In rose. |
| `sub_paint_3` | 28 x 16 x 12 | -2 | The PIKE's painted plates and fins. In violet. |
| `sub_paint_4` | 28 x 16 x 12 | -2 | The PIKE's painted plates and fins. In blue. |
| `sub_paint_5` | 28 x 16 x 12 | -2 | The PIKE's painted plates and fins. In teal. |
| `sub_paint_6` | 28 x 16 x 12 | -2 | The PIKE's painted plates and fins. In green. |
| `sub_paint_7` | 28 x 16 x 12 | -2 | The PIKE's painted plates and fins. In white. |
| `sub_plate` | 27 x 14 x 7 | -5 | Plating for the PIKE, fitted over its flanks and its nose. |
| `sub_hold` | 15 x 7 x 4 | -9 | The PIKE's hold: two baskets slung between its skids. |
| `sub_gun` | 13 x 3 x 5 | -10 | The PIKE's rivet gun: a drum and two barrels on a mount under its nose. Its muzzles are at (17.6, 0.9 and -0.9, -6.4). |
| `sub_prop` | 3 x 9 x 8 | -4 | The PIKE's screw, five blades that the game spins about x. |
| `torpedo` | 14 x 4 x 4 | -2 | A torpedo: a red nose, a hazard band and four fins. |
| `pod` | 14 x 14 x 18 | -8 | A supply pod from orbit, shut and floating: 16 tall, its origin in its middle. |
| `pod_open` | 27 x 27 x 18 | -8 | The pod with its four doors down. |
| `chute` | 24 x 23 x 24 | -0 | A pod's canopy, 24 wide, its lines meeting at its origin, under it. |
| `beacon` | 6 x 6 x 17 | -4 | A buoy with a lamp mast that calls a drop down, floating with its origin at the waterline. |
| `uplink_float` | 22 x 22 x 29 | -4 | The float of a base's uplink, 22 wide: a ring on the water and a dish that looks up, its cable from its middle down. Its origin is at the waterline. |
| `trade_float` | 10 x 18 x 28 | -12 | The large sub's float, which takes goods up: two bags of air over a net of crates, 26 tall, its origin in its middle. |
| `cradle` | 61 x 31 x 35 | -13 | The frame that carries a vessel down from orbit: 60 long, open below, four rockets at its corners. |
| `lifter` | 9 x 9 x 14 | 0 | A small rocket that takes goods up to orbit, 14 tall, standing on its fins with its origin at its foot. |
| `terminal` | 6 x 7 x 18 | 0 | The order terminal: a stand with a sloped screen and a dish, its front to +x. |
| `bench` | 7 x 13 x 15 | 0 | The crafting bench: a table with a press over it, a vise and drawers, its front to +x. |
| `locker` | 6 x 8 x 14 | 0 | A locker of two doors, 14 tall, its front to +x. |
| `crate_a` | 8 x 6 x 6 | 0 | A crate of stores. |
| `crate_b` | 8 x 6 x 6 | 0 | A crate of ore. |
| `crate_c` | 8 x 6 x 6 | 0 | A crate from orbit. |
| `boat_anchor` | 11 x 6 x 16 | -14 | The boat's anchor, 14 tall, hung by its ring, which is at its origin. |
| `marker` | 6 x 1 x 12 | -1 | A small marker flag on a pole, 10 tall, to mark a place on the seabed. |
| `item_copper` | 4 x 4 x 2 | 0 | Ingots of copper. |
| `item_cobalt` | 4 x 4 x 2 | 0 | Ingots of cobalt. |
| `item_steel` | 4 x 4 x 2 | 0 | Ingots of steel. |
| `item_plate` | 5 x 5 x 2 | 0 | Plates of steel, stacked. |
| `item_wire` | 3 x 3 x 3 | 0 | A reel of wire. |
| `item_circuit` | 4 x 3 x 1 | 0 | A circuit board. |
| `item_battery` | 5 x 3 x 3 | 0 | A battery with a lit gauge. |
| `item_glass` | 2 x 3 x 4 | -0 | Two panes of glass leaning on each other. |
| `item_sealant` | 3 x 3 x 5 | 0 | A can of sealant. |
| `item_medkit` | 4 x 2 x 3 | 0 | A medical kit. |
| `item_canister` | 3 x 2 x 5 | 0 | A canister of gas or air. |
| `item_core` | 3 x 3 x 4 | 0 | A lumen core: the trench's ore in a cage, for deep machines. |
| `item_salvage` | 5 x 4 x 2 | 0 | A bundle of scrap from a wreck. |
| `blast` | 2 x 2 x 2 | -1 | A lump of a blast's fire, which the game grows, at its hottest. |
| `blast_warm` | 2 x 2 x 2 | -1 | The same as it cools. |
| `blast_low` | 2 x 2 x 2 | -1 | The same as it goes out. |
| `blast_core` | 2 x 2 x 2 | -1 | The flash a blast begins with. |
| `bubble` | 2 x 2 x 2 | -1 | A bubble. |
| `speck` | 2 x 2 x 2 | -1 | A speck adrift in the water, which the game makes small. |

## boat.mesh

Abyss Miner's boat, the TENDER.

| Solid | Size, x y z | Lowest z | What it is |
| --- | --- | --- | --- |
| `boat_hull` | 174 x 52 x 26 | -1 | The TENDER's hull but its painted sides: decks, bulwarks and transom. |
| `boat_hull_2` | 182 x 54 x 17 | -3 | What is fixed to the TENDER's hull: her rubber, the stays of her bulwarks and the swim platform. |
| `boat_keel` | 174 x 49 x 16 | -14 | The TENDER's hull under the water. |
| `boat_paint_0` | 174 x 52 x 31 | 4 | The TENDER's painted sides and roof. In amber. |
| `boat_paint_1` | 174 x 52 x 31 | 4 | The TENDER's painted sides and roof. In coral. |
| `boat_paint_2` | 174 x 52 x 31 | 4 | The TENDER's painted sides and roof. In rose. |
| `boat_paint_3` | 174 x 52 x 31 | 4 | The TENDER's painted sides and roof. In violet. |
| `boat_paint_4` | 174 x 52 x 31 | 4 | The TENDER's painted sides and roof. In blue. |
| `boat_paint_5` | 174 x 52 x 31 | 4 | The TENDER's painted sides and roof. In teal. |
| `boat_paint_6` | 174 x 52 x 31 | 4 | The TENDER's painted sides and roof. In green. |
| `boat_paint_7` | 174 x 52 x 31 | 4 | The TENDER's painted sides and roof. In white. |
| `boat_house` | 38 x 32 x 22 | 9 | The wheelhouse, open inside: walls with their windows cut, and the roof. |
| `boat_house_2` | 45 x 38 x 28 | 9 | The wheelhouse's floor, roof and door frame, the brow over its front windows, a rail to hold along each side, and the ladder to the roof. |
| `boat_desks` | 36 x 29 x 12 | 9 | What stands in the wheelhouse: the helm's desk, the chart table with its chart, and a seat. |
| `boat_glass` | 31 x 31 x 9 | 18 | The wheelhouse's panes. Draw them only while the eye is outside: the engine has no clear glass. |
| `boat_rails` | 171 x 47 x 22 | 9 | The TENDER's rails: round the bow and along the stern. |
| `boat_ladder` | 1 x 8 x 19 | -20 | The ladder at the TENDER's stern, what of it is in the water. It is a solid of its own so that a swimmer under the water sees it. |
| `boat_ladder_top` | 4 x 8 x 11 | -1 | What of the TENDER's stern ladder is out of the water, hung on her platform. |
| `boat_rope` | 9 x 1 x 18 | -19 | A ladder of rope at the TENDER's side at +y, where one climbs aboard: what of it is in the water. The other side's is this one turned half round. |
| `boat_rope_top` | 9 x 5 x 16 | -1 | What of a ladder of rope is out of the water, over the TENDER's side at +y from her bulwark. The other side's is this one turned half round. |
| `boat_gear` | 38 x 31 x 27 | 34 | What is fixed to the TENDER's roof and foredeck: mast, lamps, panels, hatch and winch. |
| `boat_gear_2` | 19 x 11 x 5 | 15 | What is fixed to the TENDER's foredeck: the hatch and the winch. |
| `boat_stores` | 141 x 46 x 10 | 9 | What lies on the TENDER's aft deck: bollards, crates and the lines round where drops land. |
| `boat_stores_2` | 19 x 5 x 11 | 9 | The air bottles against the TENDER's port bulwark, and their rack. |
| `life_ring` | 7 x 2 x 7 | -3 | A life ring, flat to y: two hang on the wheelhouse, at (7.5, 16.8, 22.5) and (7.5, -16.8, 22.5). |
| `boat_screw` | 4 x 12 x 12 | -6 | The TENDER's screw, which the game spins about x, at (-90, 0, -8). |
| `boat_radar` | 2 x 13 x 3 | -1 | The mast's radar bar, which the game turns about z, at (13.4, 0, 53.5). |
| `boat_wheel` | 1 x 6 x 6 | -3 | The helm's wheel, which the game turns about x, at (35, 0, 19). |
| `boat_crane` | 38 x 6 x 27 | 0 | The aft deck's crane, its foot on the deck, its arm along +x: the game turns it about z. |
| `boat_davit` | 33 x 6 x 37 | 0 | The davit that a PIKE hangs from, its foot on the aft deck, its arm along +x to a sheave 28 out and 33 up, with a lamp on its head: the game turns it over the starboard side. |
| `boat_hook` | 4 x 2 x 6 | -6 | A crane's hook, its origin where the line holds it. |

## rig.mesh

The rig of Abyss Miner, where a crew begins.

| Solid | Size, x y z | Lowest z | What it is |
| --- | --- | --- | --- |
| `rig_legs_wet` | 140 x 244 x 164 | -163 | The rig's fourteen legs, what of them is in the water, each on its foot, with weed near the surface. |
| `rig_legs_wet_2` | 152 x 304 x 182 | -182 | The rig's fourteen legs, what of them is in the water, each on its foot, with weed near the surface. |
| `rig_legs_wet_3` | 24 x 230 x 168 | -168 | The rig's fourteen legs, what of them is in the water, each on its foot, with weed near the surface. |
| `rig_bars_wet` | 253 x 298 x 68 | -80 | The bars between the rig's legs under the water. |
| `rig_bars_wet_2` | 134 x 271 x 20 | -32 | The bars between the rig's legs under the water. |
| `rig_ladders_wet` | 142 x 210 x 19 | -20 | What of the rig's ladders is in the water, so that a swimmer sees where to climb. |
| `rig_ladders_wet_2` | 174 x 232 x 19 | -20 | What of the rig's ladders is in the water, so that a swimmer sees where to climb. |
| `rig_legs` | 260 x 294 x 61 | -1 | The rig's legs out of the water, up to its decks, with the braces under the top deck. |
| `rig_legs_2` | 81 x 177 x 62 | -1 | The rig's legs out of the water, up to its decks, with the braces under the top deck. |
| `rig_legs_3` | 29 x 32 x 62 | -1 | The rig's legs out of the water, up to its decks, with the braces under the top deck. |
| `rig_ladders` | 142 x 122 x 17 | -1 | What of the rig's ladders is out of the water. |
| `rig_ladders_2` | 126 x 232 x 17 | -1 | What of the rig's ladders is out of the water. |
| `rig_ladders_3` | 174 x 63 x 17 | -1 | What of the rig's ladders is out of the water. |
| `rig_deck` | 264 x 300 x 6 | 4 | The rig's work deck, the quay along the drydock and the pier across from it. |
| `rig_deck_2` | 2 x 300 x 1 | 9 | The rig's work deck, the quay along the drydock and the pier across from it. |
| `rig_fenders` | 3 x 271 x 7 | -0 | What keeps a hull off one side of the drydock: its tires. |
| `rig_fenders_2` | 129 x 250 x 15 | 9 | The bollards along the drydock, and the lamps of its mouth. |
| `rig_fenders_3` | 3 x 271 x 7 | -0 | What keeps a hull off one side of the drydock: its tires. |
| `rig_rails` | 122 x 183 x 6 | 9 | The rails of the rig's work deck, with a gate over the reef and one in the south. |
| `rig_rails_2` | 121 x 127 x 6 | 9 | The rails of the rig's work deck, with a gate over the reef and one in the south. |
| `rig_rails_top` | 84 x 184 x 9 | 64 | The rails of the rig's top deck and of the landing of its stairs. |
| `rig_rails_top_2` | 95 x 146 x 9 | 64 | The rails of the rig's top deck and of the landing of its stairs. |
| `rig_stairs` | 15 x 86 x 63 | 8 | The stairs from the rig's work deck to its top deck. |
| `rig_stairs_2` | 2 x 79 x 54 | 18 | The stairs from the rig's work deck to its top deck. |
| `rig_top` | 96 x 184 x 8 | 57 | The rig's top deck, with its beams under it, the landing of the stairs, and a ring painted for what lands. |
| `rig_top_2` | 38 x 28 x 1 | 64 | The rig's top deck, with its beams under it, the landing of the stairs, and a ring painted for what lands. |
| `rig_cabins` | 27 x 89 x 36 | 64 | Where the rig's hands lived: two floors of cabins along the west side of the top deck. |
| `rig_cabins_2` | 30 x 72 x 47 | 64 | Where the rig's hands lived: two floors of cabins along the west side of the top deck. |
| `rig_cabins_3` | 15 x 33 x 22 | 100 | Where the rig's hands lived: two floors of cabins along the west side of the top deck. |
| `rig_mast` | 31 x 31 x 101 | 63 | The rig's tower, where an oil rig has its derrick: the mast that talks to orbit, in bands of red and white. |
| `rig_mast_2` | 18 x 18 x 73 | 142 | The rig's tower, where an oil rig has its derrick: the mast that talks to orbit, in bands of red and white. |
| `rig_mast_3` | 34 x 34 x 151 | 64 | The rig's tower, where an oil rig has its derrick: the mast that talks to orbit, in bands of red and white. |
| `rig_dish` | 23 x 30 x 24 | 0 | The dish on the rig's mast, which looks for orbit. It turns about its foot. |
| `rig_crane` | 100 x 50 x 77 | 64 | The rig's crane, on its pedestal at the south end of the top deck, with its boom out over the quay. |
| `rig_crane_2` | 95 x 43 x 83 | 58 | The rig's crane, on its pedestal at the south end of the top deck, with its boom out over the quay. |
| `rig_gantry` | 136 x 93 x 93 | 9 | The gantry over the south end of the drydock: four feet and the two rails its bridge goes to and fro on. |
| `rig_bridge` | 138 x 29 x 12 | 96 | The bridge of the gantry, which rolls along its rails: two girders, a cab and lamps. Its origin is under its middle, on the water, x from the rig's. |
| `rig_hook` | 10 x 15 x 52 | -32 | The trolley of the gantry's bridge, with its hook on two ropes. Its origin is its block. |
| `rig_post` | 8 x 13 x 90 | 64 | The tower of the rig's windmill. |
| `rig_mill` | 80 x 7 x 70 | -24 | The three blades of the rig's windmill, which turn about y. |
| `rig_gear` | 27 x 44 x 18 | 9 | What stands on the rig's work deck: crates, a tank, the power plant, and the lamps under the top deck. |
| `rig_gear_2` | 44 x 42 x 19 | 8 | What stands on the rig's work deck: crates, a tank, the power plant, and the lamps under the top deck. |
| `rig_gear_3` | 84 x 179 x 51 | 9 | What stands on the rig's work deck: crates, a tank, the power plant, and the lamps under the top deck. |
| `rig_gear_4` | 13 x 148 x 41 | 9 | What stands on the rig's work deck: crates, a tank, the power plant, and the lamps under the top deck. |
| `rig_desks` | 96 x 32 x 19 | 9 | Where one works on the rig: the chart table with its lamp, and the console of the drydock, which looks out over it. |
| `rig_desks_2` | 7 x 11 x 14 | 12 | Where one works on the rig: the chart table with its lamp, and the console of the drydock, which looks out over it. |

## jetski.mesh

Abyss Miner's JETSKI.

| Solid | Size, x y z | Lowest z | What it is |
| --- | --- | --- | --- |
| `jetski` | 28 x 12 x 6 | -3 | The JETSKI's hull, its rail and the lips of her footwells. Her nose is at +x, and her line at z = 0. |
| `jetski_2` | 28 x 9 x 12 | -2 | What the JETSKI carries, drawn where `jetski` is: the saddle, the mats, the screen, two lamps, the step, the grab rail and the jet. |
| `jetski_paint_0` | 27 x 10 x 8 | 0 | The JETSKI's hood, her saddle's sides and the flash on her hull. In amber. |
| `jetski_paint_1` | 27 x 10 x 8 | 0 | The JETSKI's hood, her saddle's sides and the flash on her hull. In coral. |
| `jetski_paint_2` | 27 x 10 x 8 | 0 | The JETSKI's hood, her saddle's sides and the flash on her hull. In rose. |
| `jetski_paint_3` | 27 x 10 x 8 | 0 | The JETSKI's hood, her saddle's sides and the flash on her hull. In violet. |
| `jetski_paint_4` | 27 x 10 x 8 | 0 | The JETSKI's hood, her saddle's sides and the flash on her hull. In blue. |
| `jetski_paint_5` | 27 x 10 x 8 | 0 | The JETSKI's hood, her saddle's sides and the flash on her hull. In teal. |
| `jetski_paint_6` | 27 x 10 x 8 | 0 | The JETSKI's hood, her saddle's sides and the flash on her hull. In green. |
| `jetski_paint_7` | 27 x 10 x 8 | 0 | The JETSKI's hood, her saddle's sides and the flash on her hull. In white. |
| `jetski_bars` | 3 x 9 x 3 | -1 | The JETSKI's handlebars, which turn about z where they stand, at (4, 0, 8.3): a hand holds a grip at (-1.6, 3.1, 1.2) and at (-1.6, -3.1, 1.2). |

## marlin.mesh

Abyss Miner's fishing boat, the MARLIN.

| Solid | Size, x y z | Lowest z | What it is |
| --- | --- | --- | --- |
| `marlin_hull` | 123 x 34 x 23 | -1 | The MARLIN's hull but her painted sides: decks, bulwarks and transom. |
| `marlin_hull_2` | 117 x 35 x 8 | 4 | What is fixed to the MARLIN's hull: the rubber along her sides, the stays of her bulwarks, mats, and the hatch over the ball. |
| `marlin_keel` | 126 x 32 x 16 | -13 | The MARLIN's hull under the water, her two screws' shafts and her rudders. |
| `marlin_paint_0` | 123 x 34 x 24 | 6 | The MARLIN's painted sides and the roof over her helm. In amber. |
| `marlin_paint_1` | 123 x 34 x 24 | 6 | The MARLIN's painted sides and the roof over her helm. In coral. |
| `marlin_paint_2` | 123 x 34 x 24 | 6 | The MARLIN's painted sides and the roof over her helm. In rose. |
| `marlin_paint_3` | 123 x 34 x 24 | 6 | The MARLIN's painted sides and the roof over her helm. In violet. |
| `marlin_paint_4` | 123 x 34 x 24 | 6 | The MARLIN's painted sides and the roof over her helm. In blue. |
| `marlin_paint_5` | 123 x 34 x 24 | 6 | The MARLIN's painted sides and the roof over her helm. In teal. |
| `marlin_paint_6` | 123 x 34 x 24 | 6 | The MARLIN's painted sides and the roof over her helm. In green. |
| `marlin_paint_7` | 123 x 34 x 24 | 6 | The MARLIN's painted sides and the roof over her helm. In white. |
| `marlin_top` | 27 x 12 x 12 | 7 | The MARLIN's helm under its roof: the console, and the seat with the pump in its back. |
| `marlin_top_2` | 32 x 17 x 35 | 12 | The posts of the roof over the MARLIN's helm, and its lamps, aerial and dome. |
| `marlin_frame` | 25 x 30 x 30 | 7 | The frame over the MARLIN's stern that the call's line runs over, to a sheave at (-64, 0, 31), and the winch's cheeks. |
| `marlin_rails` | 27 x 29 x 12 | 15 | The MARLIN's rails round the bow. |
| `marlin_rails_2` | 19 x 41 x 20 | 11 | The rods in their holders along the MARLIN's sides. |
| `marlin_gear` | 105 x 32 x 11 | 7 | What is fixed to the MARLIN's decks: the box of chum, the rack of the depth charges, cleats and the harpoon's stand. |
| `marlin_glass` | 6 x 12 x 5 | 16 | The screen before the MARLIN's helm. |
| `marlin_ladder` | 7 x 1 x 14 | -15 | The ladder over the MARLIN's side at +y: what of it is in the water. |
| `marlin_ladder_top` | 7 x 4 x 14 | -1 | What of the MARLIN's ladder is out of the water, over her side at +y. The other side's is this one turned half round. |
| `marlin_harpoon` | 20 x 11 x 10 | -4 | The harpoon gun but its stand, its origin where it turns, at (44, 0, 20.4), its muzzle 13 ahead. A hand holds a grip at (-7.4, 2.2, -0.4) and at (-7.4, -2.2, -0.4). |
| `marlin_spear` | 22 x 3 x 3 | -2 | A harpoon, loaded in the gun or on its way: its origin at its tail, its head 21 ahead. |
| `marlin_ball` | 9 x 18 x 18 | -9 | The ball turret under the MARLIN but its glass: the frame round its panes, its origin in its middle, where the gunner's eye is. |
| `marlin_shell` | 8 x 17 x 17 | -9 | The ball turret's plates, behind its gunner: its origin in the ball's middle. |
| `marlin_barrels` | 16 x 19 x 10 | -8 | What turns with the ball turret: its two barrels, whose muzzles are 13.4 ahead of the ball's middle, 5.4 to a side and 4.2 down, its trunnions and its lamp. A hand holds a grip at (4.2, 2.6, -2.2) and at (4.2, -2.6, -2.2). |
| `marlin_pane` | 17 x 17 x 17 | -8 | The glass of the ball turret, which the game draws see-through for whoever is outside it: its origin in its middle. |
| `marlin_yoke` | 18 x 20 x 10 | -2 | What the ball turret hangs from: a ring in the collar and an arm down each side, its origin in the ball's middle. It turns with the ball and does not tilt. |
| `marlin_tubes` | 16 x 28 x 4 | -3 | The two torpedo tubes on the ball turret, one to each side of it, which tilt with it: their mouths are 9 ahead, 10.6 to a side and 1 down. |
| `marlin_drum` | 5 x 7 x 5 | -3 | The winch's drum with its line, which the game turns about y, at (-47.4, 0, 11). |
| `marlin_screw` | 3 x 8 x 7 | -3 | One of the MARLIN's two screws, which the game spins about x, at (-55.6, 7, -9.7) and the same to port. |
| `marlin_pot` | 6 x 6 x 12 | -12 | The call: a cage for chum round a beating drum, its origin where the line holds it. A lamp on its foot. |
| `marlin_bait` | 9 x 6 x 17 | -17 | A maw's heart on the winch's hook: its origin where the line holds it. |
| `marlin_charge` | 4 x 4 x 3 | -2 | A depth charge: a drum on its side, its axis along y. |

## walker.mesh

Abyss Miner's GURNARD, the walking suit.

| Solid | Size, x y z | Lowest z | What it is |
| --- | --- | --- | --- |
| `walker` | 11 x 12 x 14 | -2 | The GURNARD's hull but its paint and its frame, on its waist: the glass its driver sees out of, and the belly. Under the paint's shell it is open. |
| `walker_2` | 8 x 16 x 10 | 1 | The frame round the GURNARD's glass and what its arms hang from, drawn where `walker` is. |
| `walker_pack` | 5 x 10 x 10 | 1 | What the GURNARD carries, on its waist as the hull is: the pack and two tanks upright on it. |
| `walker_pack_2` | 14 x 14 x 16 | -2 | The rest of what the GURNARD carries, drawn where `walker_pack` is: the jets under the tanks, whose mouths are at (-8.3, 2.9, -1.7) and (-8.3, -2.9, -1.7), a hose to each arm, and the two lamps on its brow. |
| `walker_paint_0` | 13 x 13 x 11 | 1 | The GURNARD's shell, its brow and its chin. In amber. |
| `walker_paint_1` | 13 x 13 x 11 | 1 | The GURNARD's shell, its brow and its chin. In coral. |
| `walker_paint_2` | 13 x 13 x 11 | 1 | The GURNARD's shell, its brow and its chin. In rose. |
| `walker_paint_3` | 13 x 13 x 11 | 1 | The GURNARD's shell, its brow and its chin. In violet. |
| `walker_paint_4` | 13 x 13 x 11 | 1 | The GURNARD's shell, its brow and its chin. In blue. |
| `walker_paint_5` | 13 x 13 x 11 | 1 | The GURNARD's shell, its brow and its chin. In teal. |
| `walker_paint_6` | 13 x 13 x 11 | 1 | The GURNARD's shell, its brow and its chin. In green. |
| `walker_paint_7` | 13 x 13 x 11 | 1 | The GURNARD's shell, its brow and its chin. In white. |
| `walker_hips` | 6 x 9 x 3 | -2 | The GURNARD's hips, which go with its feet while its hull turns on them. The waist is 1.6 over its origin, and a leg hangs from (0, 4.4, 0) and (0, -4.4, 0). |
| `walker_thigh` | 5 x 3 x 8 | -6 | A thigh of the GURNARD, 6.2 to the knee. |
| `walker_shin` | 4 x 4 x 8 | -6 | A shin of the GURNARD, 6.4 from the knee to the ankle, but its painted guard. |
| `walker_guard_0` | 3 x 4 x 5 | -6 | The plate down the front of a shin of the GURNARD. In amber. |
| `walker_guard_1` | 3 x 4 x 5 | -6 | The plate down the front of a shin of the GURNARD. In coral. |
| `walker_guard_2` | 3 x 4 x 5 | -6 | The plate down the front of a shin of the GURNARD. In rose. |
| `walker_guard_3` | 3 x 4 x 5 | -6 | The plate down the front of a shin of the GURNARD. In violet. |
| `walker_guard_4` | 3 x 4 x 5 | -6 | The plate down the front of a shin of the GURNARD. In blue. |
| `walker_guard_5` | 3 x 4 x 5 | -6 | The plate down the front of a shin of the GURNARD. In teal. |
| `walker_guard_6` | 3 x 4 x 5 | -6 | The plate down the front of a shin of the GURNARD. In green. |
| `walker_guard_7` | 3 x 4 x 5 | -6 | The plate down the front of a shin of the GURNARD. In white. |
| `walker_foot` | 8 x 8 x 2 | -2 | A foot of the GURNARD, its sole 1.6 under the ankle: a heel and three broad toes. |
| `walker_arm` | 4 x 4 x 7 | -5 | An upper arm of the GURNARD, 5.4 to the elbow, on its shoulder. |
| `walker_fist` | 6 x 4 x 10 | -9 | The GURNARD's right forearm and its fist, 9 from the elbow to the knuckles, drawn along -z as it hangs. |
| `walker_drill` | 5 x 5 x 8 | -6 | The GURNARD's left forearm, which holds its drill: the bit goes on at (0, 0, -6.2). |
| `walker_bit` | 4 x 4 x 5 | -5 | The GURNARD's drill bit, 5 long from its collar to its point along -z, which the game spins. |
| `walker_plate` | 14 x 18 x 10 | 1 | What the GURNARD's plating adds on its hull: ribs over its back and a grille before its glass. |
| `walker_launcher` | 13 x 5 x 5 | -3 | The GURNARD's launcher, which stands on its left shoulder and looks where its driver does: two tubes in a box, their mouths 6.8 ahead of its origin. |

## diver.mesh

Abyss Miner's divers and what they hold.

| Solid | Size, x y z | Lowest z | What it is |
| --- | --- | --- | --- |
| `diver_body_0` | 3 x 4 x 6 | -1 | A diver's trunk in the SHORTY suit, its origin at the hips. |
| `diver_body_1` | 3 x 4 x 6 | -1 | A diver's trunk in the RIBBED suit, its origin at the hips. |
| `diver_body_2` | 3 x 4 x 6 | -1 | A diver's trunk in the PLATED suit, its origin at the hips. |
| `diver_body_3` | 4 x 5 x 6 | -1 | A diver's trunk in the THERMAL suit, its origin at the hips. |
| `diver_body_4` | 4 x 5 x 6 | -1 | A diver's trunk in the ABYSSAL suit, its origin at the hips. |
| `diver_band_0` | 3 x 5 x 3 | 3 | The yoke over a diver's shoulders, in a crew member's color. In amber. |
| `diver_band_1` | 3 x 5 x 3 | 3 | The yoke over a diver's shoulders, in a crew member's color. In coral. |
| `diver_band_2` | 3 x 5 x 3 | 3 | The yoke over a diver's shoulders, in a crew member's color. In rose. |
| `diver_band_3` | 3 x 5 x 3 | 3 | The yoke over a diver's shoulders, in a crew member's color. In violet. |
| `diver_band_4` | 3 x 5 x 3 | 3 | The yoke over a diver's shoulders, in a crew member's color. In blue. |
| `diver_band_5` | 3 x 5 x 3 | 3 | The yoke over a diver's shoulders, in a crew member's color. In teal. |
| `diver_band_6` | 3 x 5 x 3 | 3 | The yoke over a diver's shoulders, in a crew member's color. In green. |
| `diver_band_7` | 3 x 5 x 3 | 3 | The yoke over a diver's shoulders, in a crew member's color. In white. |
| `diver_arm_0` | 1 x 1 x 3 | -3 | An upper arm of the SHORTY suit, from the shoulder. |
| `diver_arm_1` | 2 x 1 x 4 | -3 | An upper arm of the RIBBED suit, from the shoulder. |
| `diver_arm_2` | 2 x 2 x 4 | -3 | An upper arm of the PLATED suit, from the shoulder. |
| `diver_arm_3` | 2 x 2 x 4 | -3 | An upper arm of the THERMAL suit, from the shoulder. |
| `diver_arm_4` | 2 x 3 x 4 | -3 | An upper arm of the ABYSSAL suit, from the shoulder. |
| `diver_fore_0_0` | 1 x 1 x 4 | -4 | A forearm of the SHORTY suit with its hand, from the elbow; the grip is at (0, 0, -2.9). |
| `diver_fore_0_1` | 1 x 1 x 4 | -4 | A forearm of the SHORTY suit with its hand, from the elbow; the grip is at (0, 0, -2.9). |
| `diver_fore_0_2` | 1 x 1 x 4 | -4 | A forearm of the SHORTY suit with its hand, from the elbow; the grip is at (0, 0, -2.9). |
| `diver_fore_0_3` | 1 x 1 x 4 | -4 | A forearm of the SHORTY suit with its hand, from the elbow; the grip is at (0, 0, -2.9). |
| `diver_fore_1` | 1 x 1 x 4 | -4 | A forearm of the RIBBED suit with its hand, from the elbow; the grip is at (0, 0, -2.9). |
| `diver_fore_2` | 1 x 1 x 4 | -4 | A forearm of the PLATED suit with its hand, from the elbow; the grip is at (0, 0, -2.9). |
| `diver_fore_3` | 2 x 1 x 4 | -4 | A forearm of the THERMAL suit with its hand, from the elbow; the grip is at (0, 0, -2.9). |
| `diver_fore_4` | 2 x 2 x 5 | -4 | A forearm of the ABYSSAL suit with its hand, from the elbow; the grip is at (0, 0, -2.9). |
| `diver_thigh_0` | 2 x 1 x 4 | -3 | A thigh of the SHORTY suit, from the hip. |
| `diver_thigh_1` | 2 x 2 x 4 | -3 | A thigh of the RIBBED suit, from the hip. |
| `diver_thigh_2` | 2 x 2 x 4 | -3 | A thigh of the PLATED suit, from the hip. |
| `diver_thigh_3` | 2 x 2 x 4 | -3 | A thigh of the THERMAL suit, from the hip. |
| `diver_thigh_4` | 3 x 2 x 4 | -3 | A thigh of the ABYSSAL suit, from the hip. |
| `diver_shin_0_0` | 2 x 1 x 4 | -4 | A shin of the SHORTY suit with its foot, from the knee; the ankle is at (0, 0, -3). |
| `diver_shin_0_1` | 2 x 1 x 4 | -4 | A shin of the SHORTY suit with its foot, from the knee; the ankle is at (0, 0, -3). |
| `diver_shin_0_2` | 2 x 1 x 4 | -4 | A shin of the SHORTY suit with its foot, from the knee; the ankle is at (0, 0, -3). |
| `diver_shin_0_3` | 2 x 1 x 4 | -4 | A shin of the SHORTY suit with its foot, from the knee; the ankle is at (0, 0, -3). |
| `diver_shin_1` | 2 x 1 x 4 | -4 | A shin of the RIBBED suit with its foot, from the knee; the ankle is at (0, 0, -3). |
| `diver_shin_2` | 3 x 1 x 4 | -4 | A shin of the PLATED suit with its foot, from the knee; the ankle is at (0, 0, -3). |
| `diver_shin_3` | 3 x 2 x 4 | -4 | A shin of the THERMAL suit with its foot, from the knee; the ankle is at (0, 0, -3). |
| `diver_shin_4` | 3 x 2 x 4 | -4 | A shin of the ABYSSAL suit with its foot, from the knee; the ankle is at (0, 0, -3). |
| `diver_head_0_0` | 3 x 3 x 4 | -1 | A diver's head in the SHORTY suit's mask, from the neck. |
| `diver_head_0_1` | 3 x 3 x 4 | -1 | A diver's head in the SHORTY suit's mask, from the neck. |
| `diver_head_0_2` | 3 x 3 x 4 | -1 | A diver's head in the SHORTY suit's mask, from the neck. |
| `diver_head_0_3` | 3 x 3 x 4 | -1 | A diver's head in the SHORTY suit's mask, from the neck. |
| `diver_head_1_0` | 3 x 3 x 4 | -1 | A diver's head in the RIBBED suit's hood and mask, from the neck. |
| `diver_head_1_1` | 3 x 3 x 4 | -1 | A diver's head in the RIBBED suit's hood and mask, from the neck. |
| `diver_head_1_2` | 3 x 3 x 4 | -1 | A diver's head in the RIBBED suit's hood and mask, from the neck. |
| `diver_head_1_3` | 3 x 3 x 4 | -1 | A diver's head in the RIBBED suit's hood and mask, from the neck. |
| `diver_head_2` | 3 x 3 x 4 | -0 | The PLATED suit's helmet, from the neck. |
| `diver_head_3` | 3 x 4 x 4 | -0 | The THERMAL suit's helmet, from the neck. |
| `diver_head_4` | 4 x 5 x 4 | -0 | The ABYSSAL suit's helmet, from the neck. |
| `diver_tank_0` | 2 x 2 x 4 | 1 | One small bottle of air. Its origin is at the hips; it rides the back. |
| `diver_tank_1` | 2 x 2 x 5 | 0 | One tall bottle. Its origin is at the hips; it rides the back. |
| `diver_tank_2` | 2 x 3 x 5 | 0 | Two bottles. Its origin is at the hips; it rides the back. |
| `diver_tank_3` | 2 x 4 x 6 | 0 | Two wide bottles and a manifold. Its origin is at the hips; it rides the back. |
| `diver_tank_4` | 2 x 4 x 6 | -0 | A rebreather's shell with its lamps. Its origin is at the hips; it rides the back. |
| `diver_fin_0` | 5 x 2 x 1 | -1 | A short fin. Its origin is at the ankle and it runs along +x, ahead of the foot. |
| `diver_fin_1` | 7 x 2 x 1 | -1 | A long fin with ribs. Its origin is at the ankle and it runs along +x, ahead of the foot. |
| `diver_fin_2` | 8 x 3 x 1 | -1 | A split fin that glows at its edge. Its origin is at the ankle and it runs along +x, ahead of the foot. |
| `diver_lamp_0` | 1 x 1 x 1 | -0 | A small lamp on the shoulder. Its origin is on top of the shoulder. |
| `diver_lamp_1` | 2 x 2 x 2 | -0 | A brighter lamp. Its origin is on top of the shoulder. |
| `diver_lamp_2` | 2 x 2 x 1 | 0 | A pair of lamps in one housing. Its origin is on top of the shoulder. |
| `tool_cutter` | 8 x 1 x 3 | -1 | The hand cutter: a laser that cuts ore. Its muzzle is at (6.4, 0, 0.6). |
| `tool_knife` | 5 x 1 x 1 | -1 | A dive knife. |
| `tool_scanner` | 3 x 2 x 3 | -1 | A hand scanner with a screen and a dish. |
| `tool_welder` | 6 x 1 x 3 | -1 | The mender: a torch that puts a hull right. Its tip is at (5.2, 0, 0.9). |
| `tool_torch` | 5 x 2 x 2 | -1 | A hand lamp. |
| `tool_builder` | 5 x 2 x 3 | -1 | The builder, which sets base parts: a frame round a lit coil. |
| `tool_tablet` | 1 x 4 x 3 | -0 | A tablet, held by its edge at +y: its lit side is to +x. |
| `tool_speargun` | 11 x 4 x 3 | -1 | A dart gun for what bites. Its muzzle is at (7.6, 0, 0.8). |
| `tool_bolt_gun` | 8 x 2 x 3 | -1 | The bolt gun: short, a drum of bolts under it. Its muzzle is at (6.6, 0, 0.9). |
| `tool_shock_lance` | 16 x 3 x 2 | -1 | The shock lance: a long pole, two prongs and the arc's coil between. Its tip is at (12.4, 0, 0). |
| `tool_rail_spear` | 17 x 2 x 3 | -1 | The rail spear: two rails, coils along them and the spear between. Its tip is at (13.0, 0, 1.0). |
| `tool_flare` | 7 x 2 x 2 | -1 | A flare, lit: its flame is at (3.6, 0, 0). |
| `dart` | 7 x 2 x 2 | -1 | The dart gun's dart. |
| `tool_scooter` | 8 x 6 x 5 | -2 | A scooter that tows a diver: two grips, a ducted screw. The hands hold it at (0, 1.9, 0) and (0, -1.9, 0). |
| `tool_brimstone` | 13 x 2 x 5 | -1 | The brimstone gun: a fat barrel, a glass drum of sulfur over it. Its muzzle is at (9.6, 0, 0.9). |
| `tool_noise` | 7 x 4 x 4 | -2 | A noise maker: a tin drum on a clapper, thrown to call what hunts. |
| `tool_tnt` | 5 x 3 x 4 | -2 | TNT: a bundle of red sticks in two bands, with a clock on it. |
| `rig_headlamp` | 4 x 3 x 2 | 2 | A headlamp on its strap. Its origin is at the neck; it goes with the head. |
| `rig_echo` | 3 x 4 x 4 | 1 | An echo mask: a dish over each ear and a fin that calls. Its origin is at the neck; it goes with the head. |
| `rig_gun` | 3 x 2 x 3 | -1 | The foot of a shoulder gun, on top of the right shoulder; its head turns on it, 1.5 over its origin. |
| `rig_gun_head` | 4 x 2 x 1 | -0 | The head of a shoulder gun: it points along +x and turns on its origin. Its muzzle is at (3.1, 0, 0.1). |
| `rig_coil` | 2 x 2 x 3 | -0 | A jolt coil, on top of the right shoulder: three rings about a rod. |
| `rig_booster` | 2 x 4 x 3 | -2 | A booster: two nozzles low on the back, under the tank. Its origin is at the hips. |
| `rig_booster_fire` | 1 x 4 x 4 | -5 | What a booster gives off while it pushes, from its two nozzles. Its origin is the booster's. |
| `rig_lung` | 4 x 2 x 6 | -1 | A spare lung: a round flask low on the back, on the left. Its origin is at the hips. |
| `rig_magnet` | 3 x 1 x 2 | -1 | A magnet: a red horseshoe on the right hip, its poles ahead. Its origin is on the belt. |
| `rig_muffler` | 3 x 2 x 1 | -1 | A muffler: a ribbed can on the left hip. Its origin is on the belt. |

## life.mesh

Abyss Miner's creatures.

| Solid | Size, x y z | Lowest z | What it is |
| --- | --- | --- | --- |
| `snapper` | 15 x 4 x 11 | -4 | A snapper of the shallows: deep and short, with an underbite. |
| `snapper_jaw` | 5 x 3 x 3 | -2 | A snapper's lower jaw, which the game opens about y; it hinges at (3.6, 0, 0). |
| `snapper_tail` | 6 x 1 x 9 | -4 | A snapper's tail; it joins at (-8, 0, 0.2). |
| `snapper_fin` | 3 x 4 x 0 | -0 | A snapper's side fin for +y, at (1.6, 2, -0.6). |
| `snapper_fin_l` | 3 x 4 x 0 | -0 | A snapper's side fin for +y, for the other side. |
| `lancer` | 44 x 5 x 16 | -6 | A lancer of the slope: long and lean, with a bone lance and a back fin like a sail. |
| `lancer_tail` | 9 x 1 x 17 | -8 | A lancer's tail; it joins at (-17.6, 0, 0). |
| `lancer_fin` | 10 x 10 x 1 | -0 | A lancer's side fin for +y, at (2, 2.3, -0.6). |
| `lancer_fin_l` | 10 x 10 x 1 | -0 | A lancer's side fin for +y, for the other side. |
| `maw` | 53 x 22 x 29 | -9 | A maw of the trench: a barrel of a body, a lure on a stalk and lights down its flanks. |
| `maw_jaw` | 12 x 19 x 11 | -5 | A maw's lower jaw, which the game opens about y; it hinges at (9, 0, -4). |
| `maw_tail` | 14 x 1 x 23 | -12 | A maw's tail; it joins at (-30.4, 0, 0). |
| `maw_fin` | 14 x 16 x 1 | -1 | A maw's side fin for +y, at (-2, 10, -3). |
| `maw_fin_l` | 14 x 16 x 1 | -1 | A maw's side fin for +y, for the other side. |
| `coiler_head` | 12 x 5 x 7 | -2 | A coiler's head, an eel of the caves; its neck is at its origin. |
| `coiler_jaw` | 7 x 4 x 3 | -2 | A coiler's lower jaw; it hinges at (1.5, 0, -0.8). |
| `coiler_link` | 8 x 5 x 7 | -2 | A link of a coiler's body, 6 long, its front at its origin; the game sizes each smaller toward the tail. |
| `coiler_tip` | 10 x 4 x 7 | -2 | The end of a coiler's tail, 9 long. |
| `clamper` | 16 x 22 x 8 | -2 | A clamper, a crab of the wrecks: its shell, eyes and lights, its origin in its middle, 6 over the ground. |
| `clamper_leg` | 2 x 10 x 9 | -5 | A clamper's leg for +y, from its hip at its origin, out and down to the ground at (0, 9, -5). |
| `clamper_leg_l` | 2 x 10 x 9 | -5 | A clamper's leg for +y, for the other side. |
| `clamper_claw` | 16 x 6 x 3 | -1 | A clamper's claw arm, from its shoulder at its origin, reaching ahead. |
| `clamper_claw_l` | 16 x 6 x 3 | -1 | A clamper's claw arm, for the other side. |
| `emberwing` | 52 x 11 x 4 | -2 | An emberwing, a ray of the vents: its body and tail, lit from under. |
| `emberwing_wing` | 17 x 9 x 1 | -1 | An emberwing's inner wing for +y, from its root at its origin to its joint at (0, 9, 0). |
| `emberwing_wing_l` | 17 x 9 x 1 | -1 | An emberwing's inner wing for +y, for the other side. |
| `emberwing_tip` | 15 x 13 x 1 | -0 | An emberwing's outer wing for +y, from the joint. |
| `emberwing_tip_l` | 15 x 13 x 1 | -0 | An emberwing's outer wing for +y, for the other side. |
| `skate` | 39 x 8 x 4 | -1 | A skate, a calm ray of the sand: its body and tail. |
| `skate_wing` | 17 x 8 x 1 | -0 | A skate's inner wing for +y, from its root at its origin to its joint at (0, 8, 0). |
| `skate_wing_l` | 17 x 8 x 1 | -0 | A skate's inner wing for +y, for the other side. |
| `skate_tip` | 10 x 9 x 0 | -0 | A skate's outer wing for +y, from the joint. |
| `skate_tip_l` | 10 x 9 x 0 | -0 | A skate's outer wing for +y, for the other side. |
| `cinder` | 37 x 18 x 10 | -3 | A cinder of the vents: a low back of plates with the heat showing between them; its origin is 4 over the ground. |
| `cinder_leg` | 2 x 6 x 5 | -3 | A cinder's leg for +y, from its hip at its origin, to the ground at (0, 5, -3.4). |
| `cinder_leg_l` | 2 x 6 x 5 | -3 | A cinder's leg for +y, for the other side. |
| `cinder_jaw` | 5 x 2 x 1 | -1 | A cinder's side jaw for +y, at (15, 1.6, -1.2): it opens about z. |
| `cinder_jaw_l` | 5 x 2 x 1 | -1 | A cinder's side jaw for +y, for the other side. |
| `warden_head` | 82 x 54 x 42 | -13 | The warden's head, the great serpent of the trench: 60 long, horned, its neck at its origin. |
| `warden_jaw` | 42 x 28 x 19 | -9 | The warden's lower jaw; it hinges at (14, 0, -6). |
| `warden_link` | 33 x 50 x 42 | -13 | A link of the warden's body, 26 long, its front at its origin; the game sizes each smaller toward the tail. |
| `warden_tail` | 68 x 22 x 52 | -26 | The end of the warden's tail, with its fluke. |
| `minnow` | 7 x 2 x 3 | -1 | A small fish of a school. |
| `fish_disc` | 7 x 1 x 8 | -4 | A disc of a reef fish, yellow with a dark bar. |
| `fish_dart` | 9 x 1 x 3 | -1 | A slim blue reef fish. |
| `fish_blush` | 6 x 2 x 5 | -2 | A round pink reef fish. |
| `fish_lamp` | 8 x 2 x 5 | -2 | A dark fish of the deep with a lit belly. |
| `fish_puff` | 7 x 6 x 4 | -2 | A puffer: a ball of spines with a small tail. |
| `jelly` | 8 x 8 x 5 | -0 | A jelly's bell, which the game pulses. |
| `jelly_arms` | 7 x 7 x 12 | -12 | A jelly's arms, hung from the bell's origin. |
| `jelly_glow` | 8 x 8 x 5 | -0 | A jelly of the deep, lit from inside. |
| `jelly_glow_arms` | 7 x 7 x 12 | -12 | The lit jelly's arms. |
| `drifter` | 28 x 14 x 10 | -2 | A drifter, a slow grazer of the reef under a shell like a hill: its body and head. |
| `drifter_fore` | 4 x 10 x 1 | -0 | A drifter's front flipper for +y, at (5, 6, -0.6). |
| `drifter_fore_l` | 4 x 10 x 1 | -0 | A drifter's front flipper for +y, for the other side. |
| `drifter_hind` | 3 x 5 x 1 | -0 | A drifter's hind flipper for +y, at (-6, 5, -0.8). |
| `drifter_hind_l` | 3 x 5 x 1 | -0 | A drifter's hind flipper for +y, for the other side. |
| `turtle` | 24 x 17 x 7 | -2 | A turtle of the reef: its shell, low and drawn out behind, its origin in the middle; its head joins at (9, 0, 0.2). |
| `turtle_head` | 10 x 5 x 4 | -2 | A turtle's neck and head, from the shell at its origin; the game turns it. |
| `turtle_fore` | 7 x 9 x 1 | -1 | A turtle's front flipper for +y, at (6, 6.4, -0.4), to its joint at (-1.5, 9, 0). |
| `turtle_fore_l` | 7 x 9 x 1 | -1 | A turtle's front flipper for +y, for the other side. |
| `turtle_tip` | 10 x 12 x 1 | -0 | The end of a turtle's front flipper for +y, from its joint. |
| `turtle_tip_l` | 10 x 12 x 1 | -0 | The end of a turtle's front flipper for +y, for the other side. |
| `turtle_hind` | 6 x 6 x 1 | -0 | A turtle's hind flipper for +y, at (-7.4, 4, -0.8). |
| `turtle_hind_l` | 6 x 6 x 1 | -0 | A turtle's hind flipper for +y, for the other side. |
| `whale_head` | 40 x 31 x 23 | -11 | A whale shark's head, 64 to 26 ahead of its origin at its first link: broad and flat, its mouth across the front. |
| `whale_head_marks` | 29 x 31 x 10 | 1 | The spots, bars and gills painted on `whale_head`, at its place. |
| `whale_shoulder` | 30 x 32 x 26 | -13 | A whale shark behind its head, from 26 ahead of its origin to it, with its gills; it goes with `whale_head`. |
| `whale_shoulder_marks` | 21 x 32 x 18 | -5 | The spots, bars and gills painted on `whale_shoulder`, at its place. |
| `whale_link_0` | 34 x 30 x 40 | -12 | A whale shark's first link, 30 long, with its great back fin. |
| `whale_link_0_marks` | 28 x 30 x 13 | 1 | The spots, bars and gills painted on `whale_link_0`, at its place. |
| `whale_link_1` | 30 x 25 x 22 | -11 | A whale shark's second link, 26 long. |
| `whale_link_1_marks` | 24 x 24 x 10 | 0 | The spots, bars and gills painted on `whale_link_1`, at its place. |
| `whale_link_2` | 28 x 16 x 23 | -10 | A whale shark's third link, 24 long, with its small fins. |
| `whale_link_2_marks` | 21 x 15 x 7 | 0 | The spots, bars and gills painted on `whale_link_2`, at its place. |
| `whale_tail` | 44 x 6 x 63 | -24 | A whale shark's tail fin, tall over and short under, from its stalk at its origin. |
| `whale_tail_marks` | 15 x 3 x 16 | 7 | The spots, bars and gills painted on `whale_tail`, at its place. |
| `whale_fin` | 28 x 34 x 2 | -1 | A whale shark's side fin for +y, 34 long and swept back, from its root at its origin. |
| `whale_fin_l` | 28 x 34 x 2 | -1 | A whale shark's side fin for +y, for the other side. |
| `whale_fin_marks` | 14 x 25 x 1 | 0 | The spots, bars and gills painted on `whale_fin`, at its place. |
| `whale_fin_marks_l` | 14 x 25 x 1 | 0 | The spots, for the other side. |
| `crab` | 6 x 6 x 3 | 1 | A small crab of the shallows' sand. |
| `crab_legs` | 4 x 8 x 3 | -0 | Three legs of the small crab, that step together. |
| `crab_legs_l` | 3 x 8 x 3 | -0 | The small crab's three other legs. |
| `crab_shore` | 6 x 6 x 3 | 1 | A dark red crab of the cay's sand. |
| `crab_shore_legs` | 4 x 8 x 3 | -0 | Three legs of the cay's crab, that step together. |
| `crab_shore_legs_l` | 3 x 8 x 3 | -0 | The three other legs of the cay's crab. |
| `squidlet` | 10 x 4 x 2 | -1 | A squid the length of a hand that jets backward: its mantle at +x, its arms behind. |
| `sea_star` | 7 x 8 x 1 | 0 | A star that lies on the floor. |
| `urchin` | 7 x 7 x 5 | -0 | An urchin of long spines. |
| `shark` | 39 x 8 x 16 | -5 | A gray shark of the slope: lean, its back dark and its belly white. |
| `shark_sail` | 7 x 1 x 5 | 7 | What of a gray shark's back fin is out of the water. |
| `shark_jaw` | 6 x 5 x 3 | -2 | A gray shark's lower jaw, which the game opens about y; it hinges at (13, 0, -0.9). |
| `shark_tail` | 10 x 2 x 17 | -6 | A gray shark's tail, which the game wags about its origin; it joins at (-17.6, 0, 0.3). |
| `shark_fin` | 8 x 11 x 1 | -0 | A gray shark's side fin for +y, at (7, 3.4, -1.8). |
| `shark_fin_l` | 8 x 11 x 1 | -0 | A gray shark's side fin for +y, for the other side. |
| `great` | 88 x 24 x 42 | -12 | The great shark: as long as a bus and as deep as a man is tall, scarred. |
| `great_sail` | 18 x 2 x 12 | 18 | What of the great shark's back fin is out of the water. |
| `great_jaw` | 13 x 14 x 6 | -4 | The great shark's lower jaw; it hinges at (31, 0, -2.4). |
| `great_tail` | 22 x 4 x 43 | -17 | The great shark's tail; it joins at (-41, 0, 0.6). |
| `great_fin` | 18 x 27 x 2 | -1 | The great shark's side fin for +y, at (17, 10, -5.4). |
| `great_fin_l` | 18 x 27 x 2 | -1 | The great shark's side fin for +y, for the other side. |
| `squid_mantle` | 110 x 38 x 37 | -17 | The giant squid's mantle, 106 long, from its collar behind the head at its origin to its point. |
| `squid_spots` | 74 x 40 x 17 | -1 | The lights in the giant squid's hide, which run and flash: it goes with `squid_mantle`. |
| `squid_fin` | 58 x 32 x 2 | -1 | The giant squid's fin for +y, a broad leaf by the mantle's point, from its root at its origin; the game waves it about x. |
| `squid_fin_l` | 58 x 32 x 2 | -1 | The giant squid's fin for +y, for the other side. |
| `squid_head` | 26 x 28 x 29 | -18 | The giant squid's head, 28 long, the mantle's collar behind its origin and its arms joined 14 ahead of it. |
| `squid_eye` | 11 x 3 x 11 | -5 | The giant squid's eye for +y, as wide as a diver is tall: gold, lit, with a black slot, looking along +y from its origin. |
| `squid_eye_l` | 11 x 3 x 11 | -5 | The giant squid's eye for +y, for the other side. |
| `squid_beak` | 13 x 10 x 7 | -2 | The giant squid's upper beak, at (17, 0, 1) of its head. |
| `squid_beak_low` | 13 x 10 x 7 | -5 | The giant squid's lower beak, at (17, 0, -1) of its head. |
| `squid_link` | 19 x 9 x 10 | -5 | A link of the giant squid's arm, 15 long along +x and thinning by 0.86; its suckers are on its -z side, which is turned inward. |
| `squid_tip` | 43 x 9 x 9 | -5 | The end of the giant squid's arm, as a link of it is, drawn out to a point. |
| `squid_cord` | 21 x 5 x 4 | -2 | A length of the giant squid's two long arms, 18 along +x, as thick at one end as at the other. |
| `squid_club` | 35 x 13 x 8 | -5 | The hooked club at the end of each long arm of the giant squid, 34 along +x; its suckers and hooks are on its -z side. |
| `bait` | 17 x 8 x 9 | -4 | A maw's heart, the great bait: a lump of dark meat with its lure still alight in it, 9 across. |
| `ink` | 2 x 2 x 2 | -1 | A ball of a cloud of ink, 1 to each side; the game heaps and swells them. |

## rooms.mesh

What stands in the rooms of Abyss Miner's subs and bases.

| Solid | Size, x y z | Lowest z | What it is |
| --- | --- | --- | --- |
| `in_console` | 6 x 12 x 16 | 0 | A console, 12 long and 6 deep: a sloped desk under three screens. |
| `in_helm` | 7 x 20 x 10 | 0 | The large sub's helm, 20 long and 6 deep, low under the window; its wheel is `in_yoke`. |
| `in_yoke` | 5 x 6 x 6 | -3 | The large sub's wheel, a yoke that the game turns about x, its column behind it. |
| `in_chart` | 16 x 16 x 9 | 0 | The chart table, 16 a side: a lit sea under glass, its floor in steps. |
| `in_workbench` | 6 x 24 x 8 | 6 | A workbench, 24 long and 6 deep: a press and a screen on its top, with a vise; what is under it and its tools are `in_workbench_2`. |
| `in_workbench_2` | 6 x 23 x 11 | 0 | What is under `in_workbench` and its board of tools, at the same place. |
| `in_suits` | 5 x 14 x 17 | 0 | A rack for suits, 14 long and 6 deep, three helmets on it and a box of masks in it; what hangs in it is `in_suits_2`. |
| `in_suits_2` | 2 x 12 x 10 | 1 | The three suits that hang in `in_suits`, at the same place. |
| `in_bunk` | 10 x 28 x 19 | 0 | Two bunks, 28 long and 10 deep, one over the other, with a ladder at its front; the beds on them are `in_bunk_2`. |
| `in_bunk_2` | 9 x 26 x 12 | 3 | The beds of `in_bunk`, made, at the same place. |
| `in_core` | 16 x 16 x 22 | 0 | The power room's column, 16 a side and 22 high: the two ends of a cage, its glass drawn by the game; its bars are `in_core_2`. |
| `in_core_2` | 14 x 14 x 19 | 2 | The bars, the hoops and the pipes of `in_core`'s cage, at the same place. |
| `in_engine` | 14 x 44 x 13 | 0 | An engine, 44 long along y and 14 deep, its front to +x: its tappets are the game's, and its pipes are `in_engine_2`. |
| `in_engine_2` | 14 x 44 x 19 | 3 | The pipes, the flywheel and the funnel of `in_engine`, at the same place. |
| `in_pump` | 12 x 16 x 22 | 0 | A bilge pump, 16 long and 12 deep: a drum, a motor and pipes to floor and ceiling. |
| `in_medbay` | 10 x 28 x 14 | 0 | The medbay, 28 long and 10 deep: a scanning arch, and a cabinet with a screen; the bed under the arch is `in_medbay_2`. |
| `in_medbay_2` | 9 x 25 x 9 | 0 | The bed of `in_medbay` and the plus on its cabinet, at the same place. |
| `in_rig` | 15 x 13 x 16 | 0 | The rig of a suit bay: a footplate, two bars to hold at (1.6, 5.2, 9) to each side, and a screen on its mast, 10 behind, which is `in_rig_2`. Its arms are drawn by the game. |
| `in_rig_2` | 5 x 12 x 19 | 0 | The mast of `in_rig`, at the same place. |
| `in_rig_ring` | 16 x 11 x 2 | 18 | The ring of light over the footplate of `in_rig`, on an arm from its mast. Its origin is the footplate's. |
| `in_uplink` | 6 x 7 x 16 | 0 | A base's uplink, 13 long and 6 deep: a desk with a screen; the drum of the cable beside it, which goes up through the roof, is `in_uplink_2`. |
| `in_uplink_2` | 7 x 6 x 22 | 0 | The drum of `in_uplink` and its cable, at the same place. |
| `in_hatch` | 15 x 14 x 2 | 20 | The large sub's top hatch from inside: over who climbs to it, at y 3.65, a round lid with its wheel in a collar; its ladder is `in_hatch_2`. |
| `in_hatch_2` | 8 x 8 x 22 | -0 | The ladder of `in_hatch`, 22 high, its rungs at x 0, y 0.35 from the floor's 2.2 up, 3 apart, at the same place. |

## dress.mesh

What makes the rooms of Abyss Miner's subs and bases lived in.

| Solid | Size, x y z | Lowest z | What it is |
| --- | --- | --- | --- |
| `hang_books` | 2 x 10 x 8 | 8 | Two shelves of books and a shell, 10 wide. |
| `hang_jars` | 2 x 10 x 5 | 9 | A shelf of jars with what was caught in them, lit, 10 wide. |
| `hang_board` | 1 x 10 x 6 | 9 | A board with notes, prints and a string between them, 10 wide. |
| `hang_map` | 1 x 13 x 7 | 9 | A framed chart of the sea, 13 wide. |
| `hang_screen` | 2 x 9 x 6 | 10 | Two screens on an arm, 9 wide. |
| `hang_tools` | 2 x 11 x 7 | 9 | Tools on a board, each on its peg, 11 wide. |
| `hang_pipes` | 4 x 8 x 22 | 0 | Pipes from the floor to the ceiling with a wheel and a gauge, 8 wide, 22 high. |
| `hang_panel` | 3 x 5 x 14 | 8 | A fuse box with its lids open and its cables, 7 wide. |
| `hang_lamp` | 3 x 3 x 3 | 14 | A round lamp in a cage on the wall, 4 wide: a warm light. |
| `hang_vent` | 4 x 9 x 4 | 17 | An air duct's grille under the ceiling, 9 wide. |
| `hang_bottle` | 2 x 3 x 8 | 6 | A fire bottle on its hook under its sign, 3 wide. |
| `hang_masks` | 2 x 10 x 5 | 9 | Hooks with a mask, fins and a belt, 10 wide. |
| `hang_print` | 1 x 7 x 5 | 11 | A picture of a fish in a frame, 7 wide. |
| `hang_reef_print` | 1 x 5 x 7 | 10 | A tall picture of the reef under the sun, 5 wide. |
| `hang_clock` | 1 x 7 x 4 | 13 | A brass clock and a depth gauge side by side, 7 wide. |
| `hang_fern` | 3 x 7 x 7 | 9 | A plant that hangs over the edge of its box, 8 wide. |
| `hang_rack` | 3 x 9 x 10 | 0 | Air bottles in a rack on the wall, 9 wide, on the floor. |
| `nook_plant` | 6 x 7 x 11 | 0 | A tall plant in a tub, 13 high. |
| `nook_palm` | 7 x 6 x 11 | 0 | Broad leaves in a square box, 12 high. |
| `nook_tank` | 5 x 5 x 15 | 0 | A round tank of water with coral and two fish in it, lit, 15 high. |
| `nook_barrels` | 5 x 6 x 7 | 0 | Two drums and a coil of hose on them, 8 high. |
| `nook_crates` | 5 x 7 x 8 | 0 | Boxes, one on another, and a rope, 9 high. |
| `nook_seat` | 6 x 7 x 8 | 0 | A soft chair with a cushion, 8 high, its front to +x. |
| `nook_lamp` | 6 x 6 x 15 | 0 | A standing lamp by a small table with a cup, 15 high: a warm light. |

## reef.mesh

What stands on Abyss Miner's seabed.

| Solid | Size, x y z | Lowest z | What it is |
| --- | --- | --- | --- |
| `coral_fan` | 20 x 13 x 20 | -1 | A sea fan in pink, 17 tall. |
| `coral_fan_o` | 20 x 13 x 20 | -1 | The sea fan in orange. |
| `coral_fan_v` | 20 x 13 x 20 | -1 | The sea fan in violet. |
| `coral_stag` | 19 x 19 x 14 | -1 | A stag coral, all forks, in gold. |
| `coral_stag_b` | 14 x 16 x 14 | -1 | Another stag coral, in blue. |
| `coral_stag_p` | 17 x 17 x 14 | -1 | Another stag coral, in pink. |
| `coral_tube` | 15 x 14 x 16 | -1 | Five tubes of coral with dark mouths, violet. |
| `coral_tube_o` | 15 x 14 x 16 | -1 | The tubes in orange. |
| `coral_brain` | 17 x 15 x 10 | -2 | A dome of grooved coral. |
| `coral_brain_g` | 17 x 15 x 10 | -2 | The dome in green. |
| `puff_0` | 1 x 1 x 1 | -0 | A lump of a vent's smoke, 1 across: its scale is its size. |
| `puff_1` | 1 x 1 x 1 | -0 | A lump of a vent's smoke, 1 across: its scale is its size. |
| `puff_2` | 1 x 1 x 1 | -0 | A lump of a vent's smoke, 1 across: its scale is its size. |
| `coral_table` | 27 x 21 x 15 | -2 | A table coral: three plates on a stem, 27 wide. |
| `coral_table_p` | 27 x 22 x 16 | -2 | The table coral in pink. |
| `coral_shelf` | 14 x 16 x 17 | -2 | Shelves of coral climbing a stone. |
| `coral_shelf_v` | 14 x 16 x 17 | -2 | The shelves in violet. |
| `coral_pillar` | 15 x 12 x 23 | -1 | Fingers of coral, 22 tall. |
| `coral_pillar_p` | 15 x 11 x 23 | -1 | The fingers in pink. |
| `coral_bubble` | 13 x 13 x 9 | -2 | A mound of round coral. |
| `coral_bush` | 11 x 12 x 9 | -1 | A bush of blunt coral. |
| `coral_bush_v` | 11 x 11 x 9 | -1 | The bush in violet. |
| `anemone` | 13 x 11 x 9 | -1 | An anemone with lit tips. |
| `anemone_o` | 13 x 11 x 9 | -1 | An anemone in orange. |
| `sponge_barrel` | 13 x 13 x 16 | -2 | A barrel sponge, 14 tall. |
| `sponge_vase` | 9 x 9 x 21 | -2 | A tall sponge, 19 tall. |
| `sponge` | 12 x 12 x 18 | -2 | A sponge, 12 wide and 16 high. |
| `sea_whip` | 6 x 6 x 31 | -1 | Whips of coral, 30 tall, that sway. |
| `kelp` | 20 x 18 x 51 | -1 | A stalk of kelp, 50 tall: a stem, blades that lift off it by turns, and floats at their roots. |
| `kelp_plain` | 20 x 18 x 51 | -1 | The stalk of kelp for far off. |
| `sea_grass` | 7 x 7 x 8 | -1 | A tuft of sea grass, 7 tall. |
| `sea_grass_tall` | 9 x 9 x 17 | -1 | Tall sea grass, 16 tall. |
| `weed_ribbon` | 11 x 11 x 22 | -1 | Broad ribbons of brown weed, 22 tall. |
| `weed_red` | 8 x 8 x 8 | -0 | A red weed: forked fronds, flat and broad at the tips. |
| `glow_weed` | 8 x 8 x 18 | -1 | Bright blades of the trench with a lit bud at the tip of the tallest. |
| `glow_bulb` | 17 x 13 x 26 | -1 | A stalk of the deep with a hanging lit bulb, 26 tall. |
| `lantern_stalk` | 9 x 8 x 44 | -1 | A stalk of the trench, 40 tall, with lit pods up it. |
| `glow_cap` | 15 x 13 x 14 | -1 | Caps of the deep that light the ground under them, 12 tall. |
| `sea_pen` | 13 x 15 x 29 | -2 | Sea pens, quills that stand in the sand, 27 tall, in amber. |
| `sea_pen_v` | 13 x 15 x 29 | -2 | The sea pens in plum. |
| `sea_pen_lit` | 13 x 15 x 29 | -2 | The sea pens with lit edges, pale. |
| `feather_star` | 19 x 19 x 13 | -0 | A feather star, 20 wide and 11 high, on top of a rock, wine red. |
| `feather_star_g` | 19 x 19 x 13 | -0 | The feather star in gold. |
| `gorgon` | 54 x 6 x 39 | -2 | A great sea fan, 40 wide and 38 high, wine red. |
| `gorgon_v` | 52 x 6 x 40 | -2 | The great sea fan in plum. |
| `glass_sponge` | 21 x 14 x 22 | -2 | Glass sponges: tall pale cups with wide lips, 20 tall, in a stand of three. |
| `black_coral` | 23 x 21 x 37 | -2 | A tree of black coral, 34 tall: a dark stem, and boughs like bottle brushes that hang. |
| `tube_anemone` | 18 x 18 x 14 | -2 | A tube anemone, 20 wide and 13 high: long plum arms and a pale tuft. |
| `tube_anemone_o` | 18 x 18 x 14 | -2 | The tube anemone in rust and white. |
| `droop_coral` | 13 x 15 x 27 | -25 | Soft coral that hangs from a roof, its origin at its foot, 24 long, rose. |
| `droop_coral_w` | 13 x 15 x 27 | -25 | The hanging soft coral in white and plum. |
| `net` | 47 x 8 x 21 | -2 | A torn trawl net, 40 wide and 18 high, hung from two bent stakes with floats on its line. |
| `clam` | 8 x 13 x 6 | 1 | A giant clam open, its pearl in it, 14 across, open to +x. |
| `clam_shut` | 8 x 13 x 5 | 1 | The clam shut. |
| `clam_low` | 12 x 21 x 6 | -1 | The giant clam's lower shell with its pearl, 21 across, open to +x. |
| `clam_top` | 12 x 21 x 5 | -1 | The giant clam's upper shell: draw it turned over about x, tipped open about y. |
| `shell_spiral` | 6 x 5 x 4 | -0 | A spiral shell, empty on the sand, 6 long. |
| `rock_a` | 24 x 21 x 17 | -3 | A rock, 24 wide and 14 high. |
| `rock_b` | 27 x 18 x 12 | -3 | A low slab, 28 wide and 8 high. |
| `rock_c` | 25 x 18 x 21 | -3 | A split rock, 26 wide and 18 high. |
| `boulder` | 19 x 19 x 36 | -3 | A tall dark stone of the deep, 34 high. |
| `pebbles` | 9 x 7 x 3 | -1 | A few stones on the sand. |
| `rock_arch` | 142 x 33 x 88 | -9 | A natural arch, 130 wide and 78 high, a gap 74 wide and 52 high under it. |
| `reef_arch` | 19 x 72 x 47 | -5 | A reef's arch, 70 long across +y, an opening 34 wide and 26 high, coral on its back. |
| `rock_shelf` | 40 x 36 x 12 | -9 | A shelf of rock that juts from a wall, 40 long along +x and 12 thick, its back at its origin. |
| `ember_rock` | 18 x 17 x 13 | -2 | A rock of the vents, 18 wide and 10 high, hot in its cracks. |
| `ribs` | 154 x 70 x 62 | -3 | The rib cage of something vast, 150 long along +x and 60 high, half sunk in the trench's floor. |
| `scrap_heap` | 13 x 12 x 8 | -2 | A heap of ship's scrap, 14 wide and 7 high, to cut up. |
| `rock_spire` | 41 x 39 x 104 | -6 | A spire of the drop-off, 96 tall. |
| `rock_stack` | 58 x 47 x 45 | -5 | Slabs of rock piled in steps, 60 wide and 40 high. |
| `stalagmite` | 14 x 15 x 29 | -3 | Cave stone that stands, 26 tall. Turned over it hangs from a roof. |
| `stalagmite_tall` | 21 x 23 x 55 | -3 | Taller cave stone, 52 tall. |
| `cave_column` | 28 x 28 x 95 | -4 | A cave's column from floor to roof, 90 tall. |
| `crystal_blue` | 14 x 14 x 18 | -2 | Crystals of the caves, blue, 16 tall. |
| `crystal_rose` | 18 x 13 x 18 | -2 | Crystals of the caves, rose, 16 tall. |
| `crystal_lit` | 19 x 16 x 22 | -2 | Crystals of the trench, lit, 20 tall. |
| `vent` | 31 x 30 x 51 | -4 | A vent's chimney, 46 tall: its mouth is at (1, 1, 45). |
| `vent_small` | 19 x 18 x 24 | -4 | A small vent, 20 tall: its mouth is at (1, 1, 19). |
| `tube_worms` | 13 x 13 x 18 | -1 | Worms of the vents: white tubes with red plumes, 15 tall. |
| `ore_base` | 18 x 17 x 9 | -2 | The stone an ore's shards stand in. |
| `shard_copper` | 5 x 5 x 12 | -2 | A shard of copper ore. |
| `shard_cobalt` | 5 x 5 x 12 | -2 | A shard of cobalt ore. |
| `shard_lumen` | 5 x 5 x 12 | -2 | A shard of lumen, the trench's ore. |
| `shard_iron` | 5 x 5 x 12 | -2 | A shard of iron ore. |
| `shard_quartz` | 5 x 5 x 12 | -2 | A shard of silica, for glass. |
| `shard_sulfur` | 5 x 5 x 12 | -2 | A shard of sulfur, from the vents. |
| `shard_garnet` | 8 x 7 x 10 | -2 | A crystal of garnet, the shallows' red stone. |
| `shard_jade` | 8 x 7 x 11 | -2 | Lumps of jade in bands, from round the cobalt. |
| `hulk` | 46 x 20 x 26 | -2 | A torn piece of a hull on the deep's floor, 46 long and 24 high: ribs on a keel, to cut up. Its plates are `shard_hull`. |
| `shard_hull` | 11 x 4 x 13 | -2 | A plate of a torn hull, 11 wide and 12 high, bent, its paint half gone. |
| `shard_ember` | 5 x 5 x 12 | -2 | A shard of ember, the vents' ore. |
| `ore_copper` | 3 x 3 x 3 | -0 | A loose piece of copper ore. |
| `ore_cobalt` | 3 x 3 x 3 | -0 | A loose piece of cobalt ore. |
| `ore_lumen` | 3 x 3 x 3 | -0 | A loose piece of lumen. |
| `ore_iron` | 3 x 3 x 3 | -0 | A loose piece of iron ore. |
| `ore_quartz` | 3 x 3 x 3 | -0 | A loose piece of silica. |
| `ore_sulfur` | 3 x 3 x 3 | -0 | A loose piece of sulfur. |
| `ore_garnet` | 3 x 3 x 3 | -0 | A loose piece of garnet. |
| `ore_jade` | 3 x 3 x 3 | -0 | A loose piece of jade. |
| `ore_ember` | 3 x 2 x 3 | -0 | A loose piece of ember. |
| `light_sand_0` | 10 x 0 x 0 | 0 | A stroke of the light the waves throw on sand, 10 long, flat: the game lays a net of them. |
| `light_sand_1` | 10 x 1 x 0 | 0 | A stroke of the light the waves throw on sand, 10 long, flat: the game lays a net of them. |
| `light_sand_2` | 10 x 1 x 0 | 0 | A stroke of the light the waves throw on sand, 10 long, flat: the game lays a net of them. |
| `light_rock_0` | 10 x 0 x 0 | 0 | A stroke of the light the waves throw on rock, 10 long, flat: the game lays a net of them. |
| `light_rock_1` | 10 x 1 x 0 | 0 | A stroke of the light the waves throw on rock, 10 long, flat: the game lays a net of them. |
| `light_rock_2` | 10 x 1 x 0 | 0 | A stroke of the light the waves throw on rock, 10 long, flat: the game lays a net of them. |
| `light_weed_0` | 10 x 0 x 0 | 0 | A stroke of the light the waves throw on weed, 10 long, flat: the game lays a net of them. |
| `light_weed_1` | 10 x 1 x 0 | 0 | A stroke of the light the waves throw on weed, 10 long, flat: the game lays a net of them. |
| `light_weed_2` | 10 x 1 x 0 | 0 | A stroke of the light the waves throw on weed, 10 long, flat: the game lays a net of them. |
| `cay_palm` | 32 x 30 x 48 | -4 | A palm of the sand cay, 44 tall, leaning along +x, its foot in the sand. |
| `cay_camp` | 52 x 33 x 28 | -3 | What lies on the sand cay: a pole with a pennant, a long bleached log, stones and a half buried crate, 60 wide. |
| `wreck_bow` | 135 x 76 x 76 | 0 | A freighter's bow, 120 long, torn off at x -50 and open there to swim in; its origin is on its keel. |
| `wreck_mid` | 88 x 79 x 62 | 0 | A freighter's middle, 90 long, its plates gone on one side so that a diver swims in between the ribs. |
| `wreck_stern` | 106 x 76 x 114 | 0 | A freighter's stern, 100 long, with its rudder, screw and bridge, torn open at x 45. |
| `container` | 49 x 20 x 20 | -0 | A shipping container, 48 long, shut. |
| `container_open` | 57 x 33 x 20 | -0 | A container with its doors open. |
| `wreck_plate` | 40 x 29 x 6 | -1 | A torn hull plate lying on the sand, 40 across. |
| `wreck_mast` | 88 x 16 x 13 | -0 | A ship's mast with its crow's nest, fallen, 90 long, along +x. |
| `barrel` | 9 x 9 x 13 | -2 | A steel drum, 8 wide and 11 high, leaning in the sand. |
| `crate` | 14 x 13 x 12 | -1 | A wooden crate from a wreck, 12 wide and 10 high, one board gone. |
| `anchor` | 24 x 11 x 23 | -1 | A ship's anchor, 24 wide and 20 high, one fluke deep in the sand. |
| `wreck_pipe` | 26 x 7 x 13 | 0 | Ship's pipes with a valve wheel, bent. |

## atoll.mesh

What the second reef of Abyss Miner has of its own.

| Solid | Size, x y z | Lowest z | What it is |
| --- | --- | --- | --- |
| `rose_coral` | 28 x 28 x 16 | -2 | A coral of whorled plates, as a rose, 28 wide and 15 high. |
| `rose_coral_c` | 28 x 28 x 17 | -2 | The rose coral in cream. |
| `candle_coral` | 19 x 16 x 28 | -2 | A bed of upright candles of coral, 26 tall, in honey. |
| `candle_coral_l` | 19 x 16 x 28 | -2 | The candles in lilac. |
| `elk_coral` | 26 x 28 x 16 | -2 | Broad flat antlers of coral that reach out, 30 wide and 16 high, in honey. |
| `elk_coral_c` | 27 x 28 x 16 | -2 | The antlers in cream and rose. |
| `moon_coral` | 34 x 31 x 19 | -2 | A great low dome of coral in lobes, 35 wide and 17 high, mint. |
| `moon_coral_r` | 34 x 31 x 19 | -2 | The dome in rose. |
| `sea_plume` | 11 x 11 x 28 | -1 | Soft plumes that sway, 27 tall, lilac. |
| `sea_plume_r` | 11 x 10 x 28 | -1 | The plumes in rose. |
| `glim_coral` | 11 x 11 x 13 | -1 | Short stalks with round lanterns that give a warm light, 10 high. |
| `glim_coral_r` | 11 x 11 x 13 | -1 | The lanterns in rose. |
| `kelp_amber` | 20 x 18 x 51 | -1 | The kelp of the east, amber, 50 tall. |
| `lighthouse` | 26 x 25 x 98 | -6 | The old light on the atoll's isle, 92 tall without its top, its foot in the sand: a white tower with two red bands. Its door is to +x. |
| `lighthouse_top` | 20 x 19 x 34 | 90 | What stands on the lighthouse, at its place: the gallery and its rail, and the lamp room with its cap. |
| `lighthouse_lamp` | 7 x 7 x 10 | 98 | The lamp of the lighthouse, at its place on it. |
| `keeper_hut` | 34 x 27 x 29 | -4 | The keeper's hut on the atoll's isle, 40 wide and 25 high, on short legs: a roof of palm, a porch to +x with a bench, and a line of floats. What stops a walker is `shore::HUT_PARTS`. |

## giants.mesh

What is giant in the deep of Abyss Miner.

| Solid | Size, x y z | Lowest z | What it is |
| --- | --- | --- | --- |
| `kelp_giant_foot` | 42 x 27 x 47 | -3 | The foot of a giant kelp: its holdfast, 22 wide, and the first 44 of its stem. |
| `kelp_giant` | 50 x 47 x 46 | -0 | A length of giant kelp, 44 of its stem, with seven blades and their floats. The next goes on its end. |
| `kelp_giant_far` | 51 x 47 x 45 | 0 | The length of giant kelp for far off. |
| `kelp_giant_top` | 58 x 52 x 36 | -0 | The top of a giant kelp, 34 high and 60 wide: it spreads under the surface. |
| `kelp_giant_amber_foot` | 42 x 27 x 47 | -3 | The foot of a giant kelp: its holdfast, 22 wide, and the first 44 of its stem, in the amber of the east. |
| `kelp_giant_amber` | 50 x 47 x 46 | -0 | A length of giant kelp, 44 of its stem, with seven blades and their floats. The next goes on its end, in the amber of the east. |
| `kelp_giant_amber_far` | 51 x 47 x 45 | 0 | The length of giant kelp for far off, in the amber of the east. |
| `kelp_giant_amber_top` | 58 x 52 x 36 | -0 | The top of a giant kelp, 34 high and 60 wide: it spreads under the surface, in the amber of the east. |
| `fan_giant` | 214 x 38 x 149 | -12 | A giant sea fan of the wall, 150 high and 190 wide, wine red, that bows over to +y. |
| `fan_giant_v` | 200 x 38 x 148 | -12 | The giant sea fan in plum. |
| `fan_giant_g` | 203 x 38 x 151 | -12 | The giant sea fan in gold. |
| `shelf_trunk` | 50 x 40 x 149 | -14 | The trunk of a giant shelf coral, 134 high, leaning to +x. |
| `shelf_plate` | 121 x 113 x 24 | -20 | A plate of it, 124 wide, its rim pale. |
| `shelf_trunk_r` | 50 x 40 x 148 | -14 | The trunk in rose. |
| `shelf_plate_r` | 122 x 113 x 23 | -20 | The plate in rose. |
| `tree_trunk` | 110 x 104 x 160 | -10 | The foot of a tree of the trench: roots 120 wide and a trunk to 150, 40 thick, with lit veins that climb it. |
| `tree_mid` | 39 x 34 x 135 | -1 | The trunk of a tree of the trench from 150, where its origin is, to 280, forked in three at its top. |
| `tree_bough` | 113 x 42 x 95 | -57 | A bough of a tree of the trench, 105 long along +x, that arches and hangs, with strands of lit pods. |
| `tree_bough_b` | 83 x 42 x 76 | -45 | A shorter bough, 78 long. |
| `bones_rib` | 46 x 237 x 235 | -17 | A joint of a leviathan's ribs, from the spine, 180 over its origin, to the floor on both sides, 226 wide. |
| `bones_rib_broken` | 46 x 206 x 208 | -17 | The joint of ribs with its left one broken off short. |
| `bones_joint` | 46 x 56 x 40 | -10 | A joint of a leviathan's tail or neck, 46 long, its middle at its origin, with its fins of bone. |
| `bones_skull` | 235 x 117 x 125 | 8 | A leviathan's skull, 210 long and 104 wide, its jaws open to +x: a small sub fits between them. |
| `bones_jaw` | 143 x 119 x 31 | 0 | The lower jaw of the skull, at the same place. |
