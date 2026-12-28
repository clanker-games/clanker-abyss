# Try this first

v0.9 has been played by the owner. What was built since, a rig to start on, easier building, a ball turret, trade under the water and more for the GRAMPUS, has been played by code and never by a person. This is the order to look at it in, then the starts of older versions, and then what only a person can check.

`cargo play` opens the game. WASD swims and walks, the mouse looks, the left button strikes, the right one cuts, E uses, Tab opens your pack, B builds, G marks a thing for the crew, F3 shows the frame's time, Esc quits. Where the game starts is `start` in `tuning.toml`, read again with R.

## An hour, in this order

1. `start = "platform"`: a new game, on the rig. Follow the yellow line at the top. It leads from the first dive to a boat, a sub, a base, the GRAMPUS and the last contract.
2. `start = "shop"`: on the boat with 6,000 credits, full stores and three tiers of contracts met. Order a PIKE or a GRAMPUS, watch it come down, board it. For a GRAMPUS sail to deep water first: the line says where.
3. `start = "grampus"`: at the helm of the large sub, with a PIKE in her bay. Walk her rooms, refit and paint her, take the PIKE out.
4. `start = "base"`: in a small base with kits of every part. B, then E for the menu of parts, the left button to set the one you picked.
5. `start = "deep"`: a diver in the best gear in the trench. `"hunt"` is a PIKE with something coming.

Every other start: `boat`, a new game as it was, on a TENDER, `deck` on the boat, `dive` at copper, `dusk` at cobalt in the gear for it, `jetski` astride one by the boat, `sub` on the boat with a PIKE beside it, `ore`, `slope` and `trench` in a PIKE at that zone's ore, and those below. Any of them begins at night with ` night` after its name: `"dive night"`.

## New since v0.9, never played by a person

Set `start`, look, press R for the next. The five that show the most are 1, 5, 7, 9 and 12.

The rig:

1. `start = "platform"`: the rig. Walk it, dive off its west side to the reef, meet the first two contracts and buy the boat. Is the way to the desk plain, is it too long before you have a boat, and are 250 credits right? She comes down in the drydock: E at the quay takes you over to her, and the way out is north, by the two lamps.
2. `start = "sub"`: drive a PIKE to the rig, in by the open end of the drydock or up from below, then climb the ladder and fit her out at the console on the quay. Is that a trip worth making, or a nuisance?
3. `start = "platform night"`: do its lamps bring you home?

Building:

4. `start = "base"`: B, then E. Is every part easy to find in the menu, and does it say enough?
5. `start = "outpost"`: a turbine, a sentry and a drill rig stand by themselves near a base, and you hold another turbine. Look at the ground and set it. Is 30 m far enough, `near` in `[base]`?
6. `start = "shaft"`: at the foot of a shaft of three floors. E climbs. Is the hitch gone on your screen, and is the climb too fast? `start = "deck"` has the workshop with its BASE tab, and `start = "rig"` the drill rig whose sentries leave no biogel now: is it still worth it?

Weapons:

7. `start = "ball"`: in the MARLIN's ball turret, under her keel, with torpedo tubes fitted and hunters called. The left button shoots, the right fires a torpedo, the keys steer her while nobody is at the wheel. Look all round, down at the pot, and up. Is the frame in the way, is the swing of the mouse right, and does steering from there make sense? `"ball night"` is the same in the dark, with its searchlight.
8. `start = "launcher"`: in a GURNARD with the shoulder launcher and things coming. The key that builds fires it. Is eight enough, and does one hit hard enough? The suit is fitted out standing on the floor of the drydock, or in the GRAMPUS's cradle while she lies there: is that plain?

Trade from under the water:

9. `start = "uplink"`: in a base by its uplink, with 12,000 credits. E, and order plating I to III and some plate: the page says that the fittings go to the rig, for this base has no dock pool, and the plate comes down the cable. Go out and watch it. Is 600 credits the right price, and is the way to it early enough?
10. `start = "float"`: by the stores of the GRAMPUS, away from the boat. E, ORDERS, SELL: sell a few things and close the page. The float goes up with them and hunters come. Is the wave too much for what a load brings, or too little? Its numbers are `[supply.float]`.

The GRAMPUS:

11. `start = "gunner"`: at the GRAMPUS's guns with hunters over her and under her. V goes to the view from under her keel and back, and the panel says how many are on the side you do not see. The left button fires at what is under the cross. Is the belly view wide enough, and is V the key you would reach for?
12. `start = "mender"`: on her upper deck by the ladder to the new hatch, with a breach open and her self-repair at work on it. Watch the little welder on the wall, then E at the ladder to go out by her back, and E at the round hatch there to come in again. Is 10 s a breach slow enough that you still weld in a fight, and fast enough to be worth 3,600 credits? Its numbers are `[vessels.mender]`.

## New since v0.8, never played by a person

The fighting:

1. `start = "fight"`: a PIKE with the rivet gun, six hunters coming. The left button is the gun, B a torpedo. Then E to get out, C to throw a noise maker, Q and C for TNT, and the left button for the brimstone gun. Is a blast big enough, is the shake too much, and does a torpedo curve too much or too little?
2. `start = "ring"`: at the GRAMPUS's helm with a pack round her. The right button fires the arc ring. Is it plain now what it did?
3. `start = "squid"`: at the helm of the GRAMPUS where the giant squid lives, with a PIKE in her bay and a maw's heart in your pack. V sees her from outside. Let it take her and shock it with the right button; take the PIKE out and shoot at its eyes; then swim out and let it take you. Is it frightening, is there time to see it coming, and does the view swing too hard when it has you?
4. `start = "sharks"`: a diver with a bolt gun and sharks about. Do they circle too long, or not long enough?

The boat and the walking suit:

5. `start = "fishing"`: on the deck of the MARLIN, by the winch. E to work it, the left button for chum, S to let it down, 8 m or more. Then to a gun: the harpoon at the bow, or down the hatch behind the wheelhouse into the ball turret. Three waves come. Are they too easy, and is the look over the gun near enough? Then the same from the helm, alone: the left button is the harpoon, the right one rolls a depth charge off the stern.
6. `start = "giant"`: the same over deep water, with maws' hearts in the stores: the right button at the winch hangs one, let it down 20 m, and the giant squid comes. It grabs her by a side: climb down into the ball and shoot it in the eye. Hands of code win this alone about seven times in eight and always as two.
7. `start = "marlin"`: she lies beside the boat. Swim to her ladder and climb aboard. At night too: what comes shows as foam on the water and a red mark.
8. `start = "walker"`: in the GURNARD on the sea floor by cobalt. Walk, hold Z for the jets and X to brace, or in a leap to drop hard; the left button punches, the right drills. Does it feel heavy and not slow, and is the view over its shoulder right? In `"grampus"` leave the helm and board it in the corner of the bay: it drops out under her, and docks again from her hull with E.

The bases:

9. `start = "extract"`: an extractor at work with a turret by it, and the first wave a few seconds off. Is it a fight, and does it leave you time to do something else? Its numbers are in `[works]`: `first`, `every`, `strength`, `grows`.
10. `start = "rig"`: the drill rig of a base with three sentries. Are the waves too much for one, or too little for two?
11. `start = "tower"`: rooms on rooms, set high. B, then Q and C while the first piece of a new base is in hand. Is the lift by the metre right?
12. `start = "suits"`: in a base with a suit bay, full stores and a thermal suit on. Press E at the footplate, fit three things with the pointer, turn and step off, and go out by the hatch. Does the room feel worth its place, and is three at once the right number?
13. `start = "fitted"`: in the water with a shoulder gun, a booster and a headlamp on, and something coming. Press Shift while you swim. Is the push enough to like and too little to run with? Does the gun help, or does it take the fight from you?

The sea:

14. `start = "lantern"`: on the boat in the lagoon of the second reef. Dive off her for the lantern coral, walk the isle to the keeper's hut under the lighthouse, and swim out by the Keyhole. Is it as cozy as the first reef, and different enough from it? See it at night too.
15. `start = "boat"`: sail east through the gap in the islands, about 45 seconds. After nine minutes orbit speaks of the light there. Is that early enough, and do you find the way by the light alone? In a PIKE, the barges north of the second reef and the galleries behind the drop have copper, cobalt and jade: is it worth the way?
16. `start = "shore"`: the boat by the land at the edge of the map. Drive along it. Do the trees come up too plainly as you near them, and are the mountains too many?
17. `start = "deck night"`: turn west for the moon. Then `"dive night"`: is it dark enough to want a lamp, and still water? Then `"deep"`: is the dark still tense now that it is blue? The numbers are `[water.moon]`; `sparks` there turns the lights behind a swimmer down or off.
18. A new game to the GRAMPUS: does the base on the way to her feel like a reason, or an errand?

## New since v0.6, never played by a person

1. `start = "deck"`: E at the chart table, to the left as you come into the wheelhouse. Set a pin with the left button, take it off with the same, choose the sign of the next pin with the right one, then dive and find the pin by its sign. Is the pointer's speed right, and can you read the names over the reef's pale water? In the wheelhouse you now see by your own eyes: is the way the view comes in after you at the door too quick?
2. `start = "afloat"`: a PIKE on the water. Dive with a look down or X, come up, and drive her at the boat. Is the hop of the view through the surface all right, and is the look down that takes her under, 23 degrees, neither too little nor too much? Drive her low among the rocks too: does the view come nearer too often where one is behind her?
3. `start = "davit"`: a PIKE hangs from the boat's new crane. Board her from the deck with E, be let down, drive round and come back under the crane, where the mark says DOCK, and press E. Is she let down too slowly, and does the longer boat still turn as you like?

## New in v0.5, never played by a person

1. `start = "jetski"`: ride her, hook her to the crane on the boat's port side with E, ride off again. Is her engine loud enough?
2. `start = "dive"`: swim up the sand island and walk over it. Look for turtles, crabs and garnet on the way.
3. `start = "dusk"`: the gardens and the jade round the cobalt. The whale shark passes there, seven minutes a round.
4. `start = "shop"`: the icons, the pointer's speed, `[supply] cursor`, and the REQUESTS tab of the contracts.
5. How far one sees: `murk_full_shallow` and `murk_full_deep` in `[water]`. More creatures are awake for it, so watch whether the sea got harder.

## What only you can check

- **Speed.** F3 on the reef, in `cargo play` and in the shipped player. A frame has 16.7 ms. The graphics card draws the scenes (the engine's A192), 2 to 3 ms at 1920x1080 on the owner's, and F3 says `gpu` and the size. Where it says `cpu`, the processor draws them: the cloud machine, with no graphics card, showed 17 to 22 in the window and 32 to 42 frames a second. There v0.8 and this version take as long as one another at 14 of 16 places; the kelp forest takes a third more, 13 ms for 10, and so does the boat seen from above, and by the coast at night it is 22. F4 goes between the two. If it is over, `shadow_steps = 0` in `[water]` takes about a quarter off.
- **Two machines.** Host a match, have a friend join from their own computer, and look at `again` and `waited` on F3. Four players on one machine stayed in step over iroh; two machines have never tried.
- **A shared world.** Sign in, make one, leave, and come back the next day. The sign-in and the hub were never reached from here.
- **The sounds.** All 54 were made without being heard. No creature has a call: those are recordings to pick with `sound_pick.py`.
- **The browser.** GitHub builds the page on a push that changes the build, and it was never opened. `ship-ubuntu-latest-web` on the newest run of the Actions tab is that page, and the Windows and Mac zips are beside it. To build it here, install `wasm-bindgen-cli` and run `cargo ship web`, then `cargo ship serve`.
- **Whether it is fun, and fair.** Hands of code reach the GRAMPUS in 41 to 42 minutes alone, 27 to 31 as two and 20 to 25 as four, since they buy their first boat; the model says about two hours for people. They go out cold up to four times on the way, a crew of four up to seven, to sharks and lancers on the wall and the kelp's deep side. The numbers of the sharks are `[life.shark_ways]`.

## Numbers to turn

All of them are guesses, in `tuning.toml`: `[supply.drop]` for the pods, `[life]` and a table a creature, `[diver]` for the swim, `[boat]` for how she turns, `[vessels]` and `[base]`. Prices are in `src/supply/goods.rs`, contracts in `src/supply/contracts.rs`.
