# Open Strike

An open-source tactical FPS inspired by Counter-Strike.

[Quick start](#quick-start) · [Screenshots](#screenshots) · [Host a local hub](#host-a-local-hub) · [Development](#development) · [License](#license)

## Quick start

### Start the hub and match server

```sh
tools/run-stack.sh --detach
```

This builds and starts both servers in the background. If you already run them with Docker, skip this step.

### Launch the game

Connect to the hub with a custom audio pack:

```sh
OPEN_STRIKE_AUDIO_PACK=assets/audio/local/catalog.ron \
STRIKE_HUB_URL=http://127.0.0.1:7777 \
cargo run --locked --bin open-strike
```

Replace the hub URL with your server's address, or [start a local hub](#host-a-local-hub).

Use `assets/audio/csgo/catalog.ron` for the private CS:GO pack, or `assets/audio/generated/catalog.ron` for generated audio. Without an explicit audio pack, the local catalog loads automatically when present, with generated audio as the default.

The client runs on the host and needs a native GPU window. Local play works without a hub; accounts, friends, and online matches use `STRIKE_HUB_URL`.

For local play with the default audio configuration:

```sh
cargo run --locked --bin open-strike
```

## Screenshots

### Menu

Your starting point for matches, equipment, and your player profile.

![Open Strike home menu with a character overlooking Dust 2](docs/screenshots/menu.png)

### Inventory

Browse the weapons and equipment available for your arsenal.

![Open Strike inventory showing available weapons and equipment](docs/screenshots/inventory.png)

### Loadout

Prepare your weapons and equipment for each side.

![Open Strike loadout screen with team and equipment choices](docs/screenshots/loadout.png)

### Maps

Start on Dust 2 and Mirage, with crowdsourced CS:GO maps at the heart of the game's vision.

![Open Strike map selection showing Dust 2](docs/screenshots/maps.png)

### Gameplay

Jump into team deathmatch: fight alongside your squad, rack up kills, and get back into the action after each respawn.

![First-person team deathmatch on Dust 2 in Open Strike](docs/screenshots/gameplay-dust2.png)

The karambit has its own first-person grip and draw animation.

![First-person karambit grip with both hands visible on Dust 2](docs/screenshots/karambit-dust2.png)

## Host a local hub

`strike-hub` handles accounts, friends, presence, and the match registry. Its interface is the game's sidebar.

### Docker

Start the hub and a Dust 2 team deathmatch server:

```sh
docker compose up --build
```

Docker builds and runs both servers. The hub listens at `http://127.0.0.1:7777`; matches use UDP `27015`. On the host, launch only the game client with the combined command in [Quick start](#quick-start).

Account data lives in the `hub-data` volume. Use `docker compose restart` to restart both services, `docker compose down` to stop them, or `docker compose up hub` to start only accounts and friends.

### Alternative: run servers without Docker

Skip this section when using Docker. Choose one of the following native launch methods.

Build and run the hub and match server together:

```sh
tools/run-stack.sh --detach
```

Or build the match server and launch the hub manually:

```sh
cargo build --locked --bin open-strike-server
STRIKE_HUB_DB=hub.db STRIKE_HUB_LISTEN=127.0.0.1:7777 STRIKE_SERVER_KEY=dev \
STRIKE_SERVER_BIN=target/debug/open-strike-server STRIKE_SERVER_HOST=127.0.0.1 \
cargo run --locked -p strike-hub
```

### Accounts and friends

Login accepts username or email. The first account registered on an empty hub becomes its administrator. To promote another account on the Docker hub:

```sh
docker compose exec hub ./strike-hub bootstrap-admin <username>
```

Clients using the same `STRIKE_HUB_URL` can search for each other, send friend requests, and join a friend's match.

### Single-machine deployment

Run both services in one Docker container:

```sh
docker compose -f docker-compose.machine.yml up --build
```

On Fly, one Machine publishes TCP `7777` and UDP `27015`. Allocate a dedicated IPv4 and set `STRIKE_SERVER_HOST` to it so clients receive a reachable advertise address. The match server binds UDP to `fly-global-services` via `STRIKE_SERVER_BIND`.

## Development

See the [tools and development guide](tools/README.md) for rebuilding assets, working with audio, and capturing screenshots.

Implemented features and parity targets are listed in the [roadmap](docs/ROADMAP.md).

To exercise accounts, friends, and joining a match with two clients:

```sh
tools/run-pair.sh          # two windowed clients (host + friend)
tools/run-pair.sh --api    # same hub flow over HTTP, no GPU
```

## License

Open Strike's original code and generated default sounds use the [MIT license](LICENSE). Third-party maps, models, animations, and other assets retain their own licenses. See [asset licensing and provenance](ASSET_LICENSES.md) for credits and the remaining review needed before distributing the full game.

<details>
<summary>Third-party asset credits</summary>

- "Police_ru combat online" (https://skfb.ly/oG86L) by Am I dead? is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "Soldier_1 Combat Online" (https://skfb.ly/oGrZC) by Am I dead? is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "Offlow Field Map" (https://skfb.ly/p7KLB) by Shiro Morturn is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "Armory" (https://skfb.ly/6DxAW) by RyanMurphyLucas is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "Ak 47" (https://skfb.ly/6yrzJ) by jeferson is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "G18" (https://sketchfab.com/3d-models/fdd5cdd7b31c49f2b16a868ebdf4a75f) by IVA is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "Heckler & Koch USP Pistol" (https://sketchfab.com/3d-models/972e3643000246e8959a6df509557bcc) by Urpo is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "P2000" (https://sketchfab.com/3d-models/867b41f7121d4b9b88b89cc73017f2d4) by AvnisT is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "Beretta 92G Brigadier Elite II" (https://sketchfab.com/3d-models/474cb73931114a669780783c44b5bb88) by eNse7en is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "Sig Sauer P250 (Anim)" (https://sketchfab.com/3d-models/75f910f1346247179627c2ae54aa9978) by Ulrik Langvandsbråten is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "Tec-9" (https://sketchfab.com/3d-models/fed8b9bad25242b8ba7c81d675ff050f) by wallon is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "FN Five-seveN" (https://sketchfab.com/3d-models/4583bf36ff2644e2800b6719fac274dc) by simon_fischer is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "CZ-75 Auto" (https://sketchfab.com/3d-models/4b62fc0811a7436e8caeba730958f9e0) by tomnortheast99 is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "Desert Eagle" (https://sketchfab.com/3d-models/cabde59f5cf24effaf80536e35d04e95) by ELIZION is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "Taurus - Raging Hunter 460" (https://sketchfab.com/3d-models/69f38c63e62c44a180bda09a17820ea5) by Oxenci is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "Ingram MAC-10" (https://sketchfab.com/3d-models/f185b6c2a4b24b0b9b530c47fac73be7) by Vasily is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "B&T MP9 (Low-Poly)" (https://sketchfab.com/3d-models/18ea203c57b5477c8dcb8ef2768423b2) by GoldbergR is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "H&K MP7 A1" (https://sketchfab.com/3d-models/27cd4b48fb14451c86adad4c559082d6) by Steve Henry is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "MP5SD (Silenced MP5)" (https://sketchfab.com/3d-models/2b96ccb2dc51496e93f41734663bcadf) by WillyG99 is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "UMP-45 (FREE)" (https://sketchfab.com/3d-models/53ec6320f1c84960a5d49fa0b7a11480) by Levi Giovani is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "P90 Sub Machinegun" (https://sketchfab.com/3d-models/p90-sub-machinegun-19b39a4ee12442078c7c79c52118e01f) by commiessar is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "PP-19 Bizon | ПП-19 Бизон" (https://sketchfab.com/3d-models/pp-19-bizon-19-b6c6364131f04be9b5691f323e6d391f) by AvnisT is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "Shotgun - NOVA" (https://sketchfab.com/3d-models/shotgun-nova-8c091501adeb493a997544fee3da50f6) by Beerus is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "Shotgun Benelli M4" (https://sketchfab.com/3d-models/shotgun-benelli-m4-e0d23db5a8b64ff2980875834b425c4b) by drollShark is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "sawnoff animated" (https://sketchfab.com/3d-models/sawnoff-animated-806f8327bed34fc3b0e3911d01f0566d) by DJMaesen is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "Low-Poly M249 SAW" (https://sketchfab.com/3d-models/low-poly-m249-saw-76011c365636451c90a8e3a46c2d8ca5) by TastyTony is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "IWI Negev NG-5 (Old Version/Low-Poly)" (https://sketchfab.com/3d-models/iwi-negev-ng-5-old-versionlow-poly-68ff380279c54f1d9ab255c75fe503d2) by GoldbergR is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "Galil ACE 23 (low-poly)" (https://sketchfab.com/3d-models/galil-ace-23-low-poly-b36a4fec55b148d08afa3f135cd9a807) by ScurvyWoof is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "FAMAS" (https://sketchfab.com/3d-models/famas-7d35e14ad8874d148ce9cc46e5765a6b) by Frostoise is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "M4A4 Counter Strike 2" (https://sketchfab.com/3d-models/m4a4-counter-strike-2-222fd3948aab45eb9d0cbced9c80308a) by blazitt is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "Low Poly Colt M4A1" (https://sketchfab.com/3d-models/low-poly-colt-m4a1-de142447b4d047bbb0311c2974520f1e) by puresaltt is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "low-poly SIG SG-553" (https://sketchfab.com/3d-models/low-poly-sig-sg-553-2e9ebf6ecc004e8a82f5fb5117f0eb10) by D_U is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "Aug A3 M1with Aimpoint micro T2" (https://sketchfab.com/3d-models/aug-a3-m1with-aimpoint-micro-t2-73e9323ba9ed40bfb308babd29c68280) by Al is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "ssg 08| Fever Dream" (https://sketchfab.com/3d-models/ssg-08-fever-dream-3f3daf78b04149aa867abfba231fadf8) by Rifeor is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "AWP" (https://sketchfab.com/3d-models/awp-b7101f0325aa4b0dad8512d0ec67bfa1) by forestie is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "HK mod. G3SG/1 w/ \"Kill Cam\" & BT Brass Catcher" (https://sketchfab.com/3d-models/hk-mod-g3sg1-w-kill-cam-bt-brass-catcher-21b8e3bceca64b00856c1e9abcca8573) by Javier Clemente García is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "FN-SCAR L" (https://sketchfab.com/3d-models/fn-scar-l-5951c446c76343e2a03bee582881e417) by wertat is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "low-poly KM2000" (https://sketchfab.com/3d-models/low-poly-km2000-3ae258cee29b44358efec2c7bbe7b59d) by D.U. is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "Tactical Knife" (https://sketchfab.com/3d-models/tactical-knife-5fb333837f1343caa6a0e80a46b68ac1) by lunea is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "Karambit" (https://sketchfab.com/3d-models/karambit-dfd7606f189a413681305a39b8841ce8) by Diamonddogkz is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "Warehouse fbx model" (https://skfb.ly/pEKFT) by mason_roman's helloneighborfangamingmodelworks is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

- "Mirage CS2 FPS" (https://sketchfab.com/3d-models/mirage-cs2-fps-f48cfa4e304e45a787f238ef8bfa99e5) by frostychaos144 is licensed under Creative Commons Attribution (http://creativecommons.org/licenses/by/4.0/).

</details>
