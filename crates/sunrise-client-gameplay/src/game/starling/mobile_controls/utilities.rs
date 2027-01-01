//! Android's opt-in camera and loaded-block overlays. Neither writes the world or teleports a player.
use super::*;
use sunrise_client::android_controls::utilities::FinderOptions;
use sunrise_client::camera::Camera;
use sunrise_client::gizmos::{Gizmos, Line};
use sunrise_world::registry::BlockStateId;

pub(super) struct Freecam {
    position: [f64; 3],
    yaw: f32,
    pitch: f32,
    dimension: &'static str,
}

/// Incremental section walk; the heap retains only the nearest configured number of matches.
#[derive(Default)]
pub(super) struct Finder {
    options: Option<FinderOptions>,
    dimension: &'static str,
    origin: [i32; 3],
    low: [i32; 3],
    span: [usize; 3],
    cursor: usize,
    total: usize,
    registry: usize,
    mask: Vec<bool>,
    colors: Vec<Option<u32>>,
    // ORDER: farthest distance first; coordinates break ties deterministically.
    pending: std::collections::BinaryHeap<(i64, [i32; 3])>,
    matches: Vec<[i32; 3]>,
    completed: Option<Instant>,
}
impl Finder {
    pub(super) fn invalidate(&mut self) {
        self.options = None;
    }
}

impl crate::game::ClientGame<'_> {
    /// A mouse uses the same hub hit testing and scrolling as a direct touch. The reserved
    /// finger owns a whole click, including its release if the click closes the overlay.
    pub(in crate::game) fn mobile_hub_mouse(
        &mut self,
        lp: &mut crate::game::ClientTurn,
        events: &dyn super::super::event_loop::EventLoopCtl,
        id: WindowId,
        event: &WindowEvent,
    ) -> bool {
        let open = self.client.mobile.ui.floating_menu;
        let held = self.client.mobile.hub_mouse_down;
        let opening = !open
            && !held
            && self.client.mobile.ui.hub_visible
            && matches!(
                event,
                WindowEvent::MouseInput {
                    button: MouseButton::Left,
                    state: ElementState::Pressed,
                    ..
                }
            );
        if self.client.mobile.controls.editor.is_some()
            || matches!(event, WindowEvent::Focused(false))
        {
            self.client.mobile.hub_mouse_down = false;
            if held {
                self.client.mobile.ui.cancel();
                self.client.mobile.ui.floating_drag = None;
            }
            return held
                && matches!(
                    event,
                    WindowEvent::MouseInput {
                        state: ElementState::Released,
                        ..
                    }
                );
        }
        if !open && !held && !opening {
            return false;
        }
        let Some(b) = self.gui_batch() else {
            return false;
        };
        let (device_id, phase) = match event {
            WindowEvent::CursorMoved {
                device_id,
                position,
            } => {
                self.client.cursor =
                    self.interface_point([position.x as f32, position.y as f32], b.scale);
                if !held {
                    return true;
                }
                (*device_id, TouchPhase::Moved)
            }
            WindowEvent::MouseInput {
                device_id,
                button: MouseButton::Left,
                state,
                ..
            } => {
                let down = *state == ElementState::Pressed;
                if !opening {
                    self.client.mobile.hub_mouse_down = down;
                }
                (
                    *device_id,
                    if down {
                        TouchPhase::Started
                    } else {
                        TouchPhase::Ended
                    },
                )
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let amount = match delta {
                    MouseScrollDelta::LineDelta(_, y) => *y * 30.0,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / b.scale,
                };
                let ui = &mut self.client.mobile.ui;
                ui.hub_scroll =
                    (ui.hub_scroll - amount).clamp(0.0, ui.hub_max_scroll.get().max(0.0));
                return true;
            }
            WindowEvent::MouseInput { .. } => return true,
            _ => return false,
        };
        let location = self.interface_window_point(self.client.cursor, b.scale);
        if opening {
            let mut hit = HudBatch::new(self.touch_size(), self.client.settings.gui_scale_inputs());
            let insets = self.button_safe_insets(&hit);
            let area = hud_room::HudArea::begin(&mut hit, insets);
            let point = area.local_point([location.x as f32, location.y as f32], hit.scale);
            let on_button = self.client.mobile.ui.floating_button_hit(
                &mut hit,
                &self.client.gui.atlas,
                point,
                &self.client.mobile.controls.settings,
            );
            area.finish(&mut hit);
            if !on_button {
                return false;
            }
        }
        let touch = Touch {
            device_id,
            phase,
            location,
            force: None,
            id: u64::MAX - 17,
        };
        match self.android_aux_touch(lp, &touch, events, id) {
            Ok(handled) => {
                if opening {
                    self.client.mobile.hub_mouse_down = handled;
                }
                handled || open || held
            }
            Err(error) => {
                log::warn!("Controls mouse: {error}");
                true
            }
        }
    }

    pub(in crate::game) fn mobile_freecam_position(&self) -> Option<[f64; 3]> {
        self.client
            .mobile
            .freecam
            .as_ref()
            .map(|camera| camera.position)
    }

    fn mobile_freecam_start(&mut self, lp: &crate::game::ClientTurn) {
        if self.client.mobile.freecam.is_none() {
            let view = &self.client.view;
            self.client.mobile.freecam = Some(Freecam {
                position: view.position,
                yaw: view.y_rot,
                pitch: view.x_rot,
                dimension: self.common.dimension(&lp.common),
            });
        }
    }

    /// Camera turning consumes look input without changing the body or its network rotation.
    pub(in crate::game) fn mobile_freecam_turn(
        &mut self,
        lp: &crate::game::ClientTurn,
        x: f64,
        y: f64,
    ) -> bool {
        if !self.utility_enabled(Utility::Freecam) || lp.common.pl.player.is_none() {
            return false;
        }
        self.mobile_freecam_start(lp);
        let cam = self.client.mobile.freecam.as_mut().unwrap();
        let rotation =
            crate::game::client_side::perspective::turn_rotation(cam.yaw, cam.pitch, None, x, y);
        if rotation.y_rot.is_finite() && rotation.x_rot.is_finite() {
            cam.yaw = rotation.y_rot;
            cam.pitch = rotation.x_rot;
        }
        true
    }

    /// Override only the rendered camera: chunk streaming continues to follow the body's
    /// `placed_position`, so freecam never requests a second world view from the server.
    pub(in crate::game) fn mobile_freecam_view(
        &mut self,
        lp: &crate::game::ClientTurn,
        view: &mut Camera,
    ) {
        if !self.utility_enabled(Utility::Freecam) || lp.common.pl.player.is_none() {
            return;
        }
        self.mobile_freecam_start(lp);
        if let Some(cam) = &self.client.mobile.freecam {
            view.position = cam.position;
            view.set_rotation(cam.yaw, cam.pitch);
            view.detached = true;
        }
    }

    pub(super) fn mobile_utility_frame(&mut self, lp: &crate::game::ClientTurn, dt: f32) {
        let active = self.client.focused
            && !self.pad_in_menu()
            && !self.pause
            && !self.client.mobile.ui.floating_menu
            && self.client.mobile.controls.editor.is_none();
        if !active {
            self.client.mobile.zoom_sources.clear();
        }
        let held = active && !self.client.mobile.zoom_sources.is_empty();
        self.client.mobile.zoom_progress = sunrise_client::android_controls::utilities::smooth_zoom(
            self.client.mobile.zoom_progress,
            held,
            dt,
        );
        let utilities = &mut self.client.mobile.controls.settings.utilities;
        if utilities.enabled(Utility::Zoom) != held {
            utilities.toggle(Utility::Zoom);
        }
        if lp.common.pl.player.is_none() || self.client.title.0.is_some() {
            if self.utility_enabled(Utility::Freecam) {
                self.mobile_toggle_utility(Utility::Freecam);
            }
            self.client.mobile.freecam = None;
            self.client.mobile.finder = Finder::default();
            return;
        }
        let dimension = self.common.dimension(&lp.common);
        if self
            .client
            .mobile
            .freecam
            .as_ref()
            .is_some_and(|cam| cam.dimension != dimension)
        {
            if self.utility_enabled(Utility::Freecam) {
                self.mobile_toggle_utility(Utility::Freecam);
            }
            self.client.mobile.freecam = None;
        }
        if self.utility_enabled(Utility::Freecam) {
            self.mobile_freecam_start(lp);
            if !self.pad_in_menu() && !self.pause && !self.client.mobile.ui.floating_menu {
                let keys = self.raw_movement_keys(self.touch_move_stick());
                let [left, forward] = keys.direction();
                let speed = self
                    .client
                    .mobile
                    .controls
                    .settings
                    .utilities
                    .freecam_speed()
                    * if keys.sprint { 3.0 } else { 1.0 };
                let cam = self.client.mobile.freecam.as_mut().unwrap();
                let mut axes = Camera::default();
                axes.set_rotation(cam.yaw, cam.pitch);
                let mut movement: [f64; 3] = std::array::from_fn(|i| {
                    f64::from(axes.forwards[i] * forward + axes.left[i] * left)
                });
                movement[1] += f64::from(i32::from(keys.jump) - i32::from(keys.shift));
                let length = sunrise_core::jmath::hypot(
                    sunrise_core::jmath::hypot(movement[0], movement[1]),
                    movement[2],
                )
                .max(1.0);
                for (p, delta) in cam.position.iter_mut().zip(movement) {
                    *p += delta / length * speed * f64::from(dt.min(0.1));
                }
            }
        } else {
            self.client.mobile.freecam = None;
        }
        if !self.utility_enabled(Utility::BlockFinder) {
            if self.client.mobile.finder.options.is_some() {
                self.client.mobile.finder = Finder::default();
            }
            return;
        }
        self.mobile_finder_step(lp);
    }

    fn mobile_finder_step(&mut self, lp: &crate::game::ClientTurn) {
        let options = &self.client.mobile.controls.settings.utilities.finder;
        let position = if options.center_camera {
            self.client.view.position
        } else {
            self.client.view.eye
        };
        let origin = position.map(|v| v.floor() as i32);
        let dimension = self.common.dimension(&lp.common);
        let registry = self.common.pack.assets.registry;
        let registry_key = registry as *const _ as usize;
        let finder = &mut self.client.mobile.finder;
        let changed = finder.options.as_ref() != Some(options)
            || finder.dimension != dimension
            || finder.registry != registry_key;
        let moved = origin
            .iter()
            .zip(finder.origin)
            .any(|(a, b)| (i64::from(*a) - i64::from(b)).abs() >= 8);
        let refresh = finder
            .completed
            .is_some_and(|at| at.elapsed().as_secs() >= options.refresh_seconds());
        if changed || moved || refresh {
            if changed {
                finder.matches.clear();
            }
            if changed || finder.mask.len() != registry.len() {
                finder.mask = (0..registry.len())
                    .map(|id| {
                        registry
                            .state(BlockStateId(id as u32))
                            .is_some_and(|state| options.matches_name(&state.name))
                    })
                    .collect();
            }
            if changed {
                finder.colors = (0..registry.len())
                    .map(|id| {
                        registry
                            .state(BlockStateId(id as u32))
                            .and_then(|state| FinderOptions::special_color(&state.name))
                    })
                    .collect();
            }
            finder.options = Some(options.clone());
            finder.dimension = dimension;
            finder.registry = registry_key;
            finder.origin = origin;
            let r = options.radius();
            let low = [
                origin[0].saturating_sub(r) >> 4,
                origin[1]
                    .saturating_sub(r)
                    .max(lp.common.lv.world.bottom_y())
                    >> 4,
                origin[2].saturating_sub(r) >> 4,
            ];
            let high = [
                origin[0].saturating_add(r) >> 4,
                origin[1]
                    .saturating_add(r)
                    .min(lp.common.lv.world.bottom_y() + lp.common.lv.world.layout().height() - 1)
                    >> 4,
                origin[2].saturating_add(r) >> 4,
            ];
            finder.low = low;
            finder.span = std::array::from_fn(|i| (high[i] - low[i] + 1).max(0) as usize);
            finder.total = finder.span.iter().product();
            finder.cursor = 0;
            finder.pending.clear();
            finder.completed = None;
        }
        if finder.completed.is_some() {
            return;
        }
        // At most 64 palette/column checks and 8192 block cells per frame. Missing columns
        // are skipped through chunk_at; this walk never loads chunks.
        let mut dense_sections = 0;
        for _ in 0..64 {
            if finder.cursor >= finder.total || dense_sections == 2 {
                break;
            }
            let index = finder.cursor;
            finder.cursor += 1;
            let cx = finder.low[0] + (index % finder.span[0]) as i32;
            let cz = finder.low[2] + (index / finder.span[0] % finder.span[2]) as i32;
            let sy = finder.low[1] + (index / (finder.span[0] * finder.span[2])) as i32;
            let Some(chunk) = lp.common.lv.world.chunk_at(cx, cz) else {
                continue;
            };
            let Some(section_index) = chunk.section_index(sy * 16) else {
                continue;
            };
            if !chunk.sections[section_index]
                .blocks
                .maybe_has(|v| finder.mask.get(v as usize).copied().unwrap_or(false))
            {
                continue;
            }
            dense_sections += 1;
            for y in sy * 16..sy * 16 + 16 {
                for z in cz * 16..cz * 16 + 16 {
                    for x in cx * 16..cx * 16 + 16 {
                        let point = [x, y, z];
                        if !options.accepts(finder.origin, point) {
                            continue;
                        }
                        if !finder
                            .mask
                            .get(chunk.block(x, y, z).0 as usize)
                            .copied()
                            .unwrap_or(false)
                        {
                            continue;
                        }
                        let distance = point
                            .iter()
                            .zip(finder.origin)
                            .map(|(&a, b)| {
                                let d = i64::from(a) - i64::from(b);
                                d * d
                            })
                            .sum();
                        let entry = (distance, point);
                        if finder.pending.len() < options.limit() {
                            finder.pending.push(entry);
                        } else if finder.pending.peek().is_some_and(|worst| entry < *worst) {
                            finder.pending.pop();
                            finder.pending.push(entry);
                        }
                    }
                }
            }
        }
        if finder.cursor == finder.total {
            finder.matches = std::mem::take(&mut finder.pending)
                .into_sorted_vec()
                .into_iter()
                .map(|(_, p)| p)
                .collect();
            finder.completed = Some(Instant::now());
        }
    }

    /// Draw validated, loaded matches through the existing HDR-aware debug line passes.
    pub(in crate::game) fn mobile_finder_lines(
        &self,
        lp: &crate::game::ClientTurn,
        camera: [f64; 3],
        lines: &mut Gizmos,
    ) {
        if !self.utility_enabled(Utility::BlockFinder) {
            return;
        }
        let finder = &self.client.mobile.finder;
        let options = &self.client.mobile.controls.settings.utilities.finder;
        if finder.options.as_ref() != Some(options)
            || finder.dimension != self.common.dimension(&lp.common)
        {
            return;
        }
        let origin = if options.center_camera {
            camera
        } else {
            self.client.view.eye
        }
        .map(|v| v.floor() as i32);
        let partial = finder
            .pending
            .iter()
            .take(if finder.matches.is_empty() {
                options.limit()
            } else {
                0
            })
            .map(|(_, point)| point);
        for &point in finder.matches.iter().chain(partial) {
            if !options.accepts(origin, point) {
                continue;
            }
            let [x, y, z] = point;
            let Some(chunk) = lp.common.lv.world.chunk_at(x >> 4, z >> 4) else {
                continue;
            };
            if !finder
                .mask
                .get(chunk.block(x, y, z).0 as usize)
                .copied()
                .unwrap_or(false)
            {
                continue;
            }
            let color = finder
                .colors
                .get(chunk.block(x, y, z).0 as usize)
                .copied()
                .flatten()
                .unwrap_or_else(|| options.argb());
            let min = point.map(|v| f64::from(v) - 0.002);
            let max = point.map(|v| f64::from(v) + 1.002);
            if options.through_walls {
                lines.cuboid_on_top(min, max, color, 2.75);
            } else {
                lines.cuboid(min, max, color, 2.75);
            }
            if options.tracers {
                let start = std::array::from_fn(|i| {
                    camera[i] + f64::from(self.client.view.forwards[i]) * 0.2
                });
                let line = Line {
                    start,
                    end: point.map(|v| f64::from(v) + 0.5),
                    color,
                    width: 2.0,
                };
                if options.through_walls {
                    lines.on_top.push(line);
                } else {
                    lines.lines.push(line);
                }
            }
        }
    }
}
