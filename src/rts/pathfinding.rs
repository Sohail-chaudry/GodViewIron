use bevy::prelude::*;
use std::cmp::Ordering;
use std::collections::BinaryHeap;

use crate::world::terrain::{TerrainMap, WORLD_HALF_SIZE};

/// Grid cell size in meters for slope-aware A* navigation.
pub const NAV_CELL_SIZE: f32 = 4.0;
pub const NAV_GRID_DIM: usize = ((WORLD_HALF_SIZE * 2.0) / NAV_CELL_SIZE) as usize;

/// Grid-based slope-aware A* navigation map generated from [`TerrainMap`].
#[derive(Resource, Debug, Clone)]
pub struct NavGrid {
    costs: Vec<f32>,
}

impl NavGrid {
    /// Builds a navigation cost grid from the heightmap; `f32::INFINITY` marks impassable tiles.
    #[must_use]
    pub fn from_terrain(terrain: &TerrainMap) -> Self {
        let mut costs = vec![1.0; NAV_GRID_DIM * NAV_GRID_DIM];
        for gz in 0..NAV_GRID_DIM {
            for gx in 0..NAV_GRID_DIM {
                let pos = cell_to_world(gx, gz);
                let idx = gz * NAV_GRID_DIM + gx;
                if !terrain.is_walkable(pos.x, pos.y) {
                    costs[idx] = f32::INFINITY;
                } else {
                    let slope = terrain.slope_at(pos.x, pos.y);
                    let road_bonus = if terrain.is_road(pos.x, pos.y) {
                        0.72
                    } else {
                        1.0
                    };
                    costs[idx] = (1.0 + slope * 5.0) * road_bonus;
                }
            }
        }
        Self { costs }
    }

    #[must_use]
    pub fn cost_at_cell(&self, gx: usize, gz: usize) -> f32 {
        if gx >= NAV_GRID_DIM || gz >= NAV_GRID_DIM {
            return f32::INFINITY;
        }
        self.costs[gz * NAV_GRID_DIM + gx]
    }

    /// Finds a slope-aware path of world `(x, z)` waypoints from `start` to `goal`.
    /// Falls back to a direct goal point if no connected grid path exists.
    #[must_use]
    pub fn find_path(&self, start: Vec2, goal: Vec2) -> Vec<Vec2> {
        let (sx, sz) = world_to_cell(start);
        let (gx, gz) = world_to_cell(goal);
        if sx == gx && sz == gz {
            return vec![goal];
        }

        let start_idx = sz * NAV_GRID_DIM + sx;
        let goal_idx = gz * NAV_GRID_DIM + gx;
        let total = NAV_GRID_DIM * NAV_GRID_DIM;

        let mut g_score = vec![f32::INFINITY; total];
        let mut came_from = vec![usize::MAX; total];
        let mut open = BinaryHeap::new();

        g_score[start_idx] = 0.0;
        open.push(OpenNode {
            idx: start_idx,
            f: heuristic(sx, sz, gx, gz),
        });

        let dirs: [(isize, isize, f32); 8] = [
            (1, 0, 1.0),
            (-1, 0, 1.0),
            (0, 1, 1.0),
            (0, -1, 1.0),
            (1, 1, 1.414),
            (-1, 1, 1.414),
            (1, -1, 1.414),
            (-1, -1, 1.414),
        ];

        let mut iterations = 0;
        let max_iterations = 1_200;

        while let Some(current) = open.pop() {
            if current.idx == goal_idx {
                return reconstruct_path(&came_from, start_idx, goal_idx, goal);
            }
            iterations += 1;
            if iterations > max_iterations {
                break;
            }

            let cx = current.idx % NAV_GRID_DIM;
            let cz = current.idx / NAV_GRID_DIM;
            let current_g = g_score[current.idx];

            for (dx, dz, step_len) in dirs {
                let nx_i = cx as isize + dx;
                let nz_i = cz as isize + dz;
                if nx_i < 0
                    || nz_i < 0
                    || nx_i >= NAV_GRID_DIM as isize
                    || nz_i >= NAV_GRID_DIM as isize
                {
                    continue;
                }
                let nx = nx_i as usize;
                let nz = nz_i as usize;
                let n_idx = nz * NAV_GRID_DIM + nx;
                let tile_cost = self.costs[n_idx];
                if !tile_cost.is_finite() {
                    continue;
                }

                let tentative_g = current_g + step_len * tile_cost;
                if tentative_g < g_score[n_idx] {
                    came_from[n_idx] = current.idx;
                    g_score[n_idx] = tentative_g;
                    open.push(OpenNode {
                        idx: n_idx,
                        f: tentative_g + heuristic(nx, nz, gx, gz),
                    });
                }
            }
        }

        vec![goal]
    }
}

/// Computes a smooth horizontal steering direction toward `target`, climbing slower on steep slopes.
#[must_use]
pub fn slope_adjusted_speed(
    base_speed: f32,
    terrain: &TerrainMap,
    x: f32,
    z: f32,
    tempest_slow: f32,
) -> f32 {
    let slope = terrain.slope_at(x, z);
    let slope_factor = (1.0 - slope * 0.95).clamp(0.42, 1.0);
    let road_bonus = if terrain.is_road(x, z) { 1.18 } else { 1.0 };
    base_speed * slope_factor * road_bonus * tempest_slow.clamp(0.25, 1.0)
}

#[inline]
fn world_to_cell(pos: Vec2) -> (usize, usize) {
    let gx = ((pos.x + WORLD_HALF_SIZE) / NAV_CELL_SIZE)
        .floor()
        .clamp(0.0, (NAV_GRID_DIM - 1) as f32) as usize;
    let gz = ((pos.y + WORLD_HALF_SIZE) / NAV_CELL_SIZE)
        .floor()
        .clamp(0.0, (NAV_GRID_DIM - 1) as f32) as usize;
    (gx, gz)
}

#[inline]
fn cell_to_world(gx: usize, gz: usize) -> Vec2 {
    Vec2::new(
        -WORLD_HALF_SIZE + (gx as f32 + 0.5) * NAV_CELL_SIZE,
        -WORLD_HALF_SIZE + (gz as f32 + 0.5) * NAV_CELL_SIZE,
    )
}

#[inline]
fn heuristic(ax: usize, az: usize, bx: usize, bz: usize) -> f32 {
    let dx = (ax as f32) - (bx as f32);
    let dz = (az as f32) - (bz as f32);
    (dx * dx + dz * dz).sqrt()
}

fn reconstruct_path(
    came_from: &[usize],
    start_idx: usize,
    goal_idx: usize,
    final_goal: Vec2,
) -> Vec<Vec2> {
    let mut path = Vec::new();
    let mut cur = goal_idx;
    while cur != start_idx && cur != usize::MAX {
        let cx = cur % NAV_GRID_DIM;
        let cz = cur / NAV_GRID_DIM;
        path.push(cell_to_world(cx, cz));
        cur = came_from[cur];
    }
    path.reverse();
    if let Some(last) = path.last_mut() {
        *last = final_goal;
    } else {
        path.push(final_goal);
    }
    path
}

#[derive(Copy, Clone, Debug)]
struct OpenNode {
    idx: usize,
    f: f32,
}

impl Eq for OpenNode {}

impl PartialEq for OpenNode {
    fn eq(&self, other: &Self) -> bool {
        self.f.to_bits() == other.f.to_bits() && self.idx == other.idx
    }
}

impl Ord for OpenNode {
    fn cmp(&self, other: &Self) -> Ordering {
        // Reverse ordering for min-heap behavior.
        other.f.total_cmp(&self.f)
    }
}

impl PartialOrd for OpenNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
