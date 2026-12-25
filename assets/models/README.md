# Optional `.glb` Model Override Directory

GOD VIEW: IRON & FAITH generates stylized-realistic composite 3D PBR meshes procedurally at startup.
To upgrade any building, unit, or prop visually without recompiling, drop a `.glb` file into this folder
matching the exact filename below. The loader in `src/assets_gen/glb_loader.rs` checks for each file at
startup and automatically substitutes the `.glb` scene if present.

## Scale & Orientation Conventions
- **Units:** 1.0 unit = 1.0 meter
- **Up axis:** `+Y`
- **Forward axis:** `-Z`
- **Origin:** Centered on `X/Z`, grounded at `Y = 0.0`

## Supported Override Filenames

| Entity | Filename | Target Footprint / Height |
| --- | --- | --- |
| Town Keep | `keep.glb` | 10m x 10m, ~14m tall |
| Stone Wall Segment | `wall.glb` | 6m wide x 2m thick x 5.5m tall |
| Gatehouse | `gatehouse.glb` | 8m wide x 3.5m thick x 7.5m tall |
| Watchtower | `watchtower.glb` | 4m x 4m, ~10m tall |
| House | `house.glb` | 4.5m x 4.5m, ~4.5m tall |
| Barracks | `barracks.glb` | 6.5m x 5.5m, ~5m tall |
| Archery Range | `archery_range.glb` | 7m x 4.5m, ~3.5m tall |
| Farm | `farm.glb` | 7m x 7m, ~1.2m tall |
| Shrine / Temple | `shrine.glb` | 5m x 5m, ~6.5m tall |
| Villager | `villager.glb` | ~1.7m tall |
| Swordsman / Knight | `knight.glb` | ~1.9m tall |
| Archer | `archer.glb` | ~1.8m tall |
| Enemy Raider | `enemy_raider.glb` | ~1.9m tall |
| Siege Trebuchet | `trebuchet.glb` | ~5m long x 5m tall |
| Pine Tree | `tree.glb` | ~6m - 9m tall |
| Stone Quarry Node | `stone_node.glb` | ~3.5m diameter |
| Gold Vein Node | `gold_node.glb` | ~3.5m diameter |
| Berry Bush | `berry_node.glb` | ~2.2m diameter |
