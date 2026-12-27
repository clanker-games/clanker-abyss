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
