# Feature roadmap

Open Strike has local team deathmatch, a dedicated match server, and a hub for accounts and friends. This is the inventory of that code, and the baseline parity targets for a competitive 5v5 tactical shooter: bomb-defusal and hostage rounds, an economy and a buy phase, wingman, casual, deathmatch, arms-race progression, competitive match rules, a full weapon and equipment roster, utility grenades, a standard map pool, and spectating.

Statuses come from `src/`, `crates/strike-hub`, `assets/` manifests, `tools/README.md`, and `ASSET_LICENSES.md`. `done` means the behavior runs in the simulation or the shipping UI. `partial` means part of it is implemented. `todo` means it is absent from the code that was read. `unverified` means the code is present and this pass did not prove the behavior. Nothing here was playtested; a row that needs a running match says so.

## Game modes

| Feature | Status | Notes |
| --- | --- | --- |
| Team deathmatch | done | Default mode. Local play is 3v3: one human and five bots. Team kills, a clock, and a score limit end the match. Players respawn. |
| Free-for-all deathmatch | partial | `GameMode::Deathmatch` treats every other actor as hostile and the winner is the player with the most kills. The online Play buttons can start it. The local Play button always starts team deathmatch. |
| Practice range | partial | `GameMode::Freemode` spawns one player, does not end on score, and builds a grid of shootable targets. Diagnostics enter it on the warehouse map. It is not in the Play menu. |
| Bomb defusal rounds | todo | No live round, plant, or site volume. The bomb is an inventory model. |
| Hostage rescue rounds | todo | No hostage entity, escort, or rescue zone. |
| Wingman (2v2) | todo | No two-a-side ruleset or single-site map mode. |
| Casual | todo | No shorter round-based team mode with the bomb rules and a larger team. |
| Arms-race progression | todo | Kills do not advance a weapon ladder. |
| Competitive match | todo | No halves, side swap, overtime, tactical pause, or surrender. |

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
| Round win, freeze time, side swap | todo | The match is one continuous life-and-respawn session. |
| Pistol round and save rounds | todo | The spawn gun is the first filled rifle slot, then a mid-tier gun, then a pistol. |
| Team-mode win reported to the hub | partial | On match end the server stores kills, deaths, and a win. The win flag is "this player has the most kills", including in team deathmatch. The menu does not show the stored stats. |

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
| Online loadout | todo | `strike-server` spawns the attacker standard rifle and the default knife for every human and bot. |

## Equipment and grenades

`assets/config/equipment.json` lists ten items. Inventory and the loadout screen show their cards. `tools/README.md` states that grenade, taser, and bomb or defuse gameplay are not implemented. Armor on the combatant is unrelated to the vest cards.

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
| Bomb | partial | Attacker-only card. No pickup, plant, beep, or explosion. |

## Maps

| Feature | Status | Notes |
| --- | --- | --- |
| Dust 2 | partial | In `MapId::PLAYABLE`. Team spawns, callouts (including both sites), a navigation graph, and collision. Loading builds a walkable graph. No plant volumes. |
| Mirage | partial | Same playable set: team spawns, callouts, navigation points, collision. No plant volumes. |
| Bot routes on Mirage | unverified | The map file has spawns, callouts, and navigation points, and load time builds a collision-checked graph for any map that has them. This pass did not run bots on Mirage, so coverage of the graph is unread. |
| Warehouse practice map | partial | One spawn, no callouts. Used by the freemode diagnostic. Not offered in Play. |
| Menu backdrop | done | A cropped site scene for the menu. It is not a match map. |
| Bomb sites as objectives | todo | Site names exist as callouts on the two playable maps. They do not accept a plant. |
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
| Match find and join | partial | Find joins any open server of that mode, or the hub spawns one. The requested map is used only when spawning. An existing server of the same mode is joined even when its map differs. |
| Join tickets | done | Short-lived single-use ticket checked by the match server. |
| Team fill | done | A joining player is placed on the smaller side. |
| Bots | done | Easy, Normal, and Hard change aim and burst length. Local team deathmatch uses five bots. The server defaults to 6 bots and 12 human seats. Bots path on the navigation graph, reload, and respawn through the same systems as players. |
| Dedicated server snapshots | done | UDP, fixed tick, welcome, snapshots, kill and shot events, disconnect on silence. |
| Movement authority | partial | The client sends position, velocity, and buttons. The server applies that position when it is finite, the respawn generation matches, and the position length is under 5000. Speed is clamped to 60. |
| Prediction and lag compensation | todo | Remote actors are eased toward the snapshot. The local body is not reconciled. Shots are not rewound. |
| Career stats in the menu | todo | The hub stores kills, deaths, matches, and wins from the match report. The client never reads them. |
| Party queue | todo | No lobby, ready check, or invite beyond friends-join. |
| Skill rating | todo | No rating, rank, or placement matches. |
| Map vote and region | todo | No veto and no region field on a server. |
| 5v5 competitive queue | todo | Default online rooms are deathmatch or team deathmatch, up to 12 players, with bots filling space. |
| Abandon penalty | todo | Leaving does not change the stored record beyond whatever kills were already reported at match end. |

## Spectating and replay

| Feature | Status | Notes |
| --- | --- | --- |
| Death view | todo | A dead local player sees a respawn countdown. The camera stays on that body. |
| Follow spectate and free camera | todo | Observer cameras exist only as asset-inspection diagnostics. |
| Caster overview | todo | No X-ray, no directed camera, no roster overlay for a non-player. |
| Demo record and playback | todo | Snapshot events let a client catch up on recent kills and shots. They are not written to a demo file. |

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
| Movement and fire checks | todo | The server trusts the client's position inside the coarse limits above. Rate of fire is simulated on the server from the buttons it is given, on the rifle it spawned. |
| Kick, map change, and live pause | todo | The process exits about 12 seconds after the match ends. There is no in-game kick or map change. |
| Vote kick and vote map | todo | Not present. |

## Content licensing

| Feature | Status | Notes |
| --- | --- | --- |
| Original code, docs, and generated audio | done | MIT. The generator, parameters, and checksums are in the audio tree. |
| Original knife geometry and headshot glyph | done | Authored in the knife exporter. MIT. |
| Third-party maps, characters, and gun meshes | partial | Credits are in the README and `ASSET_LICENSES.md`. That file says provenance is not clearance to publish, and that an attribution on a model page does not prove the uploader owned the underlying content. |
| Equipment meshes | partial | Ten sources with CC BY 4.0 metadata and checksums in `assets/config/equipment.json`. Derived previews keep those terms. They are still menu art. |
| Private recordings | done | Local and private packs are gitignored. The audio docs say they must not be added to a public build without permission. |

## Roadmap

Each item is one issue. Order inside a phase is the suggested order, because later items sit on earlier ones.

### Now

1. Carry a primary and a secondary in the match, with a slot key for the secondary. Keep melee on 3.
2. Make `strike-server` arm humans with the loadout gun and knife the client already sends for local play.
3. Make match find require the requested map, and spawn a server when none is open on that map.
4. Add free-for-all deathmatch to the local Play controls. The mode already exists.
5. Record a team win from the team score in team modes. Keep most-kills for free-for-all.
6. Add a scoreboard toggle with name, kills, deaths, and ping.
7. Drive the HUD reload bar from the active gun's reload time.
8. Split quiet walk from sprint, and apply standing, crouch, and airborne spread on the existing hitscan.
9. Fire the three shotguns as a pellet pattern.
10. Add scope zoom for the two scoped rifles and the four sniper-class guns.

### Next

11. Add a round state machine: freeze, live, end. No respawn during the live phase.
12. Add a cash balance: start money, kill reward, round win, round loss. Show it on the HUD.
13. Open a buy window during freeze that spends cash, including vest and helmet. Helmet changes the headshot multiplier. The vest meshes stay cosmetic.
14. Mark plant volumes on Dust 2 and Mirage where the site callouts already are.
15. Add bomb pickup, plant, timer, defuse, and explosion, and end the round from that.
16. Add wingman: two per side, one site, short rounds, on one of the two current maps with the other site closed.
17. Add a casual ruleset on the same bomb rules with a larger team and a shorter match.
18. Give deathmatch a gun rotation on respawn once it is a local mode.

### Later

19. Add competitive rules on the bomb round: first to a round target, halftime side swap, overtime, a tactical pause, and surrender.
20. Add a warmup and a side-pick before a competitive match.
21. Add hostage rescue: hostage entities, pickup, a rescue zone, and a round win.
22. Add arms race: a fixed weapon ladder, advance on a kill, demote on a melee kill.
23. Throw the five grenades: blind, smoke volume, explosive damage, fire patch, decoy sound.
24. Add the taser and a faster defuse when the kit is carried.
25. Add a party and a 5v5 queue on the hub.
26. Update a skill rating from the match report, and show the stored record on Home.
27. Add a map vote before the server is spawned.
28. Simulate movement on the server and lag-compensate shots. Stop copying raw client positions.
29. Add a follow spectate camera and write a demo file from the snapshot stream.
30. Add radio commands on the existing audio path.
31. Add three more layouts with cleared licenses: a hostage interior, a vertical site, and a two-floor industrial site.
32. Add the missing short defender shotgun once a mesh with a known license exists.
33. Add per-weapon recoil patterns and penetration on the hitscan query.
34. Add surface footsteps, round stingers, and bomb tones with the procedural generator.
35. Add key rebinding, window mode, and crosshair settings.
36. Add in-game admin actions that call the existing hub ban routes, plus kick and map change.
37. Finish the license review in `ASSET_LICENSES.md` before a public build of the competitive modes.

## Open questions

- Should the pre-match buy slots stay as favorites inside the in-round buy menu, or should that screen go away once cash exists?
- Should the first bomb mode plant on Dust 2 and Mirage, or should it wait for an original layout with cleared licenses?
- Where should round length, start money, and rewards live so they can be tuned without rewriting the mode?
- Is wingman worth doing before 5v5 fill, given today's servers are 12-seat deathmatch rooms?
- The fast compact pistol fires a single fast ray. Does parity need a real burst or auto mode on that slot?
- Should public demos stay on generated audio until a recording has redistribution rights? The audio docs already say that. Confirm it still holds for competitive modes.
- Should server-side movement land before any ranked queue, with casual rooms staying client-reported until then?
