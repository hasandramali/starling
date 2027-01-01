//! Optional client utilities. All start disabled and leave the player's video options intact.
use serde::{Deserialize, Serialize};

/// Discriminants are persisted in the settings array: append variants without reordering them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Utility {
    Fullbright,
    Zoom,
    NoBob,
    NoHurtCam,
    NoFov,
    NoFog,
    NoWeather,
    NoNausea,
    AntiBlind,
    Freecam,
    BlockFinder,
    ChunkBorders,
    Hitboxes,
    NoVignette,
    PlayerEsp,
    AirBlock,
}

impl Utility {
    pub const ALL: [Self; 16] = [
        Self::Fullbright,
        Self::Zoom,
        Self::NoBob,
        Self::NoHurtCam,
        Self::NoFov,
        Self::NoFog,
        Self::NoWeather,
        Self::NoNausea,
        Self::AntiBlind,
        Self::Freecam,
        Self::BlockFinder,
        Self::ChunkBorders,
        Self::Hitboxes,
        Self::NoVignette,
        Self::PlayerEsp,
        Self::AirBlock,
    ];

    /// Stable touch action token and translation keys for the utility and its description.
    pub fn metadata(self) -> (&'static str, &'static str, &'static str) {
        [
            (
                "utility:fullbright",
                "starling.utility.fullbright",
                "starling.utility.fullbright_hint",
            ),
            (
                "utility:zoom",
                "starling.utility.zoom",
                "starling.utility.zoom_hint",
            ),
            (
                "utility:no_bob",
                "starling.utility.no_bob",
                "starling.utility.no_bob_hint",
            ),
            (
                "utility:no_hurt_cam",
                "starling.utility.no_hurt_cam",
                "starling.utility.no_hurt_cam_hint",
            ),
            (
                "utility:no_fov",
                "starling.utility.no_fov",
                "starling.utility.no_fov_hint",
            ),
            (
                "utility:no_fog",
                "starling.utility.no_fog",
                "starling.utility.no_fog_hint",
            ),
            (
                "utility:no_weather",
                "starling.utility.no_weather",
                "starling.utility.no_weather_hint",
            ),
            (
                "utility:no_nausea",
                "starling.utility.no_nausea",
                "starling.utility.no_nausea_hint",
            ),
            (
                "utility:anti_blind",
                "starling.utility.anti_blind",
                "starling.utility.anti_blind_hint",
            ),
            (
                "utility:freecam",
                "starling.utility.freecam",
                "starling.utility.freecam_hint",
            ),
            (
                "utility:block_finder",
                "starling.utility.block_finder",
                "starling.utility.block_finder_hint",
            ),
            (
                "utility:chunk_borders",
                "starling.utility.chunk_borders",
                "starling.utility.chunk_borders_hint",
            ),
            (
                "utility:hitboxes",
                "starling.utility.hitboxes",
                "starling.utility.hitboxes_hint",
            ),
            (
                "utility:no_vignette",
                "starling.utility.no_vignette",
                "starling.utility.no_vignette_hint",
            ),
            (
                "utility:player_esp",
                "starling.utility.player_esp",
                "starling.utility.player_esp_hint",
            ),
            (
                "utility:airblock",
                "starling.utility.airblock",
                "starling.utility.airblock_hint",
            ),
        ][self as usize]
    }

    pub fn from_token(token: &str) -> Option<Self> {
        if !token.starts_with("utility:") {
            return None;
        }
        Self::ALL
            .into_iter()
            .find(|kind| kind.metadata().0 == token)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Toggle {
    enabled: bool,
    binding: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Utilities {
    toggles: Vec<Toggle>,
    pub finder: FinderOptions,
    freecam_speed_level: u8,
}

impl Default for Utilities {
    fn default() -> Self {
        Self {
            toggles: vec![Toggle::default(); Utility::ALL.len()],
            finder: FinderOptions::default(),
            freecam_speed_level: 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UtilityOption {
    Radius,
    Targets,
    Containers,
    Ores,
    Shape,
    ThroughWalls,
    Tracers,
    Limit,
    Refresh,
    Height,
    Color,
    CenterCamera,
    FreecamSpeed,
    Rescan,
}
impl UtilityOption {
    pub const ALL: [Self; 14] = [
        Self::FreecamSpeed,
        Self::Radius,
        Self::Targets,
        Self::Containers,
        Self::Ores,
        Self::Shape,
        Self::ThroughWalls,
        Self::Tracers,
        Self::Limit,
        Self::Refresh,
        Self::Height,
        Self::Color,
        Self::CenterCamera,
        Self::Rescan,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Radius => "starling.finder.radius",
            Self::Targets => "starling.finder.targets",
            Self::Containers => "starling.finder.containers",
            Self::Ores => "starling.finder.ores",
            Self::Shape => "starling.finder.shape",
            Self::ThroughWalls => "starling.finder.through_walls",
            Self::Tracers => "starling.finder.tracers",
            Self::Limit => "starling.finder.limit",
            Self::Refresh => "starling.finder.refresh",
            Self::Height => "starling.finder.height",
            Self::Color => "starling.finder.color",
            Self::CenterCamera => "starling.finder.center_camera",
            Self::FreecamSpeed => "starling.utility.freecam_speed",
            Self::Rescan => "starling.finder.rescan",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FinderOptions {
    pub targets: String,
    radius: u16,
    pub sphere: bool,
    pub through_walls: bool,
    pub tracers: bool,
    limit_level: u8,
    refresh_level: u8,
    pub height: u8,
    pub color: u8,
    pub center_camera: bool,
}
impl Default for FinderOptions {
    fn default() -> Self {
        Self {
            targets: "*chest,*barrel,*shulker_box".into(),
            radius: 32,
            sphere: true,
            through_walls: true,
            tracers: false,
            limit_level: 1,
            refresh_level: 0,
            height: 0,
            color: 0,
            center_camera: false,
        }
    }
}
impl FinderOptions {
    /// Replace the previous built-in preset; preserve every custom target list.
    pub fn refresh_builtin_profile(&mut self) {
        let compact: String = self
            .targets
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        if matches!(
            compact.as_str(),
            "*_ore,*ancient_debris" | "*ore,*ancient_debris"
        ) {
            self.change(UtilityOption::Ores);
        }
    }
    /// Semantic colours take priority over the general outline colour, regardless of filter.
    pub fn special_color(name: &str) -> Option<u32> {
        let path = name.rsplit(':').next().unwrap_or(name);
        if path == "spawner" || path == "trial_spawner" {
            Some(0xffaa44ff)
        } else if path.ends_with("ancient_debris") {
            Some(0xffff66cc)
        } else if path == "end_portal" || path == "end_portal_frame" {
            Some(0xffff8800)
        } else if path.ends_with("chest")
            || path.ends_with("barrel")
            || path.ends_with("shulker_box")
            || matches!(
                path,
                "decorated_pot"
                    | "chiseled_bookshelf"
                    | "brewing_stand"
                    | "hopper"
                    | "dispenser"
                    | "dropper"
                    | "furnace"
                    | "blast_furnace"
                    | "smoker"
                    | "crafter"
            )
        {
            Some(0xff66ff66)
        } else {
            None
        }
    }
    pub fn radius(&self) -> i32 {
        i32::from(self.radius.clamp(8, 128))
    }
    pub fn limit(&self) -> usize {
        [128, 256, 512, 1024][usize::from(self.limit_level % 4)]
    }
    pub fn refresh_seconds(&self) -> u64 {
        [2, 5, 10][usize::from(self.refresh_level % 3)]
    }
    pub fn argb(&self) -> u32 {
        [0xff00e5ff, 0xffffcc00, 0xffff66cc, 0xff66ff66][usize::from(self.color % 4)]
    }
    pub fn change(&mut self, option: UtilityOption) {
        match option {
            UtilityOption::Radius => {
                self.radius = [8, 16, 32, 48, 64, 96, 128]
                    .into_iter()
                    .find(|&r| r > self.radius)
                    .unwrap_or(8)
            }
            UtilityOption::Containers => self.targets = "*chest,*barrel,*shulker_box".into(),
            UtilityOption::Ores => self.targets = "*chest,*barrel,*shulker_box,spawner,trial_spawner,*ancient_debris,end_portal,end_portal_frame,decorated_pot,chiseled_bookshelf,brewing_stand,smoker,hopper,dispenser,dropper,*furnace,crafter".into(),
            UtilityOption::Shape => self.sphere ^= true,
            UtilityOption::ThroughWalls => self.through_walls ^= true,
            UtilityOption::Tracers => self.tracers ^= true,
            UtilityOption::Limit => self.limit_level = (self.limit_level % 4 + 1) % 4,
            UtilityOption::Refresh => self.refresh_level = (self.refresh_level % 3 + 1) % 3,
            UtilityOption::Height => self.height = (self.height % 3 + 1) % 3,
            UtilityOption::Color => self.color = (self.color % 4 + 1) % 4,
            UtilityOption::CenterCamera => self.center_camera ^= true,
            _ => {}
        }
    }
    /// A comma/space-separated block ID filter. `*` matches any substring, including an empty one.
    /// Unqualified selectors match the path in any namespace; qualified selectors match the full ID.
    pub fn matches_name(&self, name: &str) -> bool {
        self.targets
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter(|p| !p.is_empty())
            .any(|pattern| {
                let name = if pattern.contains(':') {
                    name
                } else {
                    name.rsplit(':').next().unwrap_or(name)
                };
                wildcard(pattern, name)
            })
    }
    pub fn accepts(&self, origin: [i32; 3], point: [i32; 3]) -> bool {
        let delta: [i64; 3] = std::array::from_fn(|i| i64::from(point[i]) - i64::from(origin[i]));
        let r = i64::from(self.radius());
        delta.iter().all(|d| d.abs() <= r)
            && (!self.sphere || delta.iter().map(|d| d * d).sum::<i64>() <= r * r)
            && match self.height % 3 {
                1 => delta[1] <= 0,
                2 => delta[1] >= 0,
                _ => true,
            }
    }
}
fn wildcard(pattern: &str, name: &str) -> bool {
    // Greedy glob with a remembered star: no recursion or per-match allocation.
    let (p, n) = (pattern.as_bytes(), name.as_bytes());
    let (mut i, mut j, mut star, mut retry) = (0, 0, None, 0);
    while j < n.len() {
        if i < p.len() && p[i] == n[j] {
            i += 1;
            j += 1;
        } else if i < p.len() && p[i] == b'*' {
            star = Some(i);
            i += 1;
            retry = j;
        } else if let Some(at) = star {
            retry += 1;
            j = retry;
            i = at + 1;
        } else {
            return false;
        }
    }
    while i < p.len() && p[i] == b'*' {
        i += 1;
    }
    i == p.len()
}

impl Utilities {
    pub fn enabled(&self, kind: Utility) -> bool {
        self.toggles
            .get(kind as usize)
            .is_some_and(|toggle| toggle.enabled)
    }

    pub fn toggle(&mut self, kind: Utility) {
        self.toggles
            .resize_with(Utility::ALL.len(), Toggle::default);
        self.toggles[kind as usize].enabled ^= true;
    }

    pub fn binding(&self, kind: Utility) -> Option<&str> {
        self.toggles
            .get(kind as usize)
            .and_then(|toggle| toggle.binding.as_deref())
    }

    /// Bind one keyboard key, clearing another utility's use of the same key. `None` unbinds.
    pub fn bind(&mut self, kind: Utility, key: Option<&str>) {
        if let Some(key) = key {
            for toggle in &mut self.toggles {
                if toggle.binding.as_deref() == Some(key) {
                    toggle.binding = None;
                }
            }
        }
        self.toggles
            .resize_with(Utility::ALL.len(), Toggle::default);
        self.toggles[kind as usize].binding = key.map(str::to_owned);
    }

    pub fn bound(&self, key: &str) -> Option<Utility> {
        Utility::ALL
            .into_iter()
            .find(|&kind| self.binding(kind) == Some(key))
    }

    /// Resolve a dedicated utility button or a keyboard token bound to a utility.
    pub fn action(&self, token: &str) -> Option<Utility> {
        Utility::from_token(token).or_else(|| self.bound(token))
    }

    pub fn freecam_speed(&self) -> f64 {
        [1.0, 3.0, 6.0, 12.0, 24.0][usize::from(self.freecam_speed_level % 5)]
    }
    pub fn cycle_freecam_speed(&mut self) {
        self.freecam_speed_level = (self.freecam_speed_level % 5 + 1) % 5;
    }
}

/// Cells beneath the feet now and one movement tick ahead. Jumping only raises the
/// placement layer once the feet clear the next block's top, avoiding self-intersection.
/// Axis neighbours precede the diagonal to keep diagonal bridges connected.
/// Prediction is capped below one block and never changes vertical movement.
pub fn airblock_targets(position: [f64; 3], velocity: [f64; 3]) -> Option<[[i32; 3]; 4]> {
    if !position.into_iter().chain(velocity).all(f64::is_finite) {
        return None;
    }
    let y = sunrise_core::mth::floor(position[1]).checked_sub(1)?;
    let cell = |x, z| [sunrise_core::mth::floor(x), y, sunrise_core::mth::floor(z)];
    let next_x = position[0] + velocity[0].clamp(-0.45, 0.45);
    let next_z = position[2] + velocity[2].clamp(-0.45, 0.45);
    Some([
        cell(position[0], position[2]),
        cell(next_x, position[2]),
        cell(position[0], next_z),
        cell(next_x, next_z),
    ])
}

/// Fast camera magnification easing; releasing the hold returns to the exact unzoomed FOV.
/// The interpolation weight is bounded so a frame hitch never overshoots either endpoint.
pub fn smooth_zoom(progress: f32, held: bool, dt: f32) -> f32 {
    let target = f32::from(held);
    let rate = (dt * 22.0).clamp(0.0, 22.0);
    // Stay gradual even below 22 FPS instead of snapping when dt * rate reaches one.
    let next = progress + (target - progress) * rate / (1.0 + rate);
    if (next - target).abs() < 0.001 {
        target
    } else {
        next
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bridge_targets_follow_edges_and_only_climb_after_feet_clear_the_block() {
        assert_eq!(
            airblock_targets([0.85, 64.0, 0.5], [0.2, 0.0, 0.0]),
            Some([[0, 63, 0], [1, 63, 0], [0, 63, 0], [1, 63, 0]])
        );
        assert_eq!(
            airblock_targets([-0.85, 64.0, -0.5], [-0.2, 0.0, 0.0]),
            Some([[-1, 63, -1], [-2, 63, -1], [-1, 63, -1], [-2, 63, -1]])
        );
        assert_eq!(
            airblock_targets([0.5, 64.99, 0.5], [0.0, 0.2, 0.0]),
            Some([[0, 63, 0]; 4])
        );
        assert_eq!(
            airblock_targets([0.5, 65.01, 0.5], [0.0, -0.1, 0.0]),
            Some([[0, 64, 0]; 4])
        );
        assert_eq!(
            airblock_targets([0.5, -63.01, 0.5], [0.0; 3]),
            Some([[0, -65, 0]; 4])
        );
        assert_eq!(
            airblock_targets([0.5, 64.0, 0.5], [100.0, 0.0, 100.0]),
            Some([[0, 63, 0]; 4])
        );
        assert_eq!(
            airblock_targets([0.85, 64.0, 0.85], [0.2, 0.0, 0.2]),
            Some([[0, 63, 0], [1, 63, 0], [0, 63, 1], [1, 63, 1]])
        );
        assert!(airblock_targets([f64::NAN, 64.0, 0.5], [0.0; 3]).is_none());
    }

    #[test]
    fn held_zoom_eases_in_and_returns_fully_on_release() {
        let mut progress = smooth_zoom(0.0, true, 1.0 / 60.0);
        assert!(progress > 0.0 && progress < 1.0);
        for _ in 0..30 {
            progress = smooth_zoom(progress, true, 1.0 / 60.0);
        }
        assert_eq!(progress, 1.0);
        progress = smooth_zoom(progress, false, 1.0 / 60.0);
        assert!(progress > 0.0 && progress < 1.0);
        for _ in 0..30 {
            progress = smooth_zoom(progress, false, 1.0 / 60.0);
        }
        assert_eq!(progress, 0.0);
        assert!(smooth_zoom(0.0, true, 0.1) < 1.0);
        assert!(smooth_zoom(0.0, true, 2.0) < 1.0);
    }

    #[test]
    fn finder_selectors_and_radius_respect_namespace_height_and_shape() {
        assert!(wildcard("*ore", "oreore"));
        assert!(wildcard("a*b*c", "abbc"));
        assert!(!wildcard("a*b*c", "abcx"));
        assert_eq!(
            FinderOptions::special_color("minecraft:spawner"),
            Some(0xffaa44ff)
        );
        assert_eq!(
            FinderOptions::special_color("minecraft:ancient_debris"),
            Some(0xffff66cc)
        );
        assert_eq!(
            FinderOptions::special_color("minecraft:ender_chest"),
            Some(0xff66ff66)
        );
        assert_eq!(
            FinderOptions::special_color("minecraft:end_portal"),
            Some(0xffff8800)
        );
        assert_eq!(FinderOptions::special_color("minecraft:diamond_ore"), None);
        let mut finder = FinderOptions::default();
        finder.targets = "*_ore, *ancient_debris".into();
        finder.refresh_builtin_profile();
        assert!(!finder.matches_name("minecraft:diamond_ore"));
        assert!(finder.matches_name("minecraft:spawner"));
        assert!(finder.matches_name("minecraft:ender_chest"));
        assert!(finder.matches_name("minecraft:ender_chest"));
        assert!(!finder.matches_name("minecraft:stone"));
        finder.targets = "example:crystal, *_ore".into();
        assert!(finder.matches_name("example:crystal"));
        assert!(!finder.matches_name("other:crystal"));
        assert!(finder.matches_name("other:tin_ore"));
        assert!(finder.accepts([0, 0, 0], [32, 0, 0]));
        assert!(!finder.accepts([0, 0, 0], [32, 1, 0]));
        finder.sphere = false;
        assert!(finder.accepts([0, 0, 0], [32, 1, 0]));
        finder.height = 1;
        assert!(!finder.accepts([0, 0, 0], [0, 1, 0]));
        let mut saved = serde_json::to_value(Utilities::default()).unwrap();
        saved["toggles"].as_array_mut().unwrap().truncate(9);
        let mut restored: Utilities = serde_json::from_value(saved).unwrap();
        assert!(!restored.enabled(Utility::Freecam));
        restored.toggle(Utility::Freecam);
        assert!(restored.enabled(Utility::Freecam));
    }

    #[test]
    fn utility_bindings_move_without_changing_enabled_state_and_roundtrip() {
        let mut settings = Utilities::default();
        assert!(Utility::ALL.into_iter().all(|kind| !settings.enabled(kind)));
        settings.toggle(Utility::Fullbright);
        settings.bind(Utility::Fullbright, Some("key.keyboard.f6"));
        settings.bind(Utility::Zoom, Some("key.keyboard.f6"));
        assert_eq!(settings.bound("key.keyboard.f6"), Some(Utility::Zoom));
        assert_eq!(settings.action("key.keyboard.f6"), Some(Utility::Zoom));
        assert_eq!(
            settings.action("utility:fullbright"),
            Some(Utility::Fullbright)
        );
        assert_eq!(settings.binding(Utility::Fullbright), None);
        assert!(settings.enabled(Utility::Fullbright));
        let saved = serde_json::to_string(&settings).unwrap();
        let mut restored: Utilities = serde_json::from_str(&saved).unwrap();
        assert_eq!(restored.bound("key.keyboard.f6"), Some(Utility::Zoom));
        restored.bind(Utility::Zoom, None);
        assert_eq!(restored.bound("key.keyboard.f6"), None);
        assert!(restored.enabled(Utility::Fullbright));
    }
}
