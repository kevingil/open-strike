# Open Strike

Open Strike is an open-source tactical FPS built with Rust and Bevy. Play eight modes against bots across Inferno, Mirage, Solstice and Dust 2. Online, queue for ranked 5v5 Competitive or jump into casual Team Deathmatch and Free for All.

| Home | Mirage · A courtyard | Inferno · Banana |
| :---: | :---: | :---: |
| [![Home](docs/screenshots/home-inferno.png)](docs/screenshots/home-inferno.png) | [![Mirage · A courtyard](docs/screenshots/mirage-courtyard.png)](docs/screenshots/mirage-courtyard.png) | [![Inferno · Banana](docs/screenshots/inferno-banana-lane.png)](docs/screenshots/inferno-banana-lane.png) |
| **Competitive · 5v5** | **Mirage · Market** | **Solstice · Wingman** |
| [![Competitive · 5v5](docs/screenshots/competitive-5v5.png)](docs/screenshots/competitive-5v5.png) | [![Mirage · Market](docs/screenshots/mirage-market.png)](docs/screenshots/mirage-market.png) | [![Solstice · Wingman](docs/screenshots/solstice-wingman.png)](docs/screenshots/solstice-wingman.png) |

## Videos

| [Inferno](docs/videos/inferno.mp4) | [AK gameplay](docs/videos/inferno-ak.mp4) | [First and third person](docs/videos/animation.mp4) |
| :---: | :---: | :---: |
| [![Inferno tour](docs/videos/inferno-tour.gif)](docs/videos/inferno.mp4) | [![Moving through Banana, firing and reloading the AK](docs/videos/ak-gameplay.gif)](docs/videos/inferno-ak.mp4) | [![Paired animation views](docs/videos/player-perspectives.gif)](docs/videos/animation.mp4) |

[Street map](docs/screenshots/inferno-layout.svg) · [Fountain reflections](docs/screenshots/inferno-water.png) · [Citrus market](docs/screenshots/inferno-market.png) · [Lantern alley](docs/screenshots/mirage-east.png) · [Pottery shop](docs/screenshots/mirage-souk.png) · [Inferno gameplay](docs/screenshots/inferno.png) · [Mirage gameplay](docs/screenshots/mirage-world.png)

## Matches

| Mode | Format | Availability |
| --- | --- | --- |
| Team Deathmatch | Two teams race to the score limit with respawns. | Local and casual online |
| Free for All | Each player competes for the highest score. | Local and casual online |
| Arms Race | Progress through 12 stages. A melee elimination sets the opponent back one stage. | Local |
| Defusal | Two teams of three contest a timed objective. First to three rounds wins. | Local |
| Rescue | One team escorts the crew to safety while the other tries to stop them. | Local |
| Wingman | Two players per side compete at one site. First to five rounds wins. | Local |
| Casual | Six players per side. First to two rounds wins. | Local |
| Competitive | Five players per side switch sides after six rounds. First to seven, win by two. | Local and ranked online |

The Warehouse practice range has five targets that relocate on hit, unlimited reserves and a personal streak counter.

## Loadouts and animation

The catalog includes 33 guns and seven knives. First-person arms and third-person characters share the selected model, with separate hand poses for each perspective.

| Inventory | Team loadouts |
| --- | --- |
| ![Inventory with item cards and categories](docs/screenshots/inventory.png) | ![Loadouts for attackers and defenders](docs/screenshots/loadout.png) |

[Compare first-person and third-person poses](docs/screenshots/pose-comparison.jpg)

## Run it yourself

Install Rust with [rustup](https://rustup.rs/) and [Git LFS](https://git-lfs.com/). The native client needs a GPU and a desktop window. Local matches work without an account or server.

```sh
git lfs install
git clone https://github.com/kevingil/open-strike.git
cd open-strike
git lfs pull
cargo run --locked --bin open-strike
```

For a local hub and an Inferno Team Deathmatch server, run these commands from the repository root.

```sh
STRIKE_SERVER_MAP=inferno tools/run-stack.sh --detach
STRIKE_HUB_URL=http://127.0.0.1:7777 cargo run --locked --bin open-strike
```

## Agent Dev Tools

To build animations and 3D models or test player behavior, an agent can run the same scene before and after a change. The game saves screenshots and logs frame times so the agent can compare both runs.

[![Agent review loop. Fix the camera and capture time, run the native game, compare the PNG and timing log with the baseline, then revise and rerun or share the results.](docs/dev-tools-loop.svg)](docs/dev-tools-loop.svg)

| Scene inspector | Live telemetry |
| :---: | :---: |
| [![Home scene inspector showing character transforms, animation selection and color grading](docs/screenshots/dev-scene-inspector.png)](docs/screenshots/dev-scene-inspector.png) | [![Inferno Wingman showing frame timings, actor count and navigation nodes](docs/screenshots/dev-frame-timings.png)](docs/screenshots/dev-frame-timings.png) |
| Inspect character poses and color grading. | Check frame times and actor counts. |
| **Fixed camera** | **Animation capture** |
| [![Mirage Mid captured from the fixed observer camera with telemetry enabled](docs/screenshots/dev-mirage-camera.png)](docs/screenshots/dev-mirage-camera.png) | [![Side view of a scripted animation frame in the Warehouse](docs/screenshots/dev-animation-frame.png)](docs/screenshots/dev-animation-frame.png) |
| Compare map edits from one viewpoint. | Check hand placement frame by frame. |

Native debug builds include these tools. Release builds omit them unless you enable `--features dev-tools`.

[Reproduce these captures](tools/README.md#reproduce-the-dev-tools-gallery) · [Review the full animation catalog](tools/README.md#animation-review)

## Networking

The desktop client signs in to a remote hub over HTTPS. The hub returns a ticket and the selected game server’s certificate. The client uses that certificate to open a direct QUIC connection to the server. The server simulates movement from player inputs and sends back snapshots so the client can correct its predictions.

The browser downloads the game from the web server and runs a local match with bots.

The local stack runs casual games on UDP 27015 and starts a separate [ranked server](tools/README.md#ranked-matchmaking) on UDP 27016 when a group is ready.

```mermaid
flowchart LR
    subgraph Online["Online multiplayer"]
        direction LR
        C["🖥️ Desktop Client<br/>open-strike"]
        H["🌐 Matchmaking Hub<br/>strike-hub<br/>HTTPS · 443<br/>Local HTTP · 7777"]
        G["🎮 Game Servers<br/>open-strike-server<br/>QUIC · UDP 27015+"]
        DB[("SQLite<br/>Accounts, friends<br/>& ranked history")]

        C ==>|"Player inputs"| G
        G ==>|"Live game state"| C
        C -->|"Sign in & find match"| H
        H -->|"Address, ticket & certificate"| C
        H --- DB
        H -.->|"Start match servers"| G
        G -.->|"Register, heartbeat, verify tickets & report results"| H
    end

    subgraph Web["Browser play"]
        direction LR
        B["🌍 Browser Client<br/>WebAssembly"]
        W["📦 Web Server<br/>serve-web<br/>HTTP · 8080"]
        L["Local match<br/>with bots"]

        B -->|"Request game"| W
        W -->|"HTML, WASM & assets"| B
        B --> L
    end

    classDef client fill:#192c3a,stroke:#55dace,color:#ffffff
    classDef server fill:#352327,stroke:#ff6048,color:#ffffff
    classDef storage fill:#222936,stroke:#8995ac,color:#ffffff

    class C,B client
    class H,G,W server
    class DB,L storage
```

[Hosting and Docker](tools/README.md#online-play) · [Browser client](tools/README.md#browser-client) · [Development guide](tools/README.md)

## Ranked Match Making

**Only 5v5 Competitive is ranked.** Each account starts at 1500 Elo. The hub finds ten human players whose ratings fit everyone’s search limit. It compares all 252 ways to assign five players to one side and chooses the split with the closest team averages. Players vote on the map.

In this example, the highest and lowest ratings are 200 points apart. Once everyone has waited 20 seconds, that gap fits the search limit.

[![A 200-point spread produces two teams averaging 1500 Elo. Red wins 7–4, so each Red player gains 16 points and each Blue player loses 16.](docs/basic-ranked-flow.svg)](docs/basic-ranked-flow.svg)

The game server runs the T vs CT plant-and-defuse rounds. The hub verifies the result against the reserved seats and saves all ten ratings together for the next search.

| Match outcome | Effect on Elo |
| --- | --- |
| Both teams finish | Winners gain as much as losers lose. Upsets are worth more than expected wins. |
| A player leaves after the start | The leaver takes the loss. Their teammates keep their ratings. The winners split the gain. |
| Incomplete lobby or invalid result | Everyone keeps their rating. |

Team Deathmatch, Free for All, friend joins and local games are unrated. Only developer mode shows recorded Elo. [See the math and implementation](tools/README.md#ranked-matchmaking).

## License and attributions

Open Strike’s original code and generated default sounds use the [MIT license](LICENSE). Third-party assets retain their respective licenses. See [asset sources and licenses](ASSET_LICENSES.md) for animation, equipment and font credits, modifications and outstanding distribution questions.

<details>
<summary>Maps, characters and catalog models</summary>

The following works are licensed under [Creative Commons Attribution 4.0](https://creativecommons.org/licenses/by/4.0/).

- [Police_ru combat online](https://skfb.ly/oG86L) by Am I dead?
- [Soldier_1 Combat Online](https://skfb.ly/oGrZC) by Am I dead?
- [Ak 47](https://skfb.ly/6yrzJ) by jeferson
- [G18](https://sketchfab.com/3d-models/fdd5cdd7b31c49f2b16a868ebdf4a75f) by IVA
- [Heckler & Koch USP Pistol](https://sketchfab.com/3d-models/972e3643000246e8959a6df509557bcc) by Urpo
- [P2000](https://sketchfab.com/3d-models/867b41f7121d4b9b88b89cc73017f2d4) by AvnisT
- [Beretta 92G Brigadier Elite II](https://sketchfab.com/3d-models/474cb73931114a669780783c44b5bb88) by eNse7en
- [Sig Sauer P250 (Anim)](https://sketchfab.com/3d-models/75f910f1346247179627c2ae54aa9978) by Ulrik Langvandsbråten
- [Tec-9](https://sketchfab.com/3d-models/fed8b9bad25242b8ba7c81d675ff050f) by wallon
- [FN Five-seveN](https://sketchfab.com/3d-models/4583bf36ff2644e2800b6719fac274dc) by simon_fischer
- [CZ-75 Auto](https://sketchfab.com/3d-models/4b62fc0811a7436e8caeba730958f9e0) by tomnortheast99
- [Desert Eagle](https://sketchfab.com/3d-models/cabde59f5cf24effaf80536e35d04e95) by ELIZION
- [Taurus - Raging Hunter 460](https://sketchfab.com/3d-models/69f38c63e62c44a180bda09a17820ea5) by Oxenci
- [Ingram MAC-10](https://sketchfab.com/3d-models/f185b6c2a4b24b0b9b530c47fac73be7) by Vasily
- [B&T MP9 (Low-Poly)](https://sketchfab.com/3d-models/18ea203c57b5477c8dcb8ef2768423b2) by GoldbergR
- [H&K MP7 A1](https://sketchfab.com/3d-models/27cd4b48fb14451c86adad4c559082d6) by Steve Henry
- [MP5SD (Silenced MP5)](https://sketchfab.com/3d-models/2b96ccb2dc51496e93f41734663bcadf) by WillyG99
- [UMP-45 (FREE)](https://sketchfab.com/3d-models/53ec6320f1c84960a5d49fa0b7a11480) by Levi Giovani
- [P90 Sub Machinegun](https://sketchfab.com/3d-models/p90-sub-machinegun-19b39a4ee12442078c7c79c52118e01f) by commiessar
- [PP-19 Bizon | ПП-19 Бизон](https://sketchfab.com/3d-models/pp-19-bizon-19-b6c6364131f04be9b5691f323e6d391f) by AvnisT
- [Shotgun - NOVA](https://sketchfab.com/3d-models/shotgun-nova-8c091501adeb493a997544fee3da50f6) by Beerus
- [Shotgun Benelli M4](https://sketchfab.com/3d-models/shotgun-benelli-m4-e0d23db5a8b64ff2980875834b425c4b) by drollShark
- [sawnoff animated](https://sketchfab.com/3d-models/sawnoff-animated-806f8327bed34fc3b0e3911d01f0566d) by DJMaesen
- [Low-Poly M249 SAW](https://sketchfab.com/3d-models/low-poly-m249-saw-76011c365636451c90a8e3a46c2d8ca5) by TastyTony
- [IWI Negev NG-5 (Old Version/Low-Poly)](https://sketchfab.com/3d-models/iwi-negev-ng-5-old-versionlow-poly-68ff380279c54f1d9ab255c75fe503d2) by GoldbergR
- [Galil ACE 23 (low-poly)](https://sketchfab.com/3d-models/galil-ace-23-low-poly-b36a4fec55b148d08afa3f135cd9a807) by ScurvyWoof
- [FAMAS](https://sketchfab.com/3d-models/famas-7d35e14ad8874d148ce9cc46e5765a6b) by Frostoise
- [M4A4 Counter Strike 2](https://sketchfab.com/3d-models/m4a4-counter-strike-2-222fd3948aab45eb9d0cbced9c80308a) by blazitt
- [Low Poly Colt M4A1](https://sketchfab.com/3d-models/low-poly-colt-m4a1-de142447b4d047bbb0311c2974520f1e) by puresaltt
- [low-poly SIG SG-553](https://sketchfab.com/3d-models/low-poly-sig-sg-553-2e9ebf6ecc004e8a82f5fb5117f0eb10) by D_U
- [Aug A3 M1with Aimpoint micro T2](https://sketchfab.com/3d-models/aug-a3-m1with-aimpoint-micro-t2-73e9323ba9ed40bfb308babd29c68280) by Al
- [ssg 08| Fever Dream](https://sketchfab.com/3d-models/ssg-08-fever-dream-3f3daf78b04149aa867abfba231fadf8) by Rifeor
- [AWP](https://sketchfab.com/3d-models/awp-b7101f0325aa4b0dad8512d0ec67bfa1) by forestie
- [HK mod. G3SG/1 w/ "Kill Cam" & BT Brass Catcher](https://sketchfab.com/3d-models/hk-mod-g3sg1-w-kill-cam-bt-brass-catcher-21b8e3bceca64b00856c1e9abcca8573) by Javier Clemente García
- [FN-SCAR L](https://sketchfab.com/3d-models/fn-scar-l-5951c446c76343e2a03bee582881e417) by wertat
- [low-poly KM2000](https://sketchfab.com/3d-models/low-poly-km2000-3ae258cee29b44358efec2c7bbe7b59d) by D.U.
- [Tactical Knife](https://sketchfab.com/3d-models/tactical-knife-5fb333837f1343caa6a0e80a46b68ac1) by lunea
- [Karambit](https://sketchfab.com/3d-models/karambit-dfd7606f189a413681305a39b8841ce8) by Diamonddogkz
- [Warehouse fbx model](https://skfb.ly/pEKFT) by mason_roman's helloneighborfangamingmodelworks
- [Mirage CS2 FPS](https://sketchfab.com/3d-models/mirage-cs2-fps-f48cfa4e304e45a787f238ef8bfa99e5) by frostychaos144

</details>
