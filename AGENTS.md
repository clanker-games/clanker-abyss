# Abyss Miner

An underwater game in 3D with low-poly art, on Clanker Engine, a 2D engine in Rust made for AI agents: everything is code or plain data, and every frame can be run, read, drawn and checked headless. A crew of up to four starts on a boat over a reef, dives for ore and salvage, fights what the noise of cutting calls, and buys more: gear, supplies that fall from orbit, subs, bases. The deeper the water, the richer the ore and the harder the creatures. It is the owner's game, begun on 2026-12-18 from this brief: exploration, vehicles and gadgets in the way of a deep-sea survival game, but leaning fully into combat. On 2026-12-21 the owner asked for the boat as the start, subs bought later, supplies dropped from space with tiers of upgrades, co-op over iroh with shared worlds, large subs to customize, dive suits and bases.

## Status

The night of 2026-12-21 built the second pass, several sessions at once.

- Built: the crew of four with members kept by a shared world; the TENDER to walk on, drive and dive from; divers who swim, breathe, cut ore, strike with what is in hand, go out cold and are revived; the crew's stores, contracts, workshop and orders dropped from orbit, and what a diver wears; the PIKE to buy and board; saving in three slots, on the title screen and in the menu; mining, noise, torpedoes; a drowned crater 6,144 units a side, 8 units to a metre, with nine zones from a coral reef to a trench, caves, a wreck to swim through, waves, a day and a night; twelve kinds of creature in dens.
- Built too: the GRAMPUS to order, walk, drive, fit, paint, breach and weld, docking, and bases to found and build by hand, all in play by `src/vessels/`; lessons for a new crew, marks for one another, sounds.
- Hands made of code have played it whole, from a new game to a PIKE, a base and the GRAMPUS under way, alone and as four: `tests/whole_game.rs`. `docs/try-this-first.md` is what the owner should look at first, and what only a person can check.
- Known: a creature finds no way round a long wall and gives up. No person has played it or heard its sounds, and no match has been played between two machines: only between clients on one machine, in memory, `tests/matches.rs`, and over real iroh, `cargo run -q -p tools --release --example crew-check`.

## Tools

- Clanker Engine, at `../clanker-engine`, used by path. Its guide, `../clanker-engine/docs/guide.md`, is how to make a game with it: read it first. The reference docs it links, and the source of its crates, are there too. Nothing else in that repository is about making a game.
- `cargo sim`, `cargo play` and `cargo ship`, the engine's tools for this game, in `tools/`.
- Rust 1.99.0, pinned by `rust-toolchain.toml`.
- No other crates in the game: a test fails if `[dependencies]` holds anything but `engine` and `serde`.

## The project

- The canvas is 640x360, `CANVAS_SIZE`, and the frame is a scene in 3D ("Scenes" in the engine's guide) with a HUD in 2D over it. In the scene x is right and y is down seen from above, as in 2D, and z is up; the surface is at z = 0, so a depth is -z. Units are the scene's, 8 to a metre, and seconds; what a player reads is in metres.
- The game steps at a fixed 60 Hz. Frame 0 is the state after `new`, frame N the state after N steps.
- `src/lib.rs` is `World`, `Tuning`, `Event` and the `impl Game`, whose `NAME` is `abyss` and `TITLE` `Abyss Miner`: the state, the order of a step and of a frame, the scenarios and the invariants. `NAME` never changes: saves, matches and shared worlds are found by it. Each system is a module:
  - `src/crew.rs`: the divers. Who is in which seat, swimming, walking, breath, going out cold, what `use` would do (`World::prompt`), and each seat's camera (`World::view`).
  - `src/craft/mod.rs`: `Craft` and `CraftKind`, whatever a diver boards, drives or walks in: its boxes to walk on, its stations, its pose on the swell, and `Crafts::step`. `src/boat.rs` is the TENDER and `src/sub.rs` the PIKE.
  - The rest of `src/craft/` is the GRAMPUS, the large sub, and what crafts are fitted with: `docs/vessels.md`. `src/base/` is bases, the same doc. Neither knows of the `World`: `src/vessels/` joins them to it, `mod.rs` their step, damage and docks, `hands.rs` what a diver does aboard, `build.rs` building, `show.rs` what is drawn, `kept.rs` what is saved, `stage.rs` the scenarios. What a diver is aboard, a craft or a base, is `crafts.aboard(id)`; a craft's numbers with what is fitted are `craft.stats(&tuning)`.
  - `src/save.rs`: what a save keeps, `Kept`, and the world made from it.
  - The sea is laid out in `docs/sea.md`: its zones, what each gives, and who lives there.
  - `src/heights.rs`: the shape of the sea as whole numbers, `corner`: the table of depths, the reef, the blue hole, the rises, the tunnels, the large sub's lane, the crater's rim, and `Zone::at`. The named places are its constants.
  - `src/seabed.rs`: that shape as the game meets it: the files written from it, `floor_height` and `roof` read back from them, what stands on the floor, `all_spots` and `spots_near`, and `solid` and `blocked`, what stops a ball.
  - `trim.mesh`, `seabed::trim_mesh`, is laid on the floor as thin as paint: a land has one color a cell, so it cuts the corners of the stairs that a patch's edge would be, and draws the dark layers of the cliffs. Patches and layers are shapes and not patterns of a `surfaces.txt`, which cost by the pixel: 3 to 7 ms of a deep frame.
  - `src/wreck.rs`: the wrecked freighter as plates in a frame of its own, from which both `assets/ship.mesh` and what stops a diver are worked, and the salvage in its holds. `src/landmarks.rs`: the arches, columns and older wrecks, placed by hand, each with capsules that stop things.
  - `src/finds.rs`: the earlier crew's boxes, two a zone, each opened once: `World::finds`.
  - `src/shoals.rs`: the fish and the vents' smoke, which are in no state.
  - `src/life.rs`: the creatures: kinds, moods, and how each way of hunting goes, at a list of `Prey` whose bites come back as `Bite`s; rock stops them. `src/dens.rs`: where they live, worked from the shape of the sea and in no state. Only dens near the crew are awake.
  - `src/mining.rs`: the nodes of ore, the `Cutter`s that cut them, and the noise.
  - `src/arms.rs`: torpedoes and blasts.
  - `src/surface.rs`: the waves and `swell`, their height anywhere at a step, `riding`, how a boat lies on them; the day, `daylight`; the sky, clouds and stars; and the land that stands out of the water.
  - `src/water.rs`: `draw_scene`, how a frame is put together for an eye over the water or under it, given what else to draw on each `Side`; the water's color and murk by depth, zone and hour; and what drifts for show: specks, schools, bubbles.
  - `src/marks.rs`: the mark a diver sets on what they look at, `World::looked_at`, for the whole crew to see.
  - `src/lessons.rs`: what a new crew is asked to do next, one list for all of them, and its line and mark; after its last step `World::next_for` in `src/supply/needs.rs` goes on to the last contract, by way of the PIKE and the GRAMPUS. A crew is never told nothing: `tests/whole_game.rs` holds that.
  - `src/voices.rs`: the sounds that last, engines, cutters, breath and the water, named from the state. `docs/sounds.md` lists every sound.
  - `src/ways.rs`: headings, tilts and turns.
  - `src/supply/`: what is gathered, made, sold, ordered and worn. `Supply` is the crew's, `Kit` one diver's, and every act is a `Command` to `Supply::act`. `goods.rs` the list of goods, `contracts.rs` the tiers, `craft.rs` the recipes, `needs.rs` what a contract is short of and what a new crew is told to do next, `drops.rs` the pods, `gear.rs` what a diver wears, `screens.rs` the pages' widgets and `pages.rs` their drawing. The design is `docs/supply.md`.
  - `src/hud.rs`: everything drawn over the scene, and the hint bar.
- `tuning.toml` holds the tuning, a table a system: `[diver]`, `[boat]`, `[sub]`, `[camera]`, `[water]`, `[laser]`, `[torpedo]`, `[life]` with a table a kind, and those of the modules. `start` names where the game starts: `boat`, or a scenario of `World::stage` with member 1 in seat 0: `deck`, on the boat; `shop`, there with credits, full stores and three tiers met; `dive`, a diver at copper; `dusk` and `deep`, one at cobalt and at lumen in the gear for it; `sub`, on the boat with a PIKE beside it; `ore`, `slope` or `trench`, in a PIKE at a node of that zone's ore; `hunt`, `ore` with a snapper coming; `grampus`, at the helm of a GRAMPUS with a PIKE in her bay; `base`, in a small base with kits of every part. `cargo sim run --set start=trench` starts there, and so does a test.
- `assets/palette.txt` is 32 colors in seven ramps, full. `python scripts/models.py` writes every solid but the floor's and those of `python scripts/vessels.py`, which are `vessels.mesh` and `base.mesh`: `models.mesh`, `boat.mesh`, `diver.mesh`, `life.mesh`, `rooms.mesh`, `dress.mesh` and `reef.mesh`, and `docs/art.md`, the list of them with their sizes and how they go together: change the scripts, not the files. `python scripts/pieces.py`, run after either, cuts the solids that cast shadows near the eye into small pieces, `pieces.mesh`, and `pieces::draw` draws a solid as its pieces: the engine's shadows cost by the faces of each solid near a shadow's edge. It writes `far.mesh` too, plainer twins of the reef's solids that `seabed::draw_spot` draws far off. `assets/seabed.mesh` is the floor, written by `cargo run -q --example seabed` from `seabed::seabed_mesh`: a test fails when the file is not what the function gives, so run it after any change to the heights. `assets/sounds.toml` is the sounds and `docs/sounds.md` where each belongs: a test keeps the two the same.
- `src/craft/sight.rs` is what an eye in rooms can see through windows and doors: all else is left out of the frame. A thing drawn under the water asks `water::Hides` first.
- `src/craft/dress.rs` is what hangs in the rooms of a craft or a base and their tones, by what a room is for: `hang_` and `nook_` solids of `dress.mesh`. `src/figure.rs` draws a diver from what they wear and what they do, and `src/beasts.rs` a creature, each put together from the parts of a mesh file. They hold no state.
- The mouse turns the view, `Game::LOOK`: scripts write a move as `~dx,dy`. Up and down go ahead and back, left and right slide, `a` jumps or rises and `b` sinks. The game's own actions are `fire`, `mine`, held to cut, `use`, `tablet`, `build`, `lamp`, `ping`, `decoy`, `view` and `mark`: `cargo sim run --set start=dive --input "mine:120 fire"`. A test parses a script with `Script::parse_for::<World>(text)`, since `parse_inline` knows no actions. A new action goes at the end of `World::ACTIONS`.
- Name a button in the game's text as `{a}`, `{b}`, `{fire}` or `{mine}`, never as a key; the line of what the buttons do is the engine's `HintBar`, `hud::BAR`. Measure such text with `hud::shown_len`. `sim`, `play` and the player name the buttons; an example that draws a frame calls `hud::name_buttons` first.
- `tests/world.rs` checks the assets, the mesh file, every start, that the player's figure shows, and a busy run of four twice and from any frame; `tests/seabed.rs` the floor, the walls and the spots, `tests/surface.rs` the waves and the day, `tests/places.rs` the wreck and the arches, `tests/finds.rs` the boxes, `tests/life.rs` the creatures; `tests/crew.rs` the divers, the boat, friends and saves; `tests/play.rs` the sub, mining, creatures and torpedoes; `tests/matches.rs` matches between clients over a late link in memory: joining late, leaving, a member in another seat, a session from a save; `tests/words.rs` the button names on every device and where a lesson is said; `tests/whole.rs` from the shop to the sea: a GRAMPUS ordered and boarded, a base hauled in and founded; `tests/first_day.rs` hands made of code that play the first minutes as 1 to 4 players would, and print how long it took with `-- --nocapture`. `tests/first_hour.rs` and `tests/first_sub.rs` play from the deck to the second contract and to the first PIKE, and `tests/whole_game.rs` the whole game, its two long tests with `cargo test --release --test whole_game -- --ignored --nocapture`, 5 s alone and 20 s as four. Its head names the variables that play another sea, print the lines and draw pictures. `tests/pilot/mod.rs` is how such hands steer the boat. `tests/vessels.rs` the large sub, docks and bases as players have them, `tests/voyage.rs` long rough voyages of 1 to 4 hands made of code, who walk, weld, dive out and dock while she turns and is bitten, and `tests/craft_*.rs` and `tests/base_build.rs` the rules under them. `tests/art.rs` the figures put together by code; `tests/dependencies.rs` checks the dependencies.
- `assets/icons.png` and `icons.sprites` are the goods' icons, written by `python scripts/icons.py`, which needs Pillow: change the script. `cargo run -q --example pages` draws every supply page to `out/pages/`. `cargo run -q --example drops` draws the falls to `out/drops/`. `cargo test --test supply_balance -- --nocapture` prints how long a made-up crew takes from nothing to the last contract.
- `examples/scene.rs` draws what a seat sees after a script, HUD and all, any number at a time: `cargo run -q --example scene -- NAME START "SCRIPT"`, to `out/scene/`. `examples/aboard.rs`, `fleet.rs`, `base.rs` and `panels.rs` draw the rooms, the hulls, a base and the consoles.
- `examples/gallery.rs` draws any solids side by side to `out/gallery`, read from the files as they are, or one in the game's water, `examples/time.rs` times a step and a frame, and `examples/frame.rs` a frame's parts at six places, the draw list apart from the canvas.
- `.cargo/config.toml` has the game built for processors since about 2009, x86-64-v2, which draws a frame 15 to 25% faster. The picture is drawn on one core of the processor and never by the graphics card, and the window waits for the screen, so a frame over 16.7 ms may show at 30 a second.
- `Cargo.toml` pins the engine's commit in `[workspace.metadata.engine] rev`, and `.github/workflows/ship.yml` builds the game on GitHub for Windows, Linux and the browser from it.
- `NOTES.md` is what changed for the players, which each release carries and the launcher and the games page show: a draft under `# Next`, then each release's notes, newest first. The guide's "Release notes" has its shape.

## Several players

Four seats play one `World` by rollback, `Netcode::Rollback` over iroh, and a shared world keeps up to eight members. Every rule of the engine's "Rollback matches" and "A world kept between sessions" holds, and these are the game's own:

- A player is a member, 1 to 8, whose things stay theirs from session to session; a seat, 0 to 3, is only where they sit today. State of a player's goes in `Diver`, by member, never by seat. State of the crew's goes in `World`.
- `World::step_players` is the only place that reads the inputs. It puts each in its diver, `Diver::input`, and every system then asks the diver: `diver.holds(MINE)`, `diver.presses(USE)`, `diver.moves()`. These say no while the diver has a panel open or is out cold.
- Go through the crew in the order of `crew.here()`, all of them moved before any acts.
- A new thing to do is one of three: an act of the hands, a branch in `World::act`; a thing `use` does, a variant of `Prompt` offered in `World::prompt` and done in `World::use_prompt`, which the hint bar and the line under the cross then show by themselves; or a page, a `Page` of `src/supply/screens.rs`, opened as `Diver::kit.screen`.
- Aboard a craft a diver's `pos` is the feet in the craft's own frame. `World::body(member)` is their middle in the world wherever they are, and `World::view_of(member)` the way they look.
- What a diver can do with what they wear is `Diver::gear`, the one place gear changes a number, from `Diver::kit`, a member's pack, worn gear, open page and feed (`kit.note("...")` tells them a line).
- An event that concerns a player names the member, and one that is heard has its place in `at`, listed in `sound_place`.
- To keep a thing between sessions, give it a field of `save::Kept` with `#[serde(default)]`. A save may be made at any step, and the per-step check loads and saves each again.
- Keep a step under a millisecond and the state small: a late input makes up to twelve steps again in one frame. What only decorates goes in a `Decor` or is worked out from `tick` as it is drawn.
- A script gives each player a track, `--input "#1 up:30 | #2 left:60"`, a member named by `#`; `--seat 1` draws what the second sees. With no `#`, a seat but the first comes in at the first thing its track does.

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
- `cargo run -q --release --example seabed`: writes `assets/sea.land`, `caves.mesh`, `trim.mesh`, `surface.mesh` and `ship.mesh` from the code of the sea. `python scripts/models.py`: writes the other mesh files and `docs/art.md`. `cargo run -q --example gallery`: the solids side by side. `cargo run -q --release --example time`: a step's and a frame's time; a frame is 8 to 12 ms.
- `cargo play`: the window, to play. The mouse looks, the left button fires, the right cuts and E uses. R resets, F12 bookmarks the frame on screen, Esc quits. It applies edits to `tuning.toml` and the asset files as they are saved. An agent that opens it gives it `--out out/test/NAME`.
- `cargo run -q --release --example view -- list` draws the sea with no player in it from 14 kept places to `out/view`, with each frame's time, and `-- NAME X Y Z HEADING TILT [TICK]` from any other; look at it after a change to the sea. `python scripts/sheet.py OUT COLUMNS PNG...` puts pictures side by side.
- `cargo sim assets --scale 1` draws every solid on one sheet, which is too tall at the default scale, `cargo sim sound NAME` writes a sound as a WAV and a picture, `cargo sim check` and `cargo sim fuzz` check runs, and `cargo sim search` finds input that reaches a goal. `cargo sim run --help` lists every flag, and the guide has the rest.
- `cargo ship`: the game for people without Rust, in `out/ship`: a zip for this machine and a zip of the web page for itch.io. `cargo ship serve` plays the web page on localhost, and `cargo ship pin` pins the engine's commit for CI. The guide's "Shipping" has the rest.
- `python ../clanker-engine/scripts/sound_pick.py "a big dog barking once" --animal dog`: an animal's sound, cut from the engine's library of recordings that are free to use and ordered by the ear; `open` gives the owner a page to click each clip and pick one; `take CLIP ASSET` puts one in the game with its credit in `CREDITS.txt`, which `cargo ship` ships. An animal is a recording, never layers or sfxr. The guide's "Sound" has the rest.
