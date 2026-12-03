# License scope and asset provenance

The root MIT license applies to Open Strike's original code, documentation,
and procedural audio outputs in `assets/audio/generated/`.
It does not grant rights to third-party recordings, models, maps, textures,
animations, fonts or trademarks. Dependencies retain their respective licenses.

| Content | Current status |
| --- | --- |
| `assets/audio/generated/` | Original synthesis from seeded noise and oscillators; no sampled recordings. MIT; parameters and output checksums are in `provenance.json`. |
| `assets/audio/csgo/` and `assets/audio/local/` | Private local content, excluded from Git and distribution. No redistribution permission is asserted. |
| `assets/fonts/` | Roboto Condensed; retain the bundled SIL Open Font License in `OFL.txt`. |
| Imported maps, character/weapon models, textures and animation sources | Third-party content. Existing attribution is recorded in README, but provenance and upstream rights have not been independently cleared for publication. Mirage gameplay/menu GLBs are derived from frostychaos144's CC BY Sketchfab listing and the textured `merged_model.glb` pack linked from that listing. |
| Default knife blade/handle/guard geometry and headshot glyph | Original authored geometry and glyph in the committed knife meshes; MIT. |
| Legacy knife arm bake, character knife poses and HUD portraits | Derived from the existing imported character assets; retain their underlying obligations. |
| `assets/models/viewmodels/knife_animated.glb` | User-supplied **knife Animated** by **DJMaesen** ([author](https://sketchfab.com/bumstrum), [source](https://sketchfab.com/3d-models/knife-animated-f3140db917cc43389c14b5b2536c1dc8)). Embedded metadata specifies [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Preserve attribution when redistributing. |
| `assets/models/viewmodels/akm_reload_animation.glb` | User-supplied **AKM reload animation** by **Vlasov Daniil** ([author](https://sketchfab.com/dan741vlasov), [source](https://sketchfab.com/3d-models/akm-reload-animation-5e5b027e946c45658eea4342876645f8)). Embedded metadata specifies [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Original input retained unchanged. |
| `assets/generated/ak_view_{soldier,police}.glb` | Derived from Vlasov Daniil's AKM rifle, hands and reload above. Whole-arm bind-space scale correction, team tint, idle/recoil clips, muzzle socket and removal of the background plane; original reload and skin weights retained. These committed viewmodels keep CC BY 4.0 attribution. Optional older-rifle fitting also retains that imported weapon's obligations. |
| `assets/generated/{knife,reference_knife}_view_{soldier,police}.glb` | DJMaesen reference arms with original skeleton and weights, team tints, and trimmed/retimed idle, draw and slash animation. Default Knife uses original procedural geometry; Reference Knife retains the supplied textured blade and animated attachment. These committed viewmodels keep the CC BY 4.0 attribution above. |
| `assets/generated/reference_knife_world.glb`, `assets/generated/ui/reference_knife.png`, `assets/generated/ui/inventory/reference_knife.png` | Scaled/reoriented mesh and rendered icons derived from DJMaesen's reference knife; CC BY 4.0 attribution above applies. |
| `assets/generated/karambit_view_{soldier,police}.glb` | DJMaesen's reference arms and weights, fitted to Diamonddogkz's downloaded **Karambit** catalog mesh (Sketchfab ID `dfd7606f189a413681305a39b8841ce8`) with the catalog's steel-blade repaint. The committed viewmodels include the reverse-grip fitting and ring-flip draw, idle and slash motion. Retains both sources' CC BY 4.0 attribution and underlying obligations. |
| `assets/models/catalog/` | Downloaded Sketchfab sources for the CS2-style buy catalog. Embedded GLB extras list CC BY 4.0, author, title, and listing URL; README repeats those credits. A Sketchfab CC-BY tag is not clearance that the uploader owned the underlying game content. The M4A4 listing is a CS2 extract. The G3SG1 listing is Javier Clemente García's "HK mod. G3SG/1 w/ Kill Cam & BT Brass Catcher". MAG-7 is omitted because no suitable original CC-BY mesh was approved. |
| `assets/generated/weapons/` and `assets/generated/ui/inventory/{key}.png` | Committed world meshes and inventory cards. Mesh edits include silencer/scope add/strip (the AUG, R8, MP7 and MP5-SD optics are removed), an all-black paint replacing the SSG 08, P2000 and PP-Bizon skins, a brushed steel blade and ring with a lighter black handle on the karambit, Dual Beretta mirroring, and authored stained/forest default knives. Derived files keep the source listing's obligations; authored knife finishes remain MIT. |
| Generated GLBs, menu scene, map thumbnail and rifle icon | Derived from imported art. Generation, format conversion or modification does not make them MIT assets. They retain the underlying asset obligations. |

Before publishing the full game, verify the original source and license of each
third-party asset, including permission covering any underlying game content.
An attribution on a model-sharing page is not by itself confirmation that the
uploader owned those rights. Dust 2, Mirage, and their derived menu scenes require
this review alongside the character, rifle and animation sources. Replace or exclude
content whose distribution rights cannot be established.

Audio separation alone is not clearance to publish all assets currently present
in this repository. Use generated audio for public demonstrations unless the
recordings used have permission covering that use. Ignoring a local file does
not change its copyright status.

## Inventory equipment

The ten locally supplied models below embed CC BY 4.0 metadata. Sources and SHA-256
checksums are retained in `assets/config/equipment.json`. The committed
`assets/generated/equipment/` GLBs are baked and scaled, with a single assembled
flashbang/smoke grenade and a composed vest-and-helmet preview. The corresponding
inventory PNGs retain those source licenses. Armor is inventory presentation only
and is never attached to a gameplay character.

| Source | Author | License |
| --- | --- | --- |
| [M84 Stun Grenade "Flashbang"](https://sketchfab.com/3d-models/m84-stun-grenade-flashbang-3dbda8fe68ff4efdbf59f7d414c5619c) | Vanillatography | CC BY 4.0 |
| [M18 Smoke Grenade](https://sketchfab.com/3d-models/m18-smoke-grenade-46343925ad0e47cf927e66da7953c372) | Vanillatography | CC BY 4.0 |
| [M67 GRENADE](https://sketchfab.com/3d-models/m67-grenade-d202644dfaf441a0a145befbd7add45a) | Tiago Lopes | CC BY 4.0 |
| [Molotov Cocktail](https://sketchfab.com/3d-models/molotov-cocktail-e57a0fd669974a3dab7d3919bda9032c) | LiliumLetifer | CC BY 4.0 |
| ["Stun" grenade Mod. 7290-T](https://sketchfab.com/3d-models/stun-grenade-mod-7290-t-89dee6ff8bb841198791d7107bd38916) | Javier Clemente García | CC BY 4.0 |
| [Tactical Plate Carrier Vest - Game Ready](https://sketchfab.com/3d-models/tactical-plate-carrier-vest-game-ready-3b51e6329dbb4b0aa14e43f12eb6c42a) | Exactly | CC BY 4.0 |
| [ACH (Advanced Combat Helmet) LowPoly, Game ready](https://sketchfab.com/3d-models/ach-advanced-combat-helmet-lowpoly-game-ready-3ed4db6157194c1c9021ae2dd9af74b6) | Armored Wave | CC BY 4.0 |
| [Yellow Taser Gun](https://sketchfab.com/3d-models/yellow-taser-gun-0044ade7b6344c009405c43c110bb8fa) | Richard Speight | CC BY 4.0 |
| [Wire Cutter](https://sketchfab.com/3d-models/wire-cutter-20467a9af8b5415089c1b359d4253dab) | Robin Vandenberghe | CC BY 4.0 |
| [C4, Explosive, Device](https://sketchfab.com/3d-models/c4-explosive-device-1136e57481274df78877d323cf7e730a) | Charlie Tinley | CC BY 4.0 |
