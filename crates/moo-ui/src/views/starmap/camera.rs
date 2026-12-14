use egui::{Color32, Pos2, Rect, Vec2};
use moo_core::{EmpireId, Galaxy, GameState, SystemId};

pub(super) const MAX_ZOOM: f32 = 3.5;
pub(super) const TERRITORY_RADIUS_WORLD: f32 = 92.0;
pub(super) const TERRITORY_SEGMENTS: usize = 48;

const CAMERA_LERP_SPEED: f32 = 10.0;
const CAMERA_POS_EPSILON: f32 = 0.4;
const CAMERA_ZOOM_EPSILON: f32 = 0.002;

/// Umschaltbare Karten-Linse auf der Galaxiekarte (M130).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MapLens {
    #[default]
    Standard,
    Diplomacy,
    TradePiracy,
    Resources,
    RangeSensors,
}

impl MapLens {
    pub const ALL: [Self; 5] = [
        Self::Standard,
        Self::Diplomacy,
        Self::TradePiracy,
        Self::Resources,
        Self::RangeSensors,
    ];

    pub(super) fn hotkey_num(self) -> &'static str {
        match self {
            Self::Standard => "1",
            Self::Diplomacy => "2",
            Self::TradePiracy => "3",
            Self::Resources => "4",
            Self::RangeSensors => "5",
        }
    }

    pub(super) fn i18n_key(self) -> &'static str {
        match self {
            Self::Standard => "lens.standard",
            Self::Diplomacy => "lens.diplomacy",
            Self::TradePiracy => "lens.trade_piracy",
            Self::Resources => "lens.resources",
            Self::RangeSensors => "lens.range_sensors",
        }
    }

    pub(super) fn legend_key(self) -> &'static str {
        match self {
            Self::Standard => "lens.legend.standard",
            Self::Diplomacy => "lens.legend.diplomacy",
            Self::TradePiracy => "lens.legend.trade_piracy",
            Self::Resources => "lens.legend.resources",
            Self::RangeSensors => "lens.legend.range_sensors",
        }
    }
}

/// Ein vorberechneter Hintergrundstern für das 3-Ebenen-Parallax-Sternenfeld (M135).
#[derive(Debug, Clone, Copy)]
pub(super) struct BackgroundStar {
    /// Normalisierte X-Position im Bereich `[0.0, 1.0)`.
    pub nx: f32,
    /// Normalisierte Y-Position im Bereich `[0.0, 1.0)`.
    pub ny: f32,
    /// Parallax-Geschwindigkeitsfaktor der Ebene.
    pub speed: f32,
    /// Basis-Radius in Pixeln.
    pub radius: f32,
    /// Basisfarbe (RGB).
    pub rgb: [u8; 3],
    /// Basis-Alpha.
    pub base_alpha: u8,
    /// Phasenversatz für dezentes Funkeln (0.0 = statisch).
    pub twinkle_phase: f32,
}

/// Deterministischer, pro Galaxie-Seed gecachter 3-Ebenen-Sternenhintergrund (M135).
#[derive(Debug, Clone, Default)]
pub(super) struct StarfieldCache {
    seed: Option<u64>,
    pub(super) stars: Vec<BackgroundStar>,
}

impl StarfieldCache {
    pub(super) fn ensure_updated(&mut self, seed: u64) {
        if self.seed == Some(seed) {
            return;
        }
        self.seed = Some(seed);
        self.stars.clear();

        // 3 Ebenen: ferner Sternenstaub, mittlere Sterne, nähere helle Sterne.
        let layers: [(u32, f32, f32, u8, bool); 3] = [
            (85, 0.08, 0.85, 55, false),
            (55, 0.20, 1.20, 95, true),
            (28, 0.38, 1.65, 145, true),
        ];

        // Deterministischer SplitMix64-Strom direkt aus dem Galaxie-Seed (keine Allokation pro Frame).
        let mut s = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut next_u64 = || -> u64 {
            s = s.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = s;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        };

        let total: usize = layers.iter().map(|l| l.0 as usize).sum();
        self.stars.reserve(total);

        for (count, speed, radius, base_alpha, can_twinkle) in layers {
            for idx in 0..count {
                let h1 = next_u64();
                let h2 = next_u64();
                let nx = ((h1 & 0x00FF_FFFF) as f32) / 16_777_216.0;
                let ny = (((h1 >> 24) & 0x00FF_FFFF) as f32) / 16_777_216.0;
                let rgb = match h2 % 5 {
                    0 => [180, 210, 255], // kühles Blau-Weiß
                    1 => [255, 238, 210], // warmes Gelb-Weiß
                    2 => [215, 225, 248], // neutrales Weiß
                    3 => [170, 230, 255], // leichtes Cyan
                    _ => [235, 215, 250], // dezentes Violett-Weiß
                };
                let twinkle_phase = if can_twinkle && idx % 3 == 0 {
                    (((h2 >> 8) & 0xFFFF) as f32 / 65535.0) * std::f32::consts::TAU
                } else {
                    0.0
                };
                let r_jitter = 0.85 + (((h2 >> 24) & 0xFF) as f32 / 255.0) * 0.35;
                self.stars.push(BackgroundStar {
                    nx,
                    ny,
                    speed,
                    radius: radius * r_jitter,
                    rgb,
                    base_alpha,
                    twinkle_phase,
                });
            }
        }
    }

    #[must_use]
    pub(super) fn star_color(star: &BackgroundStar, time: f64) -> Color32 {
        let alpha = if star.twinkle_phase > 0.0 {
            let wave = ((time as f32) * 1.6 + star.twinkle_phase).sin();
            let factor = 0.72 + 0.28 * (wave * 0.5 + 0.5);
            ((f32::from(star.base_alpha)) * factor).clamp(20.0, 255.0) as u8
        } else {
            star.base_alpha
        };
        Color32::from_rgba_unmultiplied(star.rgb[0], star.rgb[1], star.rgb[2], alpha)
    }
}

/// Gecachte Voronoi-Einfluss-Polygone für politische Grenzen (M130: Neuberechnung nur bei Besitz-/Sichtwechsel).
#[derive(Debug, Clone)]
pub(super) struct CachedTerritoryPolygon {
    pub(super) owner: EmpireId,
    pub(super) world_points: Vec<Pos2>,
}

#[derive(Debug, Clone, Default)]
pub(super) struct BorderCache {
    seed: u64,
    fingerprint: Vec<(SystemId, EmpireId)>,
    pub(super) polygons: Vec<CachedTerritoryPolygon>,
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
        self.polygons.clear();

        for (idx, &(_sys_id, owner, center)) in sites.iter().enumerate() {
            let mut pts = Vec::with_capacity(TERRITORY_SEGMENTS);
            for seg in 0..TERRITORY_SEGMENTS {
                let angle = (seg as f32 / TERRITORY_SEGMENTS as f32) * std::f32::consts::TAU;
                let dir = Vec2::new(angle.cos(), angle.sin());
                let mut max_r = TERRITORY_RADIUS_WORLD;
                // Voronoi-Clipping gegen fremde Nachbar-Territorien
                for (o_idx, &(_, other_owner, other_pos)) in sites.iter().enumerate() {
                    if o_idx == idx || other_owner == owner {
                        continue;
                    }
                    let delta = other_pos - center;
                    let proj = delta.x * dir.x + delta.y * dir.y;
                    if proj > 0.001 {
                        let dist_sq = delta.length_sq();
                        let half_plane_t = (dist_sq * 0.5) / proj - 4.0;
                        if half_plane_t < max_r {
                            max_r = half_plane_t.max(18.0);
                        }
                    }
                }
                pts.push(Pos2::new(
                    center.x + dir.x * max_r,
                    center.y + dir.y * max_r,
                ));
            }
            self.polygons.push(CachedTerritoryPolygon {
                owner,
                world_points: pts,
            });
        }
    }
}

/// Kamera-Zustand für die 2D-Sternenkarte (reiner UI-State).
#[derive(Debug, Clone)]
pub struct StarmapCamera {
    /// Welt-Mittelpunkt, der in der Mitte des Viewports angezeigt wird.
    pub center: Pos2,
    /// Zoom-Faktor (Pixel pro Galaxie-Einheit).
    pub zoom: f32,
    /// Aktive Karten-Linse (M130).
    pub lens: MapLens,
    /// Ziel-Mittelpunkt für sanftes Kamera-Gleiten (M135).
    target_center: Option<Pos2>,
    /// Ziel-Zoom für sanftes Zoomen (M135).
    target_zoom: Option<f32>,
    /// Ob die Kamera bereits initial auf die Galaxie eingepasst wurde.
    initialized: bool,
    /// Gecachte politische Einfluss-Zonen (M130).
    pub(super) border_cache: BorderCache,
    /// Gecachtes 3-Ebenen-Parallax-Sternenfeld (M135).
    pub(super) starfield_cache: StarfieldCache,
}

impl Default for StarmapCamera {
    fn default() -> Self {
        Self {
            center: Pos2::ZERO,
            zoom: 1.0,
            lens: MapLens::Standard,
            target_center: None,
            target_zoom: None,
            initialized: false,
            border_cache: BorderCache::default(),
            starfield_cache: StarfieldCache::default(),
        }
    }
}

impl StarmapCamera {
    /// Markiert die Kamera zum erneuten automatischen Einpassen auf die Galaxie (bei neuem/geladenem Spiel).
    pub fn reset(&mut self) {
        self.initialized = false;
        self.target_center = None;
        self.target_zoom = None;
    }

    /// Bricht laufende Kamera-Übergänge ab (z. B. sobald der Spieler manuell zieht/zoomt).
    pub fn cancel_animation(&mut self) {
        self.target_center = None;
        self.target_zoom = None;
    }

    /// Startet ein sanftes Gleiten zur angegebenen Weltkoordinate (M135).
    pub fn pan_to(&mut self, world_pos: Pos2) {
        self.target_center = Some(world_pos);
    }

    /// Startet ein sanftes Gleiten auf ein bestimmtes Sternensystem (M135).
    pub fn focus_on_system(&mut self, galaxy: &Galaxy, system_id: SystemId) {
        if let Some(sys) = galaxy.system(system_id) {
            self.target_center = Some(Pos2::new(sys.x, sys.y));
        }
    }

    /// Gleitet sanft zurück auf die Gesamtansicht der Galaxie (M135).
    pub fn smooth_fit_to_galaxy(&mut self, galaxy: &Galaxy, rect: Rect) {
        self.target_center = Some(Pos2::new(galaxy.width * 0.5, galaxy.height * 0.5));
        self.target_zoom = Some(Self::fit_zoom(galaxy, rect));
    }

    /// Mindest-Zoom: so klein, dass die Galaxie (mit Padding) in die Fensterhöhe
    /// oder -breite passt. Darunter darf nicht rausgezoomt werden.
    pub(super) fn fit_zoom(galaxy: &Galaxy, rect: Rect) -> f32 {
        let pad = 40.0;
        let avail_w = (rect.width() - pad * 2.0).max(100.0);
        let avail_h = (rect.height() - pad * 2.0).max(100.0);
        let zoom_x = avail_w / galaxy.width.max(1.0);
        let zoom_y = avail_h / galaxy.height.max(1.0);
        zoom_x.min(zoom_y).clamp(f32::EPSILON, MAX_ZOOM)
    }

    /// Zoomt unmittelbar um den angegebenen Faktor um das aktuelle Kamera-Zentrum.
    #[cfg(test)]
    pub fn zoom_by(&mut self, factor: f32, galaxy: &Galaxy, rect: Rect) {
        let min_zoom = Self::fit_zoom(galaxy, rect);
        self.zoom = (self.zoom * factor).clamp(min_zoom, MAX_ZOOM);
        self.target_zoom = None;
    }

    /// Startet einen sanften Zoom-Übergang um den angegebenen Faktor (M135).
    pub fn smooth_zoom_by(&mut self, factor: f32, galaxy: &Galaxy, rect: Rect) {
        let min_zoom = Self::fit_zoom(galaxy, rect);
        let base_zoom = self.target_zoom.unwrap_or(self.zoom);
        self.target_zoom = Some((base_zoom * factor).clamp(min_zoom, MAX_ZOOM));
    }

    pub(super) fn is_initialized(&self) -> bool {
        self.initialized
    }

    pub(super) fn fit_to_galaxy(&mut self, galaxy: &Galaxy, rect: Rect) {
        self.center = Pos2::new(galaxy.width * 0.5, galaxy.height * 0.5);
        self.zoom = Self::fit_zoom(galaxy, rect);
        self.target_center = None;
        self.target_zoom = None;
        self.initialized = true;
    }

    /// Führt einen Framerate-unabhängigen Lerp-Schritt aus. Gibt `true` zurück,
    /// solange die Kamera noch in Bewegung ist.
    pub fn update_animation(&mut self, dt: f32, galaxy: &Galaxy, rect: Rect) -> bool {
        let clamped_dt = dt.clamp(0.0, 0.1);
        let alpha = 1.0 - (-CAMERA_LERP_SPEED * clamped_dt).exp();
        let mut animating = false;

        if let Some(target_z) = self.target_zoom {
            let min_zoom = Self::fit_zoom(galaxy, rect);
            let clamped_target = target_z.clamp(min_zoom, MAX_ZOOM);
            let diff = clamped_target - self.zoom;
            if diff.abs() <= CAMERA_ZOOM_EPSILON {
                self.zoom = clamped_target;
                self.target_zoom = None;
            } else {
                self.zoom += diff * alpha;
                animating = true;
            }
        }

        if let Some(target_c) = self.target_center {
            let clamped_target = self.clamped_pos(target_c, galaxy, rect);
            let delta = clamped_target - self.center;
            if delta.length() <= CAMERA_POS_EPSILON {
                self.center = clamped_target;
                self.target_center = None;
            } else {
                self.center += delta * alpha;
                animating = true;
            }
        }

        animating
    }

    fn clamped_pos(&self, pos: Pos2, galaxy: &Galaxy, rect: Rect) -> Pos2 {
        let half_w = rect.width() / (2.0 * self.zoom);
        let half_h = rect.height() / (2.0 * self.zoom);
        let slack_w = 0.4 * half_w;
        let slack_h = 0.4 * half_h;
        let min_cx = half_w - slack_w;
        let max_cx = galaxy.width - half_w + slack_w;
        let x = if min_cx <= max_cx {
            pos.x.clamp(min_cx, max_cx)
        } else {
            galaxy.width * 0.5
        };
        let min_cy = half_h - slack_h;
        let max_cy = galaxy.height - half_h + slack_h;
        let y = if min_cy <= max_cy {
            pos.y.clamp(min_cy, max_cy)
        } else {
            galaxy.height * 0.5
        };
        Pos2::new(x, y)
    }

    /// Begrenzt die Kamera so, dass die Galaxie den sichtbaren Bereich immer
    /// weitgehend abdeckt und nie ganz aus dem Bild rutscht.
    pub fn clamp_center(&mut self, galaxy: &Galaxy, rect: Rect) {
        self.center = self.clamped_pos(self.center, galaxy, rect);
    }

    pub(super) fn world_to_screen(&self, world: Pos2, rect: Rect) -> Pos2 {
        let screen_center = rect.center();
        let delta = (world - self.center) * self.zoom;
        screen_center + delta
    }

    pub(super) fn screen_to_world(&self, screen: Pos2, rect: Rect) -> Pos2 {
        let screen_center = rect.center();
        self.center + (screen - screen_center) / self.zoom
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m135_starfield_cache_is_deterministic_three_layers_and_seed_dependent() {
        let mut cache_a = StarfieldCache::default();
        cache_a.ensure_updated(12345);
        assert_eq!(cache_a.stars.len(), 85 + 55 + 28);

        // 3 unterschiedliche Parallax-Geschwindigkeiten
        let mut speeds: Vec<u32> = cache_a
            .stars
            .iter()
            .map(|s| (s.speed * 100.0).round() as u32)
            .collect();
        speeds.sort_unstable();
        speeds.dedup();
        assert_eq!(speeds.len(), 3);

        // Identischer Seed liefert identische Sterne
        let mut cache_b = StarfieldCache::default();
        cache_b.ensure_updated(12345);
        assert_eq!(cache_a.stars[0].nx, cache_b.stars[0].nx);
        assert_eq!(cache_a.stars[0].ny, cache_b.stars[0].ny);

        // Anderer Seed liefert andere Sternverteilung
        let mut cache_c = StarfieldCache::default();
        cache_c.ensure_updated(99999);
        assert_ne!(cache_a.stars[0].nx, cache_c.stars[0].nx);
    }

    #[test]
    fn m135_camera_smooth_lerp_converges_and_can_be_cancelled() {
        let galaxy = Galaxy::generate(42, 16);
        let viewport = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0));
        let mut cam = StarmapCamera::default();
        cam.fit_to_galaxy(&galaxy, viewport);

        // Hineinzoomen, damit Ziel-System echte Pan-Distanz hat
        cam.zoom_by(2.2, &galaxy, viewport);
        let target_sys = &galaxy.systems[0];
        let target_pos = Pos2::new(target_sys.x, target_sys.y);
        cam.center = Pos2::new(galaxy.width * 0.5, galaxy.height * 0.5);
        cam.focus_on_system(&galaxy, target_sys.id);

        // Erster Lerp-Schritt bewegt sich Richtung Ziel, springt aber nicht sofort
        let start_dist = cam.center.distance(target_pos);
        let still_anim = cam.update_animation(0.016, &galaxy, viewport);
        if start_dist > CAMERA_POS_EPSILON {
            assert!(still_anim);
            assert!(cam.center.distance(target_pos) < start_dist);
        }

        // Nach ausreichend vielen Schritten rastet die Kamera exakt ein und stoppt
        let mut running = true;
        for _ in 0..120 {
            running = cam.update_animation(0.033, &galaxy, viewport);
            if !running {
                break;
            }
        }
        assert!(!running);

        // Manuelles Abbrechen stoppt laufende Zoom-/Pan-Animation sofort
        cam.smooth_zoom_by(1.5, &galaxy, viewport);
        cam.pan_to(Pos2::new(galaxy.width * 0.25, galaxy.height * 0.25));
        cam.cancel_animation();
        assert!(!cam.update_animation(0.016, &galaxy, viewport));
    }

    #[test]
    fn m135_camera_preserves_state_when_initialized() {
        let galaxy = Galaxy::generate(77, 12);
        let viewport = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0));
        let mut cam = StarmapCamera::default();
        cam.fit_to_galaxy(&galaxy, viewport);
        cam.zoom_by(1.8, &galaxy, viewport);
        cam.center = Pos2::new(galaxy.width * 0.35, galaxy.height * 0.6);
        cam.clamp_center(&galaxy, viewport);

        let saved_center = cam.center;
        let saved_zoom = cam.zoom;

        // Simuliert Rückkehr aus System-/Planeten-Screen: Kamera bleibt initialisiert & unverändert
        assert!(cam.is_initialized());
        let anim = cam.update_animation(0.016, &galaxy, viewport);
        assert!(!anim);
        assert_eq!(cam.center, saved_center);
        assert_eq!(cam.zoom, saved_zoom);
    }
}
