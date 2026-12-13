# Tools and development

Build instructions, committed assets, audio workflows, and native diagnostics for [Open Strike](../README.md).

Run all commands below from the repository root. Generated art and default audio are included.

## Districts and visual tools

Run `python3 tools/build_districts.py` with NumPy and Pillow installed to regenerate the two original district meshes, embedded materials and map configs. After baking Inferno, run `python3 tools/draw_village.py` for the street guide and `blender --background --factory-startup --python-exit-code 1 --python tools/bake_inferno_probe.py` for the HDR courtyard reflections. Render the picker cards with `blender --background --factory-startup --python tools/render_district_cards.py` (Blender 4.2). On macOS, `swift tools/brand.swift` regenerates the original menu lettering and icons.

Native debug builds include the inspector and capture tools. Press F3 for the performance overlay, or set `CSRS_TELEMETRY=1` to show it from startup. Use `CSRS_DEBUG=1` for the scene controls. Release builds require explicit `--features dev-tools` for these overrides. The independent web performance probe remains available to the browser client.

For a local preview set `CSRS_AUTOSTART=1`, `CSRS_MAP=inferno`, `mirage`, `dust2` or `solstice`, and `CSRS_MODE=tdm`, `dm`, `arms`, `defusal`, `rescue`, `wingman`, `casual` or `competitive`. Set `CSRS_MAP=warehouse` for practice. The old `cinder` argument resolves to `inferno`. The original network map number (3) is unchanged.

`tools/village_plan.py` supplies the walkable streets, spawns and named positions. `tools/inferno.py` adds buildings, signs, the hen mesh and the four-note chime. `tools/district_materials.py` generates tiling color and normal maps. Keep the first two navigation entries in B (Fountain), A (Piazza) order for the round and radar systems. Keep the café board aligned with the interaction plane in `src/game/level/village.rs`. With Inferno running locally, set `CSRS_OBSERVER=fountain`, `market`, `cafe`, `apartments`, `banana`, `water` or `arcade` for fixed views. Add `CSRS_HIDE_HUD=1` to hide the HUD and objective markers for scenery captures.

### Mirage

Run `python3 tools/mirage_details.py` from the repo root with NumPy and Pillow. This generates the shopfronts, lanterns, textiles and planters in `assets/maps/de_mirage/details.glb`. The decorations share the map's origin. The menu rotates them around A Site to match the existing preview. Only the original map supplies collision. Run `blender --background --factory-startup --python-exit-code 1 --python tools/bake_inferno_probe.py -- mirage` after changing the scene to refresh the sky and reflection maps.

For native captures set `CSRS_MAP=mirage CSRS_AUTOSTART=1 CSRS_HIDE_HUD=1` and choose `CSRS_OBSERVER=mirage-a`, `mirage-b`, `mirage-mid`, `mirage-souk`, `mirage-court` or `mirage-east`. The card view uses `CSRS_OBSERVER=mirage-card CSRS_WIDTH=360 CSRS_HEIGHT=640`. Save the capture as `assets/generated/menu/mirage-card.png` and refresh `card_bytes` in `assets/generated/menu/mirage-manifest.json`. Navigation entries 0 and 1 correspond to A and B. The config maps these to B then A for objectives.

### Animation review

For local pose inspection, add `CSRS_PREVIEW_GUN=dual_berettas` or another catalog key to a practice launch. Use `CSRS_OBSERVER=side` or `front` for third-person views. This option has no effect in online sessions.

Capture the full catalog in local practice with the following commands. Each run writes 372 PNGs and exits when the writes finish. Choose separate directories to preserve both perspectives. The sequence captures draw, idle, action, movement, crouch and jump for every model. It adds three reload samples and a return pose for each gun.

```sh
CSRS_MAP=warehouse CSRS_AUTOSTART=1 CSRS_HIDE_HUD=1 CSRS_WIDTH=960 CSRS_HEIGHT=540 CSRS_POSE_SHEET=/tmp/strike-first cargo run --locked --bin open-strike
CSRS_MAP=warehouse CSRS_AUTOSTART=1 CSRS_HIDE_HUD=1 CSRS_WIDTH=960 CSRS_HEIGHT=540 CSRS_POSE_SHEET=/tmp/strike-side CSRS_OBSERVER=side cargo run --locked --bin open-strike
```

The village takes visual cues from [Valve’s walkthrough](https://www.counter-strike.net/inferno) and [the gallery](https://counterstrike.fandom.com/wiki/Inferno/Gallery). The original kiosk, village street signs, hidden screen and framed picture reinterpret details documented in [the map history](https://en.wikipedia.org/wiki/Inferno_(Counter-Strike)) and [this Easter egg survey](https://cs.money/blog/games/hidden-easter-eggs-in-cs2-maps-you-might-have-missed/). No reference geometry, pictures or audio are bundled.

## Run the game

```sh
# Regular (generated audio; local catalog loads automatically if present)
cargo run --locked --bin open-strike

# Load local audio files
OPEN_STRIKE_AUDIO_PACK=assets/audio/local/catalog.ron cargo run --locked --bin open-strike
```

Use `OPEN_STRIKE_AUDIO_PACK=assets/audio/csgo/catalog.ron` for the private CS:GO pack.

## Build

```sh
cargo build --locked --bin open-strike
```

`rust-toolchain.toml` pins `nightly-2026-01-02` (Rust 1.94 nightly), matching the compiler used for the locked build. Keep Cargo.lock. The stack remains Bevy 0.16.1, Rapier integration 0.30 and bevy_fps_controller 0.16. macOS builds require Apple's command-line developer tools and a working Metal device. The first build needs network access for the pinned compiler and locked crates.

## Browser client

The native build is unchanged: `cargo build --locked` still enables dynamic linking. The browser client is a separate target.

```sh
tools/build-web.sh          # WebGL2, release
tools/build-web.sh webgpu   # WebGPU instead of WebGL2
```

`tools/build-web.sh` runs:

```sh
cargo build --locked --release --target wasm32-unknown-unknown \
  --no-default-features --features web --bin open-strike
wasm-bindgen --out-name open-strike --out-dir web/dist --target web \
  target/wasm32-unknown-unknown/release/open-strike.wasm
```

It copies `web/index.html` into `web/dist` and symlinks `web/dist/assets` to the repository `assets/` directory, so one static root serves the page and the files the client fetches. `serve-web` is the Rust static server for that directory. It follows the asset symlink and sends `.wasm` as `application/wasm`. From the repository root:

```sh
cargo run --locked -p serve-web
```

It listens on `0.0.0.0:$PORT` (default 8080). `OPEN_STRIKE_WEB_ROOT` overrides the directory (default `web/dist`).

Install `wasm-bindgen-cli` 0.2.106 so it matches `Cargo.lock`. `.cargo/config.toml` sets the wasm `getrandom` backend and `web_sys_unstable_apis` (required by the WebGPU build). If you override `RUSTFLAGS`, keep both `--cfg` values.

`--no-default-features` turns off `dynamic_bevy`. SQLite (`rusqlite` / bundled `libsqlite3-sys`) and hub HTTP (`ureq` / rustls) are target dependencies of the native build only, so they are not compiled for `wasm32-unknown-unknown`. The page keeps settings in memory for the session. IndexedDB, OPFS, or sqlite-wasm can replace that later. Hub calls fail immediately with a transport error.

The page skips the menu and loads a local team deathmatch on the default map. The browser preloads world meshes for the Arms Race roster and selectable knives. The match still fetches the map, the character rigs, and the viewmodels level validation already requires. Menu code that runs at startup still requests inventory icons and map cards.

While a match is running, the page exposes `window.__openStrike` with `state`, `loadMs` (navigation to the first playing frame, from `performance.now()`), `avgMs`, `p95Ms` (60 playing frames after 15 warmup frames), `backend`, `device`, `bytes`, and `resourceCount`. `bytes` is the sum of `decodedBodySize` from `performance.getEntriesByType('resource')`. The page raises that buffer to 4096 entries before the wasm loads. To sample input, set `window.__openStrikeInputAt = performance.now()` and dispatch Space to the canvas. The client writes `inputToFrameEndMs` for the frame that observes the key. That is CPU time through the end of the frame, not a photon measurement. Set `OPEN_STRIKE_FRAME_STATS=1` to log the same frame summary from a native run.

Not in this build:

- The native client uses QUIC for hub matches. A browser client needs WebTransport or WebRTC. Snapshots are bincode messages up to 60,000 bytes and keep up to 64 events; a browser datagram is about 1,200 bytes, so a live snapshot has to be split or shrunk.
- Browser hub access still needs a web client and CORS configuration.
- Persistent accounts need browser storage.
- Meshes and textures are still uncompressed GLBs. meshopt, Draco, and KTX2, plus streaming, are what make the download smaller.
- This target is `wasm32-unknown-unknown` without atomics or shared memory, so Rust threads do not run. A threaded build needs those link flags plus cross-origin isolation. Bevy's own `multi_threaded` default stays on in the dependency and does not create a wasm worker pool in this build.

Run from the repository so `assets/` resolves. Generated GLBs are included under `assets/generated/`. Development uses Bevy dynamic linking, so prefer `cargo run` rather than launching the bare binary without Cargo's library environment. Release packaging and other platforms have not been validated.

## Ownership and extension points

- `src/game/config.rs` owns settings, supported loadouts, map choice and match defaults; menus edit these resources.
- `src/game/local.rs` owns the client store (`~/.config/open-strike/local.db` on native): hub session, settings, and loadout. The browser build keeps those keys in memory.
- `src/game/level/level.rs` owns map loading, required asset validation, collision readiness and recoverable loading errors. Pause preserves the session. Menu/restart removes session entities.
- `src/game/player/input.rs` and `src/game/bots/` produce per-actor controller/weapon intents. Movement, Rapier, combat and match rules run in an explicit 60 Hz order.
- `src/game/matchplay/` owns health, armor, teams, deaths, score, spawn protection and respawn. `src/game/weapons/` owns accepted shots, cadence, ammo, reload, hit queries and presentation events.
- `src/game/player/animation.rs` binds per-skin clips and blends upper-body actions independently of lower-body locomotion. The Rescue crew uses the same skeleton with full-body movement and no equipment. Cosmetic meshes follow logical bodies; damage zones belong to the logical actors. First-person arms/weapon use a separate camera and render layer.
- `src/game/ui/` reads state for the HUD. Radar derives from map navigation and authored callouts. Sound and visual effects consume accepted gameplay actions.
- `src/game/net/` owns the v3 protocol, network IDs, remote input validation, snapshots and client prediction.

Dust2 uses authored spawns, callouts and patrol destinations. A collision-checked graph is generated at load time, including floor layers under bridges. Bots use graph paths, line of sight, reaction delay and local passing behavior; they fire, reload and respawn through the same systems as the human.

## Generated art

Characters, weapons, menu scenes, equipment meshes, and inventory icons are committed under `assets/generated/`. The Rust build and the Docker images load those files. `WeaponId` in `src/game/config.rs` is the gun and knife list, and `world_path()` is each id's mesh. `assets/config/equipment.json` lists grenades and equipment. Required character action bindings are recorded in `assets/config/character_clips.json`.

World convention: meters, +Y up, camera forward -Z. Imported characters face +Z and receive the declared visual yaw correction. Standing body height is 1.8 m, crouch height 1.4 m, radius 0.3 m. Map spawn/callout/navigation positions are map-local and receive the configured transform once. Cosmetic skeleton units never determine hitbox size.

The menu has its own showcase scale and framing. Those display transforms are deliberately separate from gameplay bodies.

Committed catalog meshes cover the `WeaponId` gun keys, including Glock-18, USP-S, P2000, Dual Berettas, P250, Tec-9, Five-SeveN, CZ75, Desert Eagle, R8, MAC-10, MP9, MP7, MP5-SD, and UMP-45. World GLBs and inventory PNGs are under `assets/generated/weapons/` and `assets/generated/ui/inventory/`. Those meshes already include silencer and optic edits, a plain black finish on the SSG 08, P2000, and PP-Bizon, a brushed steel karambit, Dual Beretta mirroring, and the authored stained and forest knives. Inventory previews use the weapon's side view. World GLBs keep the +Y barrel / -Z up convention expected by the catalog viewmodel transform. The karambit first-person view reflects a soft sky set up in `reflect_karambit_steel` (`src/game/weapons/viewmodel.rs`); without it, ambient light leaves the steel flat gray.

Weapon sockets on the exported scenes are `WeaponGrip`, `Muzzle`, `Magazine` and `Bolt`. First-person sleeves retain their length and the rifle retains its stock. First-person reload uses weapon-space magazine insertion from below, a charging-handle pull, and a recovery pose matching idle.

## Audio

The game ships with original, procedurally synthesized sound effects for firing,
drawing the rifle, magazine removal/insertion, the charging handle, impacts and
footsteps. They work on a fresh checkout with no downloads or private sound pack.
The generator uses seeded noise and oscillators, without commercial recordings or
sampled audio. The generated cues are MIT-licensed. These are
functional prototype effects; contributors can replace them with higher-quality
original recordings or assets with verified redistribution licenses.

`assets/audio/generated/catalog.ron` maps stable gameplay IDs to WAV files.
`provenance.json` records the generation method and checksums. `SoundLibrary`
loads only requested cues. Local cues are non-spatial; other actors use positional
audio. The local default walking sound is `audio/local/misc/step_test_loop.wav`,
played as a single loop while an actor moves on the ground. Packs without that
optional cue retain the generated individual-step fallback. Surface-specific
footsteps are not yet implemented.

### Optional local recordings

Keep personal recordings under `assets/audio/local/`, which Git ignores. Give each
WAV the relative filename matching a catalog ID—for example,
`assets/audio/local/weapons/ak47-1.wav`. The supported import format is mono/stereo,
8- or 16-bit PCM WAV. When `assets/audio/local/catalog.ron` is present, it loads automatically:

```sh
OPEN_STRIKE_AUDIO_PACK=assets/audio/local/catalog.ron cargo run --locked --bin open-strike
```

Packs can override bundled IDs and add weapon-specific IDs listed in
`src/game/weapons/audio_bindings.rs`. Missing weapon cues use the shared bundled
fallback IDs. The restored local pack includes all downloaded weapon WAVs;
`knife_draw.wav` and `knife_slash.wav` are explicit copies of `deploy1.wav` and
`slash1.wav`.
`OPEN_STRIKE_AUDIO_PACK` takes precedence over the automatic local catalog.
Set it to `assets/audio/generated/catalog.ron` to explicitly use generated cues.
An unreadable or malformed catalog falls back to the default pack. The existing
private pack under `assets/audio/csgo/` is also ignored and can be used locally:

```sh
OPEN_STRIKE_AUDIO_PACK=assets/audio/csgo/catalog.ron cargo run --locked --bin open-strike
```

This preserves local files without requiring them to build or run the game.
Private packs must not be added to Git, release bundles or public demos without
appropriate permission. `.gitignore` prevents ordinary accidental additions but
does not remove previously committed files from history or prevent `git add -f`.

## Online play

Online matches use three processes: `strike-hub` (accounts, friends, presence and the match
server registry), `open-strike-server` (a headless match running the same simulation as the client)
and the game client. Everything is configured from the client; there is no web dashboard.

### Local hub

Docker is the default local-dev path. The playable client stays on the host.

```sh
export STRIKE_SERVER_KEY="$(openssl rand -hex 32)"
docker compose up --build
STRIKE_HUB_URL=http://127.0.0.1:7777 cargo run --locked --bin open-strike
```

`docker compose restart` / `docker compose down` restart or stop the hub and match
server. Promote an account with `docker compose exec hub ./strike-hub bootstrap-admin <username>`.
Start only the hub with `docker compose up hub`.

One machine (hub TCP 7777, casual UDP 27015 and ranked UDP 27016), then a
host/friend pair:

```sh
tools/run-stack.sh --detach
tools/run-pair.sh          # two windowed clients; falls back to --api without a display
tools/run-pair.sh --api    # register, friend, find/join over HTTP
```

`docker compose -f docker-compose.machine.yml up --build` is the same layout in
one container. Fly uses that image (`fly.toml`): dedicated IPv4,
`STRIKE_SERVER_BIND=fly-global-services`, and `STRIKE_SERVER_HOST` set to the
public address clients should join. `tools/run-stack.sh` points Bevy at the
repo `assets/` folder and uses lavapipe when `lvp_icd.json` is present. Pull
Git LFS objects before playing a match (`git lfs pull`); pointer files register
the server but cannot load maps.

To run the same processes on the host:

```sh
# Optional: build the match server so the hub can spawn games
cargo build --locked --bin open-strike-server

# Hub: SQLite file on localhost
STRIKE_HUB_DB=hub.db STRIKE_HUB_LISTEN=127.0.0.1:7777 \
STRIKE_SERVER_BIN=target/debug/open-strike-server STRIKE_SERVER_HOST=127.0.0.1 \
cargo run --locked -p strike-hub

# Client: point it at the local hub, then create an account or sign in from the sidebar
STRIKE_HUB_URL=http://127.0.0.1:7777 cargo run --locked --bin open-strike
```

Skip `STRIKE_SERVER_BIN` if you only need accounts, friends, and presence. To promote an
account after the first registrant:

```sh
STRIKE_HUB_DB=hub.db cargo run --locked -p strike-hub -- bootstrap-admin <username>
```

### Ranked matchmaking

Sign in, open **Play**, choose **Competitive** and select **Ranked**. The hub waits for ten people and reserves five seats per side. Team Deathmatch and Free for All are casual only. Friends cannot join a ranked server directly. Local Competitive still uses site capture for bot practice.

| [Ranked Competitive](../docs/screenshots/competitive-5v5.png) | [Casual Team Deathmatch](../docs/screenshots/casual-tdm.png) |
| --- | --- |
| ![Competitive queue](../docs/screenshots/competitive-5v5.png) | ![Casual queue](../docs/screenshots/casual-tdm.png) |

**Search.** Each player starts with a maximum lobby spread of 100 Elo. It grows by 50 every 10 seconds to a maximum of 400. The difference between the highest and lowest ratings must fit every player’s limit. The hub checks all 252 ways to assign five of the ten players to one side and chooses the smallest difference in average Elo. Map preferences count as votes, with ties decided by the earliest voter among the tied maps. If the full roster fails to load within 90 seconds, the server cancels without rating changes.

**Rounds.** The attacking team starts with one carrier. A teammate can recover the dropped objective by moving over it. Hold **E** for three seconds at a site to plant. The defending team then has 30 seconds to defuse by holding **E** nearby for four seconds. Leaving range or releasing the key resets progress. Players return at the next round. Sides switch after round six and alternate in overtime. A team needs seven or more rounds and a two-round lead.

**Rating.** Each account starts at 1500. Given the two teams’ pre-match averages, the expected win probability is `1 / (1 + 10^((opponent - team) / 400))`. Each player’s change is `32 × (result - expected)`, where a win scores 1 and a loss 0. Equally matched teams gain or lose 16 points per player. Individual kills do not change Elo. Leaving after play starts forfeits the match. Only the leaver loses points, and the other side splits that loss equally.

The hub verifies single-use tickets and accepts a complete result once from the assigned match process. A SQLite transaction records all ten players’ stats and Elo history. Only Competitive history counts. **F3** shows the signed-in account’s rating and match count when both the hub and client use debug builds or opt into `--features dev-tools`. Standard release hubs omit the rating endpoint.

The stack hosts one ranked match at a time by default. Set `STRIKE_RANKED_BIN` to the server executable or use `STRIKE_SERVER_BIN` for both queues. To increase capacity, raise `STRIKE_RANKED_SERVERS` and expose that many consecutive UDP ports starting at `STRIKE_RANKED_PORT` (default 27016). Keep them separate from casual ports.

The design draws on [Valve's team balance goal](https://blog.counter-strike.net/2012/10/5565/), [Riot's distinction between matchmaking skill and displayed rank](https://playvalorant.com/en-us/news/dev/ask-valorant-rank-rating-edition/) and [wait-based search expansion](https://docs.aws.amazon.com/gameliftservers/latest/flexmatchguide/match-rulesets-components-expansion.html). Open Strike calculates ratings locally. The formula and queue settings are specific to this project.

#### Where the ranked rules live

The hub owns the queue and ratings. The game server receives a match assignment and checks each ticket with the hub to learn the player’s team. It never needs a player’s rating.

| Responsibility | Code | Boundary |
| --- | --- | --- |
| Search | [Queue](../crates/strike-hub/src/ranked/queue.rs) | Queue entries track wait time, map vote and pre-match Elo. Each search keeps its own limit. |
| Team and map selection | [Lobby](../crates/strike-hub/src/ranked/lobby.rs) | A full group of ten produces two teams of five. Map votes are independent of team assignments. |
| Server allocation | [Ranked lifecycle](../crates/strike-hub/src/ranked.rs) | Reserve a free port and start a process before removing players from the queue. Cancelling before the first ticket restores the other nine searches with their original wait times. |
| Match play | [Server](../src/game/net/server.rs) and [rounds](../src/game/matchplay/rounds.rs) | Run the match and report the result for each account. |
| Result checks | [API](../crates/strike-hub/src/ranked/api.rs) and [results](../crates/strike-hub/src/ranked/results.rs) | Authenticate the assigned server, match the report to the roster and verify a single winning team. |
| Skill calculation | [Elo](../crates/strike-hub/src/ranked/rating.rs) | Compute changes from team assignments, pre-match ratings, winner and any forfeit. |
| Durable history | [SQLite](../crates/strike-hub/src/ranked/store.rs) | Verify consumed tickets and commit all ten players’ stats and ratings together. |

### LAN / public hub

Upgrade the hub, match servers and native clients together for protocol v3. Remote clients require HTTPS. For a hub that terminates TLS directly, replace the example hostname, certificate paths and advertised IPv4 address below.

```sh
export STRIKE_HUB_URL=https://hub.example.com:7777
STRIKE_HUB_DB=hub.db STRIKE_HUB_LISTEN=0.0.0.0:7777 \
STRIKE_TLS_CERT=/etc/strike/fullchain.pem STRIKE_TLS_KEY=/etc/strike/key.pem \
STRIKE_SERVER_BIN=target/debug/open-strike-server STRIKE_SERVER_HOST=192.0.2.10 \
cargo run --locked -p strike-hub

# On the player's machine
STRIKE_HUB_URL=https://hub.example.com:7777 cargo run --locked --bin open-strike
```

Use a certificate valid for the hub hostname. With a private CA, set `STRIKE_HUB_CA` to its PEM file on native clients and game servers. The hub spawns servers with the same hub URL, so it must also be reachable from the host. For separately managed casual servers, set the same random `STRIKE_SERVER_KEY` on the hub and server.

HTTP is limited to loopback by default. The local Compose files publish the hub only on 127.0.0.1. Inside an isolated network or behind a TLS proxy, `STRIKE_PRIVATE_HTTP=1` allows a private HTTP listener and server callbacks. Never expose that listener publicly. This flag does not enable remote HTTP for players. In `fly.toml`, Fly terminates TLS on TCP 443 and forwards to the internal hub on 7777. Set the client URL to `https://open-strike.fly.dev` for that app.

Hub games use QUIC over UDP. Each game process generates a certificate and registers it with the hub. Clients trust that certificate for their assigned match. Allow UDP 27015 for the default casual server and 27016 for ranked. The server simulates movement and collisions, ignores stale inputs and sends acknowledged snapshots for client reconciliation. A server launched without a hub uses unauthenticated raw UDP for isolated development only.

The first account registered on an empty hub becomes its administrator. Accounts have a
username, an email (for recovery) and an argon2-hashed password; login accepts either the
username or the email. The sidebar searches players by username, sends and accepts friend
requests, shows presence, and joins a friend's match. When the hub is unreachable the
sidebar shows a red badge and disables social controls; local play is unaffected.

`open-strike-server --hub <url> --port <udp port> --mode dm|tdm --map dust2 --bots 6 --max-players 12`
runs a standalone match; without `--hub` it accepts any join ticket as a display name for
LAN testing. `STRIKE_SERVER_BIND` selects the UDP bind host (`0.0.0.0` locally,
`fly-global-services` on Fly). It needs a GPU adapter for Bevy's render plugin (software Vulkan such as
lavapipe is enough) but loads no textures or character models. Admin endpoints under
`/v1/admin/*` (accounts, roles, bans, settings, audit log) accept the admin's session token;
`strike-hub bootstrap-admin <username>` promotes an account from the shell.

`CSRS_ONLINE_SCENARIO=host|friend` with `CSRS_USER`, `CSRS_FRIEND`, `CSRS_ONLINE_MODE` and
`CSRS_CAPTURE_DIR` drives a full walkthrough (register or sign in, befriend, find or join a
match, capture screenshots) through the same handlers the menus use. `CSRS_WINDOWED=1` opens
a `CSRS_WIDTH`×`CSRS_HEIGHT` window instead of fullscreen. `tools/run-pair.sh` launches both
roles with isolated `STRIKE_LOCAL_DB` files; `CSRS_WINDOW_X` / `CSRS_WINDOW_Y` place the
windows side by side.

## Native diagnostics

These opt-in environment flags exercise the real application without operating the desktop:

```sh
CSRS_AUTOSTART=1 cargo run --locked --bin open-strike
CSRS_AUTOSTART=1 CSRS_DEMO=1 CSRS_CAPTURE=/tmp/csrs.png CSRS_EXIT_AFTER=18 cargo run --locked --bin open-strike
CSRS_AUTOSTART=1 CSRS_LIFECYCLE=1 CSRS_CAPTURE=/tmp/lifecycle.png CSRS_EXIT_AFTER=32 cargo run --locked --bin open-strike
```

`CSRS_DEMO` supplies a short fire/reload/move/crouch/jump sequence through the normal intent path. `CSRS_LIFECYCLE` checks pause preservation, menu cleanup, Warehouse practice, timer completion and restart. `CSRS_CAPTURE` uses Bevy's native screenshot path, opens a 1280×720 diagnostic window, reports frame-time samples, and exits after the requested duration. It does not change the normal fullscreen menu.

`CSRS_BOT_PLAYER=1` lets the normal bot controller drive the local actor for a full-match walkthrough. `CSRS_MATCH_SECONDS` and `CSRS_SCORE_LIMIT` shorten that walkthrough. `CSRS_INVALID_ASSET=1` deliberately requests a missing required asset; `CSRS_FAILURE_RECOVERY=1` replaces that diagnostic reference and retries. `CSRS_DEBUG=1` enables scene inspection, animation selection and color grading. Set `CSRS_OBSERVER=1` for a third-person preview or `CSRS_OBSERVER=crew` to follow the rescue objective. Both hide the first-person overlay.

### Reproduce the Dev Tools gallery

Run these commands from the repository root on a desktop with a GPU. They use the native screenshot API and an isolated local profile. Each run exits after saving its capture.

```sh
(
  out=$(mktemp -d)
  mkdir -p "$out/frames"
  echo "Saving captures in $out"
  export STRIKE_LOCAL_DB="$out/dev.db" CSRS_WIDTH=1280 CSRS_HEIGHT=720

  CSRS_DEBUG=1 CSRS_CAPTURE_AT=4 CSRS_EXIT_AFTER=6 \
    CSRS_CAPTURE="$out/inspector.png" cargo run --locked --bin open-strike

  export CSRS_AUTOSTART=1 CSRS_CAPTURE_AT=6 CSRS_EXIT_AFTER=8
  CSRS_TELEMETRY=1 CSRS_MAP=inferno CSRS_MODE=wingman \
    CSRS_CAPTURE="$out/timings.png" cargo run --locked --bin open-strike

  RUST_LOG=open_strike::game::debug=info CSRS_TELEMETRY=1 CSRS_MAP=mirage \
    CSRS_MODE=tdm CSRS_OBSERVER=mirage-mid CSRS_HIDE_HUD=1 \
    CSRS_CAPTURE_AT=14 CSRS_EXIT_AFTER=16 CSRS_CAPTURE="$out/mirage.png" \
    cargo run --locked --bin open-strike >"$out/mirage.log" 2>&1

  CSRS_DEMO=1 CSRS_MAP=warehouse CSRS_OBSERVER=side CSRS_HIDE_HUD=1 \
    CSRS_WEAPON_CAPTURE="$out/frames" CSRS_CAPTURE_AT=10 CSRS_EXIT_AFTER=12 \
    CSRS_CAPTURE="$out/side.png" cargo run --locked --bin open-strike
)
```

To follow the [agent review loop](../README.md#agent-dev-tools), keep the first output directory as the baseline. Run the same commands after a change. Each run creates a separate directory.

- Compare `mirage.png` across runs for lighting and geometry changes. The camera stays fixed, but actors can move.
- Check the `Frame timing` line in each `mirage.log` for the sample count, median (p50) and 95th percentile (p95). If the scene is still loading or there are too few samples, increase both `CSRS_CAPTURE_AT` and `CSRS_EXIT_AFTER` for both runs.
- Compare the same animation phase across runs. The gallery uses `frames/removed.png` from the scripted sequence.

### Capture the README walkthrough

The existing menu scenario walks through Home, Inventory, Load Out, map selection,
and a live match using the game's own handlers and native screenshots. It also
checks pause, return, and restart. No desktop automation is needed.

```sh
RUST_LOG=info OPEN_STRIKE_AUDIO_PACK=assets/audio/generated/catalog.ron \
CSRS_MENU_SCENARIO=1 CSRS_CAPTURE=/private/tmp/open-strike-walkthrough.png \
CSRS_WIDTH=1600 CSRS_HEIGHT=900 CSRS_EXIT_AFTER=90 \
cargo run --locked --bin open-strike
```

After the log reports `MENU_SCENARIO passed`, copy the walkthrough captures:

```sh
mkdir -p docs/screenshots
cp /private/tmp/csrs-menu-home.png docs/screenshots/home-inferno.png
cp /private/tmp/csrs-menu-inventory.png docs/screenshots/inventory.png
cp /private/tmp/csrs-menu-loadout.png docs/screenshots/loadout.png
cp /private/tmp/csrs-menu-hud.png docs/screenshots/gameplay-dust2.png
```

For an individual screen, set `CSRS_CAPTURE` to its output PNG path and optionally
set one of `CSRS_CAPTURE_INVENTORY=1`, `CSRS_CAPTURE_LOADOUT=1`, or
`CSRS_CAPTURE_PLAY=1`. With none of these flags, the app opens Home.
`CSRS_CAPTURE_AT` chooses the capture time in seconds after startup;
`CSRS_EXIT_AFTER` must leave time for the image to save.

## Menu assets and diagnostics

The native menu opens on Inferno. Inferno and Solstice share their scene meshes with gameplay. Dust 2 and Mirage use separate previews under `generated/menu/`. Navigation and collision load when a match starts. Both character rigs and first-person arms load at startup.

The Dust 2 preview is the standalone GLB next to the editable `assets/menu/dust2.blend`, with the portrait card and rifle icon under `assets/generated/`. It is an explicitly bounded A-site area, with the measured floor anchor and textures capped at 1024 pixels. The rifle icon is an orthographic side view. The four-second `menu_hold_rifle` clip is in the character assets and preserves gameplay channels and meshes. The UI bundles [Roboto Condensed from Google Fonts](https://github.com/google/fonts/tree/main/ofl/robotocondensed); its license is in `assets/fonts/OFL.txt`.

```sh
RUST_LOG=info CSRS_MENU_SCENARIO=1 CSRS_CAPTURE=/tmp/menu.png CSRS_EXIT_AFTER=65 cargo run --locked --bin open-strike
```

This opt-in native scenario exercises menu handlers, equipping, Play, 3v3 loading, pause/resume, return and restart. Screenshots go to `/private/tmp/csrs-menu-*.png`. It uses in-engine input state, not OS input injection; physical pointer hover remains a manual check. `CSRS_MENU_MISSING=1` checks cosmetic-scene failure. With `CSRS_CAPTURE` set, `CSRS_WIDTH` and `CSRS_HEIGHT` select a fixed diagnostic window size at startup. Use a fresh launch per size; changing window resolution programmatically during rendering is not part of this diagnostic.

### Default knife and HUD assets

The authored knife, first-person gloves, world attachment, character
upper-body clips, portraits, and weapon/headshot icons are committed under
`assets/generated/`. The editable source is `assets/models/weapons/default_knife.blend`.
Knife clips and the `KnifeGrip` socket are checked before match loading completes.

The existing native weapon-capture workflow supports `CSRS_KNIFE_DEMO=1` together
with `CSRS_DEMO=1` and `CSRS_WEAPON_CAPTURE=<directory>`. It captures draw, idle,
slash contact/recovery, AK fire/reload, and switching away from an unfinished
reload through normal weapon intents. This is opt-in rendering diagnostics.

### Dedicated first-person arms

AK first-person views use the supplied **AKM reload animation** model by Vlasov
Daniil: its rifle, gloves, sleeve mesh, twist joints and original reload channels.
Knife views use the separate DJMaesen reference. Both select a tint from `SkinId`;
world characters and their AK attachments retain the existing assets.

The AK camera transform and 55-degree vertical FOV stay fixed throughout reload.
The source's 4.35-second motion is retimed to the existing 2.5-second gameplay
reload. Idle holds the source entry pose; fire adds a short whole-rig recoil.
Local magazine sounds follow the reference; world reload sounds remain unchanged.

The committed AK views are `assets/generated/ak_view_soldier.glb` and
`assets/generated/ak_view_police.glb`. They keep the AKM weights, inverse bind
matrices, and animation samples, and repair the supplied arms' baked whole-mesh
scale without stretching individual hand or finger segments. The default keeps
the complete reference model. Knife variants are
`assets/generated/knife_view_{soldier,police}.glb` and
`assets/generated/reference_knife_view_{soldier,police}.glb`. They preserve the
supplied model's native skeleton, skin weights, wrist poses, and animated knife
attachment. Reference knife idle is frames 0–40, slash 60–80, and draw 123–145;
slash timing matches the gameplay contact window. The reference blade's world
model and inventory/HUD icons are committed beside those views.

Choose **Default Knife** or **Reference Knife** under **Load Out → Equipment →
Knife · Both teams**. The selection applies to both characters, survives respawn,
and is equipped with `3` (or previous weapon). Weapon damage and reach are shared.

Add `CSRS_REFERENCE_KNIFE=1` to the native knife capture command to inspect the
reference blade, and `CSRS_TEAM=defender` to inspect Police. See
[asset licensing and provenance](../ASSET_LICENSES.md) for attribution and modifications.

### Inventory equipment models

`assets/config/equipment.json` owns the ten fixed inventory entries, their side
availability, original model credits/checksums, and explicit export composition.
The original downloaded GLBs live under ignored `assets/models/catalog/{key}/`.
Committed outputs are `assets/generated/equipment/{key}.glb` and
`assets/generated/ui/inventory/{key}.png`. The grenade and Equipment inventory
categories use those cards; Load Out shows the fixed equipment for the selected
side. Defuse kit is defender-only, bomb is attacker-only. Kevlar and helmets are
inventory presentation only: they are separate from `WeaponId`, never equipped
as held weapons, and never attached to character models. Ranked objectives are managed by the round system independently of these inventory cards.

For native UI inspection, combine `CSRS_CAPTURE` and
`CSRS_CAPTURE_INVENTORY=1` with `CSRS_INVENTORY_CATEGORY=equipment|grenades`.
`CSRS_CAPTURE_LOADOUT=1 CSRS_LOADOUT_SIDE=defender` opens the defender loadout;
the default loadout capture opens the attacker side.
