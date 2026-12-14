use std::collections::BTreeMap;

use egui::{Pos2, Rect};
use moo_core::{EmpireId, GameState, SystemId};

/// Einzel-System-Territoriumsradius in Welt-Einheiten.
pub(super) const TERRITORY_RADIUS_WORLD: f32 = 96.0;
/// Maximaler Einfluss-Cutoff für den Wyvill-Metaball-Kern (~2.25 * R => nahtlose Verbindung bis ~2.95 * R).
const INFLUENCE_CUTOFF_WORLD: f32 = TERRITORY_RADIUS_WORLD * 2.25;
/// Schwellwert, bei dem ein einzelnes isoliertes System exakt den Radius `TERRITORY_RADIUS_WORLD` erhält.
const INFLUENCE_THRESHOLD: f32 = {
    let u = TERRITORY_RADIUS_WORLD / INFLUENCE_CUTOFF_WORLD;
    let one_minus = 1.0 - u * u;
    one_minus * one_minus
};
/// Schmaler neutraler Grenzspalt zwischen rivalisierenden Imperien (verhindert Überlappung).
const RIVAL_BORDER_GAP: f32 = 0.025;
/// Zellgröße des Marching-Squares-Rasters in Welt-Einheiten.
const BORDER_GRID_CELL: f32 = 14.0;

type EdgeKey = (u8, usize, usize);

/// Gecachte, verschmolzene Territoriums-Geometrie eines Imperiums in Weltkoordinaten.
#[derive(Debug, Clone)]
pub(super) struct CachedEmpireTerritory {
    pub(super) owner: EmpireId,
    /// Welt-Bounding-Box für schnelles Viewport-Culling.
    pub(super) bounds: Rect,
    /// Triangulierte Füll-Dreiecke (überlappungsfrei für gleichmäßige Transparenz).
    pub(super) fill_triangles: Vec<[Pos2; 3]>,
    /// Geschlossene Außenkontur-Linienzüge (ohne interne Grenzen zwischen verbundenen Systemen).
    pub(super) contour_loops: Vec<Vec<Pos2>>,
}

/// Gecachte politische Einfluss-Zonen (Neuberechnung nur bei Besitz-/Sichtwechsel).
#[derive(Debug, Clone, Default)]
pub(super) struct BorderCache {
    seed: u64,
    fingerprint: Vec<(SystemId, EmpireId)>,
    pub(super) territories: Vec<CachedEmpireTerritory>,
}

impl BorderCache {
    pub(super) fn ensure_updated(&mut self, state: &GameState) {
        let mut sites: Vec<(SystemId, EmpireId, Pos2)> = Vec::new();
        for sys in &state.galaxy.systems {
            if !state.is_explored(sys.id) {
                continue;
            }
            if let Some(col) = state.colonies.iter().find(|c| c.system_id == sys.id) {
                sites.push((sys.id, col.owner, Pos2::new(sys.x, sys.y)));
            } else if state.outposts.contains(&sys.id) {
                sites.push((sys.id, state.empire.id, Pos2::new(sys.x, sys.y)));
            }
        }
        let fp: Vec<(SystemId, EmpireId)> = sites.iter().map(|&(s, e, _)| (s, e)).collect();
        if self.seed == state.seed && self.fingerprint == fp {
            return;
        }
        self.seed = state.seed;
        self.fingerprint = fp;
        self.territories = build_territories_from_sites(&sites);
    }
}

/// Kompakter Wyvill-Metaball-Kern ohne `sqrt`: liefert `0.0` außerhalb von `INFLUENCE_CUTOFF_WORLD`
/// und exakt `INFLUENCE_THRESHOLD` bei Abstand `TERRITORY_RADIUS_WORLD`.
fn influence_kernel(dist_sq: f32) -> f32 {
    let cutoff_sq = INFLUENCE_CUTOFF_WORLD * INFLUENCE_CUTOFF_WORLD;
    if dist_sq >= cutoff_sq {
        return 0.0;
    }
    let t = 1.0 - dist_sq / cutoff_sq;
    t * t
}

fn empire_influence_at(point: Pos2, positions: &[Pos2]) -> f32 {
    let mut sum = 0.0_f32;
    for &c in positions {
        let dx = point.x - c.x;
        let dy = point.y - c.y;
        sum += influence_kernel(dx * dx + dy * dy);
    }
    sum
}

/// Erzeugt verschmolzene Territoriums-Meshes und Außenkonturen für alle Imperien.
pub(super) fn build_territories_from_sites(
    sites: &[(SystemId, EmpireId, Pos2)],
) -> Vec<CachedEmpireTerritory> {
    let mut by_empire: BTreeMap<u32, (EmpireId, Vec<Pos2>)> = BTreeMap::new();
    for &(_, owner, pos) in sites {
        by_empire
            .entry(owner.0)
            .or_insert_with(|| (owner, Vec::new()))
            .1
            .push(pos);
    }

    let all_empires: Vec<(EmpireId, Vec<Pos2>)> = by_empire.into_values().collect();
    let mut territories = Vec::with_capacity(all_empires.len());

    for (owner, own_positions) in &all_empires {
        if own_positions.is_empty() {
            continue;
        }
        let mut min_x = f32::INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for &p in own_positions {
            min_x = min_x.min(p.x);
            min_y = min_y.min(p.y);
            max_x = max_x.max(p.x);
            max_y = max_y.max(p.y);
        }

        let pad = INFLUENCE_CUTOFF_WORLD + BORDER_GRID_CELL * 2.0;
        let grid_min_x = ((min_x - pad) / BORDER_GRID_CELL).floor() * BORDER_GRID_CELL;
        let grid_min_y = ((min_y - pad) / BORDER_GRID_CELL).floor() * BORDER_GRID_CELL;
        let grid_max_x = ((max_x + pad) / BORDER_GRID_CELL).ceil() * BORDER_GRID_CELL;
        let grid_max_y = ((max_y + pad) / BORDER_GRID_CELL).ceil() * BORDER_GRID_CELL;

        let cols = (((grid_max_x - grid_min_x) / BORDER_GRID_CELL).round() as usize).max(1);
        let rows = (((grid_max_y - grid_min_y) / BORDER_GRID_CELL).round() as usize).max(1);
        let stride = cols + 1;

        // Skalarfeld an allen Gitterpunkten auswerten:
        // v >= 0 <=> innerhalb des eigenen Einflusses UND stärker als jedes rivalisierende Imperium.
        let mut field = vec![-1.0_f32; (rows + 1) * stride];
        for iy in 0..=rows {
            let py = grid_min_y + iy as f32 * BORDER_GRID_CELL;
            for ix in 0..=cols {
                let px = grid_min_x + ix as f32 * BORDER_GRID_CELL;
                let pt = Pos2::new(px, py);
                let own_val = empire_influence_at(pt, own_positions);
                let mut val = own_val - INFLUENCE_THRESHOLD;
                if val > -0.25 {
                    let mut max_rival = 0.0_f32;
                    for (other_owner, other_positions) in &all_empires {
                        if other_owner == owner {
                            continue;
                        }
                        let r_val = empire_influence_at(pt, other_positions);
                        if r_val > max_rival {
                            max_rival = r_val;
                        }
                    }
                    if max_rival > 0.0 {
                        let rival_margin = own_val - max_rival - RIVAL_BORDER_GAP;
                        val = val.min(rival_margin);
                    }
                }
                field[iy * stride + ix] = val;
            }
        }

        let mut fill_triangles = Vec::new();
        let mut raw_segments: Vec<(EdgeKey, EdgeKey, Pos2)> = Vec::new();

        for iy in 0..rows {
            let y0 = grid_min_y + iy as f32 * BORDER_GRID_CELL;
            let y1 = y0 + BORDER_GRID_CELL;
            for ix in 0..cols {
                let v0 = field[iy * stride + ix];
                let v1 = field[iy * stride + ix + 1];
                let v2 = field[(iy + 1) * stride + ix + 1];
                let v3 = field[(iy + 1) * stride + ix];

                let mask = u8::from(v0 >= 0.0)
                    | (u8::from(v1 >= 0.0) << 1)
                    | (u8::from(v2 >= 0.0) << 2)
                    | (u8::from(v3 >= 0.0) << 3);
                if mask == 0 {
                    continue;
                }

                let x0 = grid_min_x + ix as f32 * BORDER_GRID_CELL;
                let x1 = x0 + BORDER_GRID_CELL;
                let c0 = Pos2::new(x0, y0);
                let c1 = Pos2::new(x1, y0);
                let c2 = Pos2::new(x1, y1);
                let c3 = Pos2::new(x0, y1);

                if mask == 15 {
                    fill_triangles.push([c0, c1, c2]);
                    fill_triangles.push([c0, c2, c3]);
                    continue;
                }

                let e0 = interp_edge(c0, c1, v0, v1);
                let e1 = interp_edge(c1, c2, v1, v2);
                let e2 = interp_edge(c2, c3, v2, v3);
                let e3 = interp_edge(c3, c0, v3, v0);

                let k0: EdgeKey = (0, ix, iy);
                let k1: EdgeKey = (1, ix + 1, iy);
                let k2: EdgeKey = (0, ix, iy + 1);
                let k3: EdgeKey = (1, ix, iy);

                match mask {
                    1 => {
                        push_fan(&mut fill_triangles, &[c0, e0, e3]);
                        raw_segments.push((k0, k3, e0));
                    }
                    2 => {
                        push_fan(&mut fill_triangles, &[c1, e1, e0]);
                        raw_segments.push((k1, k0, e1));
                    }
                    3 => {
                        push_fan(&mut fill_triangles, &[c0, c1, e1, e3]);
                        raw_segments.push((k1, k3, e1));
                    }
                    4 => {
                        push_fan(&mut fill_triangles, &[c2, e2, e1]);
                        raw_segments.push((k2, k1, e2));
                    }
                    5 => {
                        let vc = 0.25 * (v0 + v1 + v2 + v3);
                        if vc >= 0.0 {
                            let center = Pos2::new(0.5 * (x0 + x1), 0.5 * (y0 + y1));
                            push_center_fan(&mut fill_triangles, center, &[c0, e0, e1, c2, e2, e3]);
                            raw_segments.push((k0, k1, e0));
                            raw_segments.push((k2, k3, e2));
                        } else {
                            push_fan(&mut fill_triangles, &[c0, e0, e3]);
                            push_fan(&mut fill_triangles, &[c2, e2, e1]);
                            raw_segments.push((k0, k3, e0));
                            raw_segments.push((k2, k1, e2));
                        }
                    }
                    6 => {
                        push_fan(&mut fill_triangles, &[c1, c2, e2, e0]);
                        raw_segments.push((k2, k0, e2));
                    }
                    7 => {
                        push_fan(&mut fill_triangles, &[c0, c1, c2, e2, e3]);
                        raw_segments.push((k2, k3, e2));
                    }
                    8 => {
                        push_fan(&mut fill_triangles, &[c3, e3, e2]);
                        raw_segments.push((k3, k2, e3));
                    }
                    9 => {
                        push_fan(&mut fill_triangles, &[c3, c0, e0, e2]);
                        raw_segments.push((k0, k2, e0));
                    }
                    10 => {
                        let vc = 0.25 * (v0 + v1 + v2 + v3);
                        if vc >= 0.0 {
                            let center = Pos2::new(0.5 * (x0 + x1), 0.5 * (y0 + y1));
                            push_center_fan(&mut fill_triangles, center, &[e0, c1, e1, e2, c3, e3]);
                            raw_segments.push((k1, k2, e1));
                            raw_segments.push((k3, k0, e3));
                        } else {
                            push_fan(&mut fill_triangles, &[c1, e1, e0]);
                            push_fan(&mut fill_triangles, &[c3, e3, e2]);
                            raw_segments.push((k1, k0, e1));
                            raw_segments.push((k3, k2, e3));
                        }
                    }
                    11 => {
                        push_fan(&mut fill_triangles, &[c3, c0, c1, e1, e2]);
                        raw_segments.push((k1, k2, e1));
                    }
                    12 => {
                        push_fan(&mut fill_triangles, &[c2, c3, e3, e1]);
                        raw_segments.push((k3, k1, e3));
                    }
                    13 => {
                        push_fan(&mut fill_triangles, &[c2, c3, c0, e0, e1]);
                        raw_segments.push((k0, k1, e0));
                    }
                    14 => {
                        push_fan(&mut fill_triangles, &[c1, c2, c3, e3, e0]);
                        raw_segments.push((k3, k0, e3));
                    }
                    _ => {}
                }
            }
        }

        let contour_loops = chain_contour_loops(raw_segments);
        let bounds = Rect::from_min_max(
            Pos2::new(grid_min_x, grid_min_y),
            Pos2::new(grid_max_x, grid_max_y),
        );
        territories.push(CachedEmpireTerritory {
            owner: *owner,
            bounds,
            fill_triangles,
            contour_loops,
        });
    }

    territories
}

fn interp_edge(a: Pos2, b: Pos2, va: f32, vb: f32) -> Pos2 {
    let denom = vb - va;
    let t = if denom.abs() > 1e-6 {
        (-va / denom).clamp(0.0, 1.0)
    } else {
        0.5
    };
    Pos2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
}

fn push_fan(out: &mut Vec<[Pos2; 3]>, poly: &[Pos2]) {
    if poly.len() < 3 {
        return;
    }
    let anchor = poly[0];
    for i in 1..(poly.len() - 1) {
        out.push([anchor, poly[i], poly[i + 1]]);
    }
}

fn push_center_fan(out: &mut Vec<[Pos2; 3]>, center: Pos2, ring: &[Pos2]) {
    let n = ring.len();
    for i in 0..n {
        out.push([center, ring[i], ring[(i + 1) % n]]);
    }
}

fn chain_contour_loops(segments: Vec<(EdgeKey, EdgeKey, Pos2)>) -> Vec<Vec<Pos2>> {
    let mut next_map: BTreeMap<EdgeKey, (EdgeKey, Pos2)> = BTreeMap::new();
    for (from_key, to_key, from_pos) in segments {
        next_map.insert(from_key, (to_key, from_pos));
    }

    let mut loops = Vec::new();
    while let Some((&start_key, _)) = next_map.iter().next() {
        let mut pts = Vec::new();
        let mut cur = start_key;
        while let Some((next_key, pos)) = next_map.remove(&cur) {
            pts.push(pos);
            cur = next_key;
            if cur == start_key {
                break;
            }
        }
        if pts.len() >= 3 {
            loops.push(pts);
        }
    }
    loops
}

#[cfg(test)]
mod tests {
    use super::*;
    use moo_core::GameEngine;

    #[test]
    fn nearby_same_empire_systems_merge_into_single_contour() {
        let owner = EmpireId(0);
        let sites = vec![
            (SystemId(0), owner, Pos2::new(300.0, 300.0)),
            (SystemId(1), owner, Pos2::new(520.0, 300.0)), // 220 Welt-Einheiten Abstand
        ];
        let territories = build_territories_from_sites(&sites);
        assert_eq!(territories.len(), 1);
        assert_eq!(
            territories[0].contour_loops.len(),
            1,
            "benachbarte eigene Systeme sollen zu einer gemeinsamen Imperiumsgrenze verschmelzen"
        );
        assert!(!territories[0].fill_triangles.is_empty());
    }

    #[test]
    fn distant_same_empire_systems_remain_separate_islands() {
        let owner = EmpireId(0);
        let sites = vec![
            (SystemId(0), owner, Pos2::new(200.0, 200.0)),
            (SystemId(1), owner, Pos2::new(800.0, 200.0)), // 600 Welt-Einheiten Abstand
        ];
        let territories = build_territories_from_sites(&sites);
        assert_eq!(territories.len(), 1);
        assert_eq!(
            territories[0].contour_loops.len(),
            2,
            "weit entfernte Systeme sollen getrennte Inseln bleiben"
        );
    }

    #[test]
    fn rival_empires_clip_without_overlapping() {
        let sites = vec![
            (SystemId(0), EmpireId(0), Pos2::new(300.0, 300.0)),
            (SystemId(1), EmpireId(1), Pos2::new(420.0, 300.0)),
        ];
        let territories = build_territories_from_sites(&sites);
        assert_eq!(territories.len(), 2);
        let max_x_0 = territories[0]
            .contour_loops
            .iter()
            .flatten()
            .map(|p| p.x)
            .fold(f32::NEG_INFINITY, f32::max);
        let min_x_1 = territories[1]
            .contour_loops
            .iter()
            .flatten()
            .map(|p| p.x)
            .fold(f32::INFINITY, f32::min);
        assert!(
            max_x_0 < min_x_1,
            "rivalisierende Grenzen dürfen nicht überlappen: max_x_0={max_x_0}, min_x_1={min_x_1}"
        );
    }

    #[test]
    fn m130_border_cache_is_deterministic_and_respects_fog_of_war() {
        let engine = GameEngine::new(42).expect("engine");
        let mut cache = BorderCache::default();
        cache.ensure_updated(engine.state());
        assert!(!cache.territories.is_empty());
        let first_loops = cache.territories[0].contour_loops.clone();
        assert_eq!(first_loops.len(), 1);
        assert!(first_loops[0].len() >= 16);
        // Zweiter Aufruf ohne Besitzwechsel bleibt gecacht und identisch
        cache.ensure_updated(engine.state());
        assert_eq!(cache.territories[0].contour_loops, first_loops);
    }
}
