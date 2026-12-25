# GOD VIEW: IRON & FAITH

A **3D Medieval Hill-Fortress RTS + God-Sandbox** built in pure **Rust** and **Bevy 0.20.1**.

You oversee a fortified hilltop settlement inspired by *Age of Empires 4*—complete with a terraced valley, stone keep, walls, gatehouse, watchtowers, farms, shrines, knights, archers, and flaming siege trebuchets—while playing as a living deity who cannot simply force every citizen to obey.

## Core Features

### 1. Medieval Hill-Fortress RTS
- **Procedural 3D Terraced Valley:** Heightmap terrain (`noise`) with vertex-colored PBR shading, a fortified hilltop plateau, winding approach chokepoints, a river crossing, pine forests, stone quarries, gold veins, and berry patches.
- **Golden-Hour Lighting & Day/Night Cycle:** Directional sunlight with soft shadows, atmospheric fog, and subtle shifting sun angle.
- **Economy & Buildings:** Food, Wood, Stone, Gold, and Faith. Construct Houses, Barracks, Archery Ranges, Farms, Shrines, Watchtowers, and Stone Walls.
- **Siege Warfare:** Villagers (gather, farm, build), Knights (melee), Archers (parabolic arrow arcs), and Siege Trebuchets (flaming boulders that damage structures and ignite burning smoke particles).
- **Escalating Siege Waves:** Rival medieval warlord armies march up the valley chokepoints to besiege your Keep. Survive all 6 waves to win; lose the Keep and the realm falls.

### 2. God View Simulation
- **Autonomous Free Will:** Citizens have Needs (`Hunger`, `Safety`, `Purpose`), Traits (`Devout`, `Skeptical`, `Ambitious`, `Brave`), and a `Faith vs. Doubt` meter. Place **Divine Rally Banners / Edicts** (`B` or left-click with edict mode) — devout citizens obey eagerly, skeptical citizens hesitate or ignore you.
- **Generational Memory Decay:** Citizens age, birth new generations, and die. Witnesses of miracles gain a vivid Miracle Memory (100%). Passed to the next generation, memories decay (`100% -> 58% -> 34% -> 19% -> Myth`), so prolonged silence erodes faith.
- **The Whisperer (Hidden Antagonist):** An unseen AI director whispers doubt to isolated, hungry, or skeptical citizens. Corrupted citizens spread heresy, sabotage shrines, refuse to defend the hill, and can trigger a **Schism / Rebel Faction** during sieges.
- **Divine Powers:**
  1. `1` **Blessing of Plenty** — Golden-light harvest surge & morale boost.
  2. `2` **Pillar of Fire / Smite** — Strikes enemies or heretics with awe/fear shockwaves.
  3. `3` **Prophet's Vision** — Anoints a devout citizen to restore generational memories in an aura.
  4. `4` **Tempest / Fog Omen** — Slows advancing siege armies on the hill slopes.

## Controls

| Input | Action |
| --- | --- |
| `W A S D` / Arrow Keys | Pan RTS camera |
| Screen Edge Mouse | Edge pan |
| Mouse Wheel | Zoom in / out |
| Middle-Mouse Drag (or `Q`/`E`) | Orbit / tilt camera |
| Left Click | Select / inspect unit or building |
| Right Click (or `R` + Click) | Place Divine Rally Banner / Edict at cursor |
| Drag Left-Mouse | Box-rally area edict banner |
| `1` / `2` / `3` / `4` | Cast Divine Powers at cursor |
| `5`–`9` | Quick-place House / Farm / Watchtower / Barracks / Shrine |
| `V` / `K` / `X` | Train Villager / Knight / Archer |
| `Escape` / `P` | Pause / Resume |

## Drop-In `.glb` Models

Procedural PBR meshes are generated at startup. To upgrade any building, unit, or prop visually without recompiling, drop a `.glb` file into `assets/models/`. See [`assets/models/README.md`](assets/models/README.md).

## Build & Test

```bash
# Run headless simulation tests
cargo test --lib --tests

# Check formatting and lints
cargo fmt --check
cargo clippy --all-targets -- -D warnings

# Build release executable
cargo build --release
```

Windows `.exe` builds (`GodView-Windows-x64.zip`) are produced automatically via GitHub Actions in [`.github/workflows/build-windows.yml`](.github/workflows/build-windows.yml).
