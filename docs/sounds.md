# The sounds

Every sound of `assets/sounds.toml`, where it belongs, and how a voice is
moved. An event's sound is named by `Game::sound` and heard from where it
happened; a voice's is named by `Game::voices` on every frame it goes on. No
person has heard them yet, and a creature has no call: a call is a recording,
and the engine's library of them is on the owner's machine.

## Events

| Sound | When |
|---|---|
| `fire`, `dry`, `blast` | a torpedo leaves, none is left, it bursts |
| `find` | a box of the earlier crew is opened |
| `mined`, `gather`, `banked` | a shard is cut loose, a thing is picked up, goods go into the stores |
| `alerted`, `bitten`, `killed` | a creature heard that, a hull is bitten, a creature is done for |
| `lost`, `breach`, `weld`, `creak` | a hull gives way, is holed, is mended; deep water leans on it, now and then past nine tenths of what it bears |
| `ping`, `arc`, `decoy` | the sonar, the arc ring, a decoy |
| `clamp`, `unclamp`, `board` | a vessel goes into a berth or the cradle, leaves it; a hatch is climbed through |
| `horn` | the boat's horn: a friend has come aboard |
| `order`, `drop_seen`, `splash`, `pod_open`, `send_up` | supplies: ordered, seen in the sky, down, opened; goods sent up |
| `contract`, `tier`, `made`, `wear`, `use` | a contract met, a tier opened, a thing made, put on, used up |
| `page_open`, `page_tick`, `page_deny` | the terminal's pages: up or away, the mark moves, not now |
| `knife`, `bolt`, `lance`, `spear`, `struck` | a diver's weapons, and one of them going home |
| `hurt`, `air_low` | a diver is bitten; a quarter of the air is left, and again each ten seconds under an eighth |
| `wake` | a diver out cold is awake again, in a berth or by a friend |
| `splash_in`, `surface`, `step` | a diver goes in, comes up, sets a boot on a deck |
| `scanned` | the scanner has it |
| `place`, `remove`, `power_down`, `power_up` | a base's part set down or taken away; its power goes and comes back |

## Voices

Levels are times the sound's own, which is already set for one that goes on.

| Voice | While | Level and pitch |
|---|---|---|
| `boat_engine` | the TENDER is under way or idling | 0.4 to 1, 0.7 to 1.4 with her speed |
| `sub_motor` | the PIKE is driven | 0.3 to 1, 0.7 to 1.6 with her speed |
| `great_motor` | the GRAMPUS is under way | 0.4 to 1, 0.8 to 1.25 with her speed |
| `cutter` | a laser is on | 1; pitch 1.1 while it cuts |
| `glider`, `flare` | a diver holds one that runs | 1 |
| `breath` | the player's own diver is under water | 1; pitch 1.2 when air is low |
| `bubbles` | a pod sinks, a hull leaks, a vent is near | by its place |
| `waves` | the ear is in the air | 1, falling to 0 in the first 10 units down |
| `shallows`, `deep` | the ear is under water | crossed by depth: `shallows` whole to 60 down and gone by 200, `deep` whole from 260 |
| `vents` | near the vents | by its place |
| `base_hum` | in a base or aboard the GRAMPUS, with power | 1 |
| `flooding` | water comes into the room, or next to it | by how fast |
| `alarm` | a hull is holed, or too deep | 0.8 |
