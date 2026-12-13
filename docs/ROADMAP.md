# Feature roadmap

Open Strike supports local bot matches, casual online deathmatch and ranked 5v5 Competitive. The hub manages accounts, friends, matchmaking and ratings.

Statuses come from `src/`, `crates/strike-hub`, `assets/` manifests, `tools/README.md`, and `ASSET_LICENSES.md`. `done` means the behavior runs in the simulation or the shipping UI. `partial` means part of it is implemented. `todo` means it is absent from the code that was read. `unverified` means the code is present and this pass did not prove the behavior.

## Implemented game modes

See [Matches](../README.md#matches) for the complete mode list. Online Team Deathmatch and Free for All are casual. Ranked is exclusively 5v5 Competitive with human players.

| Feature | Status | Notes |
| --- | --- | --- |
| Bomb defusal rounds | done | Ranked attackers carry and plant at either site. Defenders can defuse. No mid-round respawns. |
| Local modes | done | Bot games include Rescue, Wingman, Casual, Arms Race, Defusal and Competitive practice alongside both deathmatch modes. |
| Competitive match | partial | Sides change after six rounds. A two-round lead is required to win. Tactical pauses and surrender are local only. |

## Round rules and economy

| Feature | Status | Notes |
| --- | --- | --- |
| Attacker and defender sides | done | Teams, skins, and team spawn filters exist. The loadout screen edits a per-side buy list. |
| Kills, deaths, and headshot flag | done | Head, torso, and legs use multipliers 2.5, 1.0, and 0.75 on one shared hitbox. |
| Match clock and score limit | done | Local defaults are 10 minutes and 50 points. The dedicated server defaults to 10 minutes and 40. Free-for-all ends on the top individual kill count; team deathmatch ends when either team's kill total hits the limit. |
| Respawn | done | Default delay is 3 seconds. The next spawn is a free team spawn that is not inside geometry or another actor. |
| Spawn protection | done | Two seconds after spawn. Firing or swinging clears it. |
| Friendly fire in team modes | done | Team modes do not damage teammates. Free-for-all does. |
| Armor | partial | Every spawn sets armor to 100. A hit moves 25% of its damage into armor until armor is empty. The vest and helmet cards do not change this. There is no helmet headshot rule. |
| Cash and a buy phase | todo | There is no money, reward, loss bonus, or timed buy. The loadout screen is a menu of slots, read once at spawn. |
| Round win, freeze time, side swap | partial | Competitive has a four-second break between rounds, a halftime switch and overtime. There is no buy phase. |
| Pistol round and save rounds | todo | The spawn gun is the first filled rifle slot, then a mid-tier gun, then a pistol. |
| Team-mode win reported to the hub | done | The server reports the winning team or a ranked forfeit. Free for All uses the individual result. |

## Weapons

Every gun id has magazine size, reserve, fire interval, reload time, damage, range, and a small pitch kick on the local shooter. Firing is one hitscan ray. There is no spread, recoil pattern, penetration, burst grouping, pellet count, or scope. Animated first person exists for the attacker standard rifle and for three melee meshes (default knife, reference knife, curved blade). Other guns parent their world mesh on the view with a static transform. The dedicated server arms joining players with that standard rifle and the default knife, ignoring the client's loadout. Local matches do use the loadout's spawn gun. A match carries one gun and one melee weapon. Slot keys are 1 (gun), 3 (melee), and F (previous). There is no secondary slot.

| Feature | Status | Notes |
| --- | --- | --- |
| Pistols (10 slots) | partial | Attacker starting pistol, suppressed defender pistol, defender service pistol, paired pistols, compact pistol, attacker machine pistol, defender high-capacity pistol, fast compact pistol, heavy pistol, revolver. Side limits and buy slots exist. All share the single-ray fire path. |
| Submachine guns (7 slots) | partial | Attacker compact, defender compact, personal-defense weapon, integrally suppressed, heavier compact, bullpup high-capacity, helical-magazine. Same fire path as pistols. |
| Shotguns (3 slots) | partial | Pump, semi-auto, and sawed-off. Each shot is still one ray, with shorter range and higher damage. A short defender shotgun slot is not in the catalog. `ASSET_LICENSES.md` records that one shotgun mesh was left out because no approved source was found. |
| Machine guns (2 slots) | partial | Light support gun and heavy support gun. Large magazines and long reloads. Same single-ray fire path. |
| Rifles (7 slots) | partial | Attacker budget, defender budget, attacker standard, defender standard, defender suppressed, attacker scoped, defender scoped. The attacker standard rifle is the only gun with an animated first-person reload and fire. The scoped rifles do not zoom. |
| Sniper-class guns (4 slots) | partial | Light bolt-action, heavy bolt-action, attacker semi-auto, defender semi-auto. Longer range and a slower interval. No scope, no unscoping penalty, no bolt cycle separate from the fire interval. |
| Melee (7 ids) | partial | Default knife, two recolors, an attacker finish, a defender finish, a reference blade, and a curved blade. Swing damage, range, and timing are one shared profile. Animated first person covers the default knife, the reference blade, and the curved blade. |
| Distinct fire modes | todo | No burst, no automatic-versus-semi switch, no shotgun pattern, no scope zoom, no silenced tracer. |
| Movement accuracy | todo | Shift sprints (6.2 m/s). Walk is 4.5 m/s, crouch is 2.3 m/s, jump speed is 6.0. Accuracy does not change with speed, crouch, or airtime. There is no quiet walk. |
| Carried primary and secondary | todo | The buy screen has five slots per category per side. Spawn reads one gun from that list. |
| Online loadout | todo | `open-strike-server` spawns the attacker standard rifle and the default knife for every human and bot. |

## Gun checklist

33 guns. That is every non-knife `WeaponId::key()` from `WeaponId::guns()` in `src/game/config.rs`. Each key's world mesh is the committed path from `world_path()`: `ak47` is `assets/generated/ak_world.glb`, and the other guns are `assets/generated/weapons/{key}.glb`. `assets/config/equipment.json` lists grenades and equipment, not guns. When a gun is added, add a row for its `WeaponId::key()` and set the boxes from `stats()`, `world_path()`, `has_viewmodel()`, the loadout weapon list, and the id `open-strike-server` passes to `spawn_actor`.

`[x]` is present and `[ ]` is absent. The viewmodel box is `[x]` only for an animated first-person rig. Every other gun still parents its world mesh on the camera, with no fire or reload animation. Every gun can be placed in a buy slot. "Default" in the notes means it is one of the five prefilled slots for that side.

| Id | Role | Stats | World mesh | First-person animation | Buy slot | Server spawn | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `glock18` | Pistol, attacker starting | [x] | [x] | [ ] | [x] | [ ] | Default attacker pistol slot. |
| `usps` | Pistol, suppressed defender | [x] | [x] | [ ] | [x] | [ ] | Default defender pistol slot. |
| `p2000` | Pistol, defender service | [x] | [x] | [ ] | [x] | [ ] | Selectable. Not in the default five. |
| `dual_berettas` | Pistol, paired | [x] | [x] | [ ] | [x] | [ ] | Default pistol slot on both sides. |
| `p250` | Pistol, compact | [x] | [x] | [ ] | [x] | [ ] | Default pistol slot on both sides. |
| `tec9` | Pistol, attacker machine pistol | [x] | [x] | [ ] | [x] | [ ] | Default attacker pistol slot. |
| `fiveseven` | Pistol, defender high-capacity | [x] | [x] | [ ] | [x] | [ ] | Default defender pistol slot. |
| `cz75` | Pistol, fast compact | [x] | [x] | [ ] | [x] | [ ] | Selectable. Not in the default five. Single fast ray, no burst group. |
| `deagle` | Pistol, heavy | [x] | [x] | [ ] | [x] | [ ] | Default pistol slot on both sides. |
| `r8` | Pistol, revolver | [x] | [x] | [ ] | [x] | [ ] | Selectable. Not in the default five. |
| `mac10` | Submachine gun, attacker compact | [x] | [x] | [ ] | [x] | [ ] | Default attacker mid-tier slot. |
| `mp9` | Submachine gun, defender compact | [x] | [x] | [ ] | [x] | [ ] | Default defender mid-tier slot. |
| `mp7` | Submachine gun, personal-defense | [x] | [x] | [ ] | [x] | [ ] | Default mid-tier slot on both sides. |
| `mp5sd` | Submachine gun, integrally suppressed | [x] | [x] | [ ] | [x] | [ ] | Selectable. Not in the default five. |
| `ump45` | Submachine gun, heavier compact | [x] | [x] | [ ] | [x] | [ ] | Default mid-tier slot on both sides. |
| `p90` | Submachine gun, bullpup high-capacity | [x] | [x] | [ ] | [x] | [ ] | Default mid-tier slot on both sides. |
| `bizon` | Submachine gun, helical magazine | [x] | [x] | [ ] | [x] | [ ] | Selectable. Not in the default five. |
| `nova` | Shotgun, pump | [x] | [x] | [ ] | [x] | [ ] | Selectable. Not in the default five. One ray, not a pellet pattern. |
| `xm1014` | Shotgun, semi-auto | [x] | [x] | [ ] | [x] | [ ] | Default mid-tier slot on both sides. One ray, not a pellet pattern. |
| `sawedoff` | Shotgun, sawed-off | [x] | [x] | [ ] | [x] | [ ] | Selectable. Not in the default five. One ray, not a pellet pattern. |
| `m249` | Machine gun, light support | [x] | [x] | [ ] | [x] | [ ] | Selectable. Not in the default five. |
| `negev` | Machine gun, heavy support | [x] | [x] | [ ] | [x] | [ ] | Selectable. Not in the default five. |
| `galil` | Rifle, attacker budget | [x] | [x] | [ ] | [x] | [ ] | Default attacker rifle slot. |
| `famas` | Rifle, defender budget | [x] | [x] | [ ] | [x] | [ ] | Default defender rifle slot. |
| `ak47` | Rifle, attacker standard | [x] | [x] | [x] | [x] | [x] | Animated first-person fire and reload. The only gun the dedicated server spawns, for humans and bots. Default attacker rifle slot. |
| `m4a4` | Rifle, defender standard | [x] | [x] | [ ] | [x] | [ ] | Default defender rifle slot. |
| `m4a1s` | Rifle, defender suppressed | [x] | [x] | [ ] | [x] | [ ] | Default defender rifle slot. |
| `sg553` | Rifle, attacker scoped | [x] | [x] | [ ] | [x] | [ ] | Default attacker rifle slot. No zoom. |
| `aug` | Rifle, defender scoped | [x] | [x] | [ ] | [x] | [ ] | Selectable. Not in the default five. No zoom. |
| `ssg08` | Sniper rifle, light bolt-action | [x] | [x] | [ ] | [x] | [ ] | Default rifle slot on both sides. No scope. |
| `awp` | Sniper rifle, heavy bolt-action | [x] | [x] | [ ] | [x] | [ ] | Default rifle slot on both sides. No scope. |
| `g3sg1` | Sniper rifle, attacker semi-auto | [x] | [x] | [ ] | [x] | [ ] | Selectable. Not in the default five. No scope. |
| `scar20` | Sniper rifle, defender semi-auto | [x] | [x] | [ ] | [x] | [ ] | Selectable. Not in the default five. No scope. |

Missing for a full roster: one short defender shotgun. The other generic slots in that roster are the 33 ids above.

## Equipment and grenades

`assets/config/equipment.json` lists ten items. Inventory and the loadout screen show their cards. Armor on the combatant is unrelated to the vest cards.

| Feature | Status | Notes |
| --- | --- | --- |
| Blind grenade | partial | Mesh and card only. No throw, fuse, or blind. |
| Smoke grenade | partial | Mesh and card only. No smoke volume. |
| Explosive grenade | partial | Mesh and card only. No blast. |
| Fire grenade | partial | One card for both sides. No fire patch, and no separate thrown bottle for attackers. |
| Decoy grenade | partial | Mesh and card only. No noise. |
| Vest | partial | Inventory card. The loadout marks it invisible on the character. Combat armor is the flat pool above. |
| Vest and helmet | partial | Composed preview mesh. Headshots ignore it. |
| Close-range taser | partial | Inventory card. No charge or one-shot kill. |
| Defuse kit | partial | Defender-only card. Nothing to defuse. |
| Bomb | partial | Ranked Competitive supports carrying, recovery, planting, defusing and timer expiry. Local bots still use zone capture. |

## Maps

| Feature | Status | Notes |
| --- | --- | --- |
| Dust 2 | partial | In `MapId::PLAYABLE`. Team spawns, callouts (including both sites), a navigation graph, and collision. Loading builds a walkable graph. |
| Mirage | partial | Same playable set: team spawns, callouts, navigation points, collision. |
| Bot routes on Mirage | unverified | The map file has spawns, callouts, and navigation points, and load time builds a collision-checked graph for any map that has them. This pass did not run bots on Mirage, so coverage of the graph is unread. |
| Warehouse practice map | partial | One spawn, no callouts. Used by the freemode diagnostic. Not offered in Play. |
| Menu backdrop | done | A cropped site scene for the menu. It is not a match map. |
| Bomb sites as objectives | done | Ranked rounds use map navigation objectives as plant sites. |
| Hostage interiors | todo | No office-scale or apartment hostage layout. |
| Further competitive layouts | todo | No vertical site, two-floor industrial site, yard, or ruins layout. |
| Wingman layouts | todo | No short single-site map. |
| Catalog gun framing in a live match | unverified | Every gun is parented to the first-person camera. Animated rigs are limited to the attacker standard rifle and three melee meshes. Other guns use the world mesh and a static transform. Scale and clipping were not checked in a running match. |

## Multiplayer and matchmaking

| Feature | Status | Notes |
| --- | --- | --- |
| Accounts | done | Username, email, argon2 password hash. Login accepts username or email. First account on an empty hub is the administrator. |
| Sessions | done | Bearer token, 30-day expiry, logout. |
| Friends and presence | done | Search, request, accept, decline, remove. Presence refreshes while the menu is open. The sidebar can join a friend's match. |
| Match find and join | done | Casual looks for an open server on the selected map. Ranked reserves a dedicated server for a matched group of humans. |
| Join tickets | done | Short-lived single-use ticket checked by the match server. |
| Team fill | done | Casual fills the smaller side. Ranked Competitive balances two teams of five by average Elo. |
| Bots | done | Easy, Normal, and Hard change aim and burst length. Local team deathmatch uses five bots. The server defaults to 6 bots and 12 human seats. Bots path on the navigation graph, reload, and respawn through the same systems as players. |
| Dedicated server snapshots | done | Hub games use QUIC with independent snapshot streams and input datagrams. |
| Movement authority | done | The server simulates movement and collisions from bounded inputs for the current life. Stale inputs expire after 250 ms. |
| Prediction and lag compensation | partial | The client corrects predicted movement from acknowledged snapshots and interpolates remote actors. Shot rewind remains open. |
| Reconnect after disconnect | todo | Fifteen seconds of silence drops the seat, and Leave drops it immediately. The join ticket is single-use, so the same ticket cannot resume that seat. |
| In-match text chat | todo | The match protocol has join, input, ping, and leave. Ping is a load keepalive, not a message. No chat line in the HUD. |
| Voice chat | todo | No capture, channel, or mute. Footstep playback is unrelated. |
| Scoreboard and ping online | partial | Snapshots carry kills and deaths, and the kill strip renders them online. Ping is not measured or shown. There is no full board. |
| Server browser and manual connect | partial | `GET /v1/servers` lists live servers. The client never shows that list. Connect uses the host and port from find or from a friend's presence. There is no address field. |
| Player report and mute | todo | No report route and no per-player mute. A ban is an admin action on the hub. |
| Region and ping-based match find | todo | Find sends a mode and map. Servers have no region. The client does not measure ping before it joins. |
| Matchmaking cooldown | todo | Find can be sent again as soon as the last request finishes. No queue penalty. |
| Server-side hit validation and rewind | partial | The server uses its own simulation. There is no rewind to the earlier tick. |
| Tick rate and bandwidth limits | partial | Simulation and snapshots run at 64 Hz. Snapshots are capped at 60,000 bytes. There is no per-client byte budget. |
| Career stats in the menu | todo | The hub stores kills, deaths, matches, and wins from the match report. The client never reads them. |
| Party queue | todo | No lobby, ready check, or invite beyond friends-join. |
| Skill rating | done | Only ranked Competitive results count toward Elo. The developer overlay shows the stored value. |
| Map vote | partial | Ranked counts map preferences from queued players. No veto. |
| 5v5 competitive queue | done | Ranked requires ten humans and a dedicated server. Both deathmatch modes are casual. |
| Abandon penalty | partial | A ranked leaver forfeits after play starts. Teammates keep their ratings. There is no matchmaking cooldown. |

## Spectating and replay

| Feature | Status | Notes |
| --- | --- | --- |
| Death view | todo | A dead local player sees a respawn countdown. The camera stays on that body. |
| Follow spectate and free camera | todo | Observer cameras exist only as asset-inspection diagnostics. |
| Caster overview | todo | No X-ray, no directed camera, no roster overlay for a non-player. |
| Demo record and playback | todo | Snapshot events let a client catch up on recent kills and shots. They are not written to a demo file. |
| Browser spectate on the hub | todo | A server-side spectator camera is rendered and streamed as video (for example WebRTC) on the hub site. Viewers need no install or game download. Players still use the game client. Brand and discovery. Prerequisites: server-authoritative state, a headless spectator render and encoder, a hub web frontend, and TLS on the hub. |

## UI and UX

| Feature | Status | Notes |
| --- | --- | --- |
| Menu | done | Home, Inventory, Play, Load Out, Settings, and a friends drawer. |
| Inventory and loadout | done | Guns by category, per-side buy slots, knife choice, and the fixed equipment list. Equipment rows are labeled as presets. |
| Match HUD | done | Health, armor, magazine, reserve, match clock, team score, alive counts, callout name, mode label, crosshair. |
| Radar | partial | Local rotating map of the walkable graph and living teammates. Enemies and objective sites are not drawn. |
| Kill feed | done | Killer, victim, weapon, team colors, headshot mark. |
| Scoreboard | partial | A strip of kill counts is always on screen during a scored match. Deaths, assists, money, and ping are not listed. There is no key to open a full board. |
| Weapon slots | partial | The HUD shows the carried gun and the melee weapon and updates the selected name. The reload bar divides by the attacker standard rifle's reload time for every gun. |
| Crosshair | partial | Static shape. It does not follow spread, and settings cannot change it. |
| Pause | done | Resume, return to menu, and a confirmed quit. |
| Settings | partial | Field of view (60–120), master volume, mouse sensitivity, and bot difficulty. No key rebinding, resolution, or window mode. |
| In-round buy menu | todo | Purchases happen in the menu before the match, and only as a spawn-gun choice. |
| Round banners and money | todo | The end screen shows the winner line and the two team totals. There is no cash readout and no round-win banner. |

## Audio

| Feature | Status | Notes |
| --- | --- | --- |
| Generated gameplay cues | done | Procedural fire, draw, magazine, charging handle, impacts, knife, and footsteps. MIT-licensed. They load with a fresh checkout. |
| Per-weapon cue ids | partial | Every gun has fire, draw, and reload ids. The shipped generated catalog only contains the rifle family and the knife. Missing files fall back to those rifle cues. A local pack can override them and is not part of the repository. |
| Positional audio | done | The local player is non-spatial. Other actors use positional playback. |
| Master volume | done | One slider in settings. |
| Footsteps | partial | A walking loop when a local pack provides it, otherwise generated single steps on one surface. Surface-specific footsteps are absent. |
| Grenade, bomb, round, and radio audio | todo | No blind pop, smoke, blast, fire, beep, round stinger, or voice line. |

## Anti-cheat and server admin

| Feature | Status | Notes |
| --- | --- | --- |
| Bans, roles, and audit log | done | Hub routes for account search, role changes, ban and unban, a settings table, and an audit log. The shell command `bootstrap-admin` promotes an account. The game client has no admin screen. |
| Join authentication | done | Match join requires a hub ticket when the server is registered. A server started without a hub accepts the ticket string as a display name. |
| Movement and fire checks | partial | The server owns movement and action timing. Input rate budgets remain open. |
| TLS for the hub | done | Remote clients require HTTPS. Hub tickets supply a match certificate for QUIC. Loopback and isolated proxy backends can use HTTP. |
| Rate limiting on hub auth | todo | Register and login have no attempt counter. Login still hashes a password when the account is missing, so a missing account costs the same as a wrong password. Passwords must be 8 to 128 characters and must not contain the username. |
| Password reset | todo | Email is stored at registration. There is no reset route and no mail send. |
| Email verification | partial | Register requires a string that contains `@` and is at least 5 characters. Nothing confirms the mailbox. |
| Per-match report integrity | partial | Ranked verifies the match process, all ten consumed seats and a consistent team result. The hub trusts the simulation on that server. |
| Server capacity and spawn limits | partial | A match rejects a join at `max_players` (default 12). Find spawns another process when it sees no open server of that mode, starting at UDP 27015 and incrementing, with no cap on how many processes. |
| Kick, map change, and live pause | todo | The process exits about 12 seconds after the match ends. There is no in-game kick or map change. |
| Vote kick and vote map | todo | Not present. |

## Content licensing

| Feature | Status | Notes |
| --- | --- | --- |
| Original code, docs, and generated audio | done | MIT. Parameters and checksums are in `assets/audio/generated/provenance.json`. The WAV files are committed beside it. |
| Original knife geometry and headshot glyph | done | Original geometry and glyph in the committed knife meshes. MIT. |
| Third-party maps, characters, and gun meshes | partial | Credits are in the README and `ASSET_LICENSES.md`. That file says provenance is not clearance to publish, and that an attribution on a model page does not prove the uploader owned the underlying content. |
| Equipment meshes | partial | Ten sources with CC BY 4.0 metadata and checksums in `assets/config/equipment.json`. Derived previews keep those terms. They are still menu art. |
| Private recordings | done | Local and private packs are gitignored. The audio docs say they must not be added to a public build without permission. |

## Roadmap

Each item is one issue. Order inside a phase is the suggested order, because later items sit on earlier ones.

### Now

1. Carry a primary and a secondary in the match, with a slot key for the secondary. Keep melee on 3.
2. Make `open-strike-server` arm humans with the loadout gun and knife the client already sends for local play.
3. Make match find require the requested map, and spawn a server when none is open on that map.
4. Review local and online deathmatch defaults together.
5. Show team wins and individual Free for All wins in the profile.
6. Add a scoreboard toggle with name, kills, deaths, and ping.
7. Drive the HUD reload bar from the active gun's reload time.
8. Split quiet walk from sprint, and apply standing, crouch, and airborne spread on the existing hitscan.
9. Fire the three shotguns as a pellet pattern.
10. Add scope zoom for the two scoped rifles and the four sniper-class guns.

### Next

11. Add a pre-round freeze for buying.
12. Add a cash balance: start money, kill reward, round win, round loss. Show it on the HUD.
13. Open a buy window during freeze that spends cash, including vest and helmet. Helmet changes the headshot multiplier. The vest meshes stay cosmetic.
14. Review site boundaries on all four competitive maps.
15. Teach local bots to use the ranked plant and defuse rules.
16. Review Wingman site selection across the map pool.
17. Add a casual ruleset on the same bomb rules with a larger team and a shorter match.
18. Offer an optional deathmatch rotation on respawn.

### Later

19. Add team votes for ranked tactical pauses and surrender.
20. Add a warmup and a side-pick before a competitive match.
21. Expand local Rescue into an online mode.
22. Add server support for the local Arms Race progression.
23. Throw the five grenades: blind, smoke volume, explosive damage, fire patch, decoy sound.
24. Add the taser and a faster defuse when the kit is carried.

25. Exercise certificate rotation and deployment recovery.
26. Rate-limit hub register and login.
27. Add server-side rewind for latency compensation.
28. Cap how many match processes find will spawn, and keep the per-match seat limit.
29. Confirm the stored email address, and add a password reset.
30. Add parties to the ranked queue.
31. Monitor ranked match quality and tune queue expansion as the player pool grows.
32. Extend map voting with vetoes and let find prefer a region and a lower ping.
33. Let a disconnected player rejoin the same match with a new ticket before the seat is filled.
34. Show the hub server list, and add a manual host and port connect.
35. Add in-match text chat.
36. Add voice chat.
37. Add player report and mute.
38. Add a matchmaking cooldown after repeated find calls.
39. Add a per-client bandwidth budget. The tick is already 64 Hz, and each datagram is capped at 60,000 bytes.
40. Add a follow spectate camera and write a demo file from the snapshot stream.
41. Add radio commands on the existing audio path.
42. Add three more layouts with cleared licenses: a hostage interior, a vertical site, and a two-floor industrial site.
43. Add the missing short defender shotgun once a mesh with a known license exists.
44. Add per-weapon recoil patterns and penetration on the hitscan query.
45. Add surface footsteps, round stingers, and bomb tones as original audio under `assets/audio/generated/`.
46. Add key rebinding, window mode, and crosshair settings.
47. Add in-game admin actions that call the existing hub ban routes, plus kick and map change.
48. Finish the license review in `ASSET_LICENSES.md` before a public build of the competitive modes.
49. Add browser spectating on the hub site: stream a server-side spectator camera of live matches as video (for example WebRTC). Viewers need no install or game download, and players still use the game client. Brand and discovery. Prerequisites: server-authoritative state, a headless spectator render and encoder, a hub web frontend, and TLS on the hub.

## Open questions

- Should the pre-match buy slots stay as favorites inside the in-round buy menu, or should that screen go away once cash exists?
- Where should round length, start money, and rewards live so they can be tuned without rewriting the mode?
- The fast compact pistol fires a single fast ray. Does parity need a real burst or auto mode on that slot?
- Should public demos stay on generated audio until a recording has redistribution rights? The audio docs already say that. Confirm it still holds for competitive modes.
