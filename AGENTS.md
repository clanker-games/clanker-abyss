# Abyss Miner

An underwater game in 3D with low-poly art, on Clanker Engine, a 2D engine in Rust made for AI agents: everything is code or plain data, and every frame can be run, read, drawn and checked headless. The player pilots a sub through a small sea, mines ore with a laser, and fights what the noise of mining calls. The deeper the water, the richer the ore and the harder the creatures. It is the owner's game, begun on 2026-12-18 from this brief: exploration, vehicles and gadgets in the way of a deep-sea survival game, but leaning fully into combat.

## Status

The first pass is built: one sea, one sub, one weapon.

- Built: a drowned crater 6,144 units a side, about 8 units to a metre, with nine zones from a coral reef to a trench, caves among them; kelp, coral, rocks and ore by zone; the sub, steered by mouse look; the mining laser and its noise; three kinds of creature, one a zone; torpedoes; hull, hold and a dock that banks, mends and loads; the water's color and murk by depth; a HUD; nine sounds from presets.
- Not built, the owner's to choose among: anything to spend banked ore on (upgrades to hull, hold, laser and tubes, new weapons and gadgets, other subs); a crush depth that an upgrade lifts; more of the sea, with caves and wrecks; creatures with other ways of attacking; a lasting sound for the laser and the sub; saving; a title screen.
- Known: a creature swims through rocks and the dock, which stop only the sub and a torpedo. No person has played it or heard its sounds.

## Tools

- Clanker Engine, at `../clanker-engine`, used by path. Its guide, `../clanker-engine/docs/guide.md`, is how to make a game with it: read it first. The reference docs it links, and the source of its crates, are there too. Nothing else in that repository is about making a game.
- `cargo sim`, `cargo play` and `cargo ship`, the engine's tools for this game, in `tools/`.
- Rust 1.99.0, pinned by `rust-toolchain.toml`.
- No other crates in the game: a test fails if `[dependencies]` holds anything but `engine` and `serde`.

## The project

- The canvas is 640x360, `CANVAS_SIZE`, and the frame is a scene in 3D ("Scenes" in the engine's guide) with a HUD in 2D over it. In the scene x is right and y is down seen from above, as in 2D, and z is up; the surface is at z = 0, so a depth is -z. Units are the scene's, and seconds.
- The game steps at a fixed 60 Hz. Frame 0 is the state after `new`, frame N the state after N steps.
- `src/lib.rs` is `World`, `Tuning`, `Event` and the `impl Game`, whose `NAME` is `abyss` and `TITLE` `Abyss Miner`: the state, the order of a step and of a frame, the dock's rule, the scenarios and the invariants. Each system is a module:
  - `src/heights.rs`: the shape of the sea as whole numbers, `corner`: the table of depths, the reef, the blue hole, the rises, the tunnels, the large sub's lane, the crater's rim, and `Zone::at`. The named places are its constants.
  - `src/seabed.rs`: that shape as the game meets it: the files written from it, `floor_height` and `roof` read back from them, what stands on the floor, `all_spots` and `spots_near`, the dock's place and drawing, and `solid` and `blocked`, what stops a ball.
  - `src/wreck.rs`: the wrecked freighter as plates in a frame of its own, from which both `assets/ship.mesh` and what stops a diver are worked, and the salvage in its holds. `src/landmarks.rs`: the arches, columns and older wrecks, placed by hand, each with capsules that stop things.
  - `src/shoals.rs`: the fish and the vents' smoke, which are in no state.
  - `src/sub.rs`: the sub, how it is steered and stopped, and the camera behind it.
  - `src/life.rs`: the creatures: kinds, numbers, roaming, hunting, biting, stocking.
  - `src/mining.rs`: the nodes of ore, the laser, and the noise.
  - `src/arms.rs`: torpedoes and blasts.
  - `src/surface.rs`: the waves and `swell`, their height anywhere at a step, `riding`, how a boat lies on them; the day, `daylight`; the sky, clouds and stars; and the land that stands out of the water.
  - `src/water.rs`: `draw_scene`, how a frame is put together for an eye over the water or under it, given what else to draw on each `Side`; the water's color and murk by depth, zone and hour; and what drifts for show: specks, schools, bubbles.
  - `src/supply/`: what is gathered, made, sold, ordered and worn. `Supply` is the crew's, `Kit` one diver's, and every act is a `Command` to `Supply::act`. `goods.rs` the list of goods, `contracts.rs` the tiers, `craft.rs` the recipes, `drops.rs` the pods, `gear.rs` what a diver wears, `screens.rs` the pages' widgets and `pages.rs` their drawing. The design is `docs/supply.md`. It is not wired into `World` yet.
  - `src/hud.rs`: everything drawn over the scene, and the hint bar.
- `tuning.toml` holds the tuning, a table a system: `[sub]`, `[camera]`, `[water]`, `[laser]`, `[torpedo]`, `[dock]`, `[life]` with a table a kind. `start` names where the game starts: `dock`, or a scenario of `World::stage`, `ore`, `slope`, `trench` or `hunt`, the sub at a node of that zone's ore, `hunt` with a snapper coming. `cargo sim run --set start=trench` starts there, and so does a test.
- `assets/palette.txt` is 32 colors in seven ramps, full. `python scripts/models.py` writes every solid but the floor and the vessels', `models.mesh`, `boat.mesh`, `diver.mesh`, `life.mesh` and `reef.mesh`, and `docs/art.md`, the list of them with their sizes and how they go together: change the scripts, not the files. `assets/sea.land` is the floor, 384 by 384 cells of 16 units, and `assets/caves.mesh` the rock over its tunnels, both written by `cargo run -q --release --example seabed` from `src/heights.rs`: a test fails when a file is not what the functions give, so run it after any change to the shape, and after a merge that touches it. The same example writes `assets/surface.mesh`, the waves, the clouds and the land over the water, from `src/surface.rs`. `python scripts/sea_map.py` draws the floor from above to `out/sea_map.png`. `assets/sounds.toml` is the sounds.
- `src/figure.rs` draws a diver from what they wear and what they do, and `src/beasts.rs` a creature, each put together from the parts of a mesh file. They hold no state.
- The mouse turns the view and the sub, `Game::LOOK`: scripts write a move as `~dx,dy`. Up and down drive the sub the way it faces, left and right slide it, `a` rises and `b` sinks. The game's own actions are `fire`, a torpedo, and `mine`, the laser, held: `cargo sim run --input "mine:120 fire"`. A test parses a script with `Script::parse_for::<World>(text)`, since `parse_inline` knows no actions.
- Name a button in the game's text as `{a}`, `{b}`, `{fire}` or `{mine}`, never as a key; the line of what the buttons do is the engine's `HintBar`, `hud::BAR`.
- `tests/world.rs` checks the assets, the mesh file, every start, that the sub shows, and a run twice and from any frame; `tests/seabed.rs` the floor, the walls and the spots; `tests/play.rs` each rule of play. `tests/art.rs` the figures put together by code; `tests/dependencies.rs` checks the dependencies.
- `assets/icons.png` and `icons.sprites` are the goods' icons, written by `python scripts/icons.py`, which needs Pillow: change the script. `cargo run -q --example pages` draws every supply page to `out/pages/`. `cargo run -q --example drops` draws the falls to `out/drops/`. `cargo test --test supply_balance -- --nocapture` prints how long a made-up crew takes from nothing to the last contract.
- `examples/gallery.rs` draws any solids side by side to `out/gallery`, read from the files as they are, or one in the game's water, and `examples/time.rs` times a step and a frame.
- `Cargo.toml` pins the engine's commit in `[workspace.metadata.engine] rev`, and `.github/workflows/ship.yml` builds the game on GitHub for Windows, Linux and the browser from it.
- `NOTES.md` is what changed for the players, which each release carries and the launcher and the games page show: a draft under `# Next`, then each release's notes, newest first. The guide's "Release notes" has its shape.

## Working rules

- Change only this folder. The engine is read-only.
- Check the engine's API against its guide and source, not memory.
- Ground drawn by `ground` lines starts from one main tone that covers about three quarters of each kind, as the guide's "Ground" shows: `JOO` or `JOa`, not `JO`, which splits it half and half and reads as camouflage.
- Write tests with the code. A feature without a headless test is not finished.
- Keep tool output short by default, because it lands in an agent's context. Write full dumps to files.
- `cargo test` and `cargo lint` both pass when the work is done.
- Stage files by name and never throw away changes that are not yours: another session may be working here. `.claude/settings.json` denies the commands that would, `git add -A` and `git reset --hard` among them, and the reads of the owner's sign-in tokens.
- A change a player would notice adds its line under `# Next` in `NOTES.md`, in the player's words, in the commit that makes it. Before a release is tagged, `cargo ship notes TAG` makes the draft that tag's notes: commit it, then tag.

## Environment

- Windows 11. The default shell is PowerShell.
- The folder is a git repository on branch `main`.

## Commands

- `cargo test`: every test of the game.
- `cargo lint`: clippy on the game and its tools with warnings as errors. It enforces the bans that keep game code deterministic.
- `cargo sim run --input "~0,120 up:120 mine:60"`: run a script headless. It prints the frames and the hash, and writes the state, the events and the replay in `out/sim`. `--get PATH` prints one field of the end state, `--events all` the events.
- `cargo sim run --set start=trench --input "mine:60" --shot end`: the same with a PNG of the end frame in `out/sim`, and a `seen` line of what the scene hides. `--sheet every:10` puts up to 16 frames on one sheet, and `--pick X,Y` names every draw command that wrote that pixel.
- `cargo run -q --release --example seabed`: writes `assets/sea.land`, `caves.mesh`, `surface.mesh` and `ship.mesh` from the code of the sea. `python scripts/models.py`: writes the other mesh files and `docs/art.md`. `cargo run -q --example gallery`: the solids side by side. `cargo run -q --release --example time`: a step's and a frame's time; a frame is 8 to 12 ms.
- `cargo play`: the window, to play. The mouse steers, the left button fires and the right cuts. R resets, F12 bookmarks the frame on screen, Esc quits. It applies edits to `tuning.toml` and the asset files as they are saved. An agent that opens it gives it `--out out/test/NAME`.
- Saving: when the game first saves, set `const SLOTS: u32 = 3;` and give `fn summary`, so the shipped player opens on a title screen with `Continue`, `New game`, `Load` and `Delete` (the engine's A147, "Save slots and the title screen" in its guide); a signed-in player's slots 1 to 3 are then kept in the cloud too, with no code of the game's (A188, "Saves in the cloud").
- `cargo run -q --release --example view -- list` draws the sea with no player in it from 14 kept places to `out/view`, with each frame's time, and `-- NAME X Y Z HEADING TILT [TICK]` from any other; look at it after a change to the sea. `python scripts/sheet.py OUT COLUMNS PNG...` puts pictures side by side.
- `cargo sim assets --scale 1` draws every solid on one sheet, which is too tall at the default scale, `cargo sim sound NAME` writes a sound as a WAV and a picture, `cargo sim check` and `cargo sim fuzz` check runs, and `cargo sim search` finds input that reaches a goal. `cargo sim run --help` lists every flag, and the guide has the rest.
- `cargo ship`: the game for people without Rust, in `out/ship`: a zip for this machine and a zip of the web page for itch.io. `cargo ship serve` plays the web page on localhost, and `cargo ship pin` pins the engine's commit for CI. The guide's "Shipping" has the rest.
- `python ../clanker-engine/scripts/sound_pick.py "a big dog barking once" --animal dog`: an animal's sound, cut from the engine's library of recordings that are free to use and ordered by the ear; `open` gives the owner a page to click each clip and pick one; `take CLIP ASSET` puts one in the game with its credit in `CREDITS.txt`, which `cargo ship` ships. An animal is a recording, never layers or sfxr. The guide's "Sound" has the rest.
