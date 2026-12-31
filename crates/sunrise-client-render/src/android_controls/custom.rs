// Adapted from Horizon Android at fa548eb7abe91c194d3780e4580b9746323cd606 (MIT).
// Copyright (c) 2026 Ludovic Marie and the Horizon contributors.
// See THIRD_PARTY_NOTICES.md and LICENSE.
//! User-added keys share drawing/hit geometry and retain per-finger ownership.
use super::*;
use layout::Placement;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CustomButton {
    pub key: String,
    #[serde(default)]
    pub second_key: String,
    #[serde(default)]
    pub third_key: String,
    #[serde(default)]
    pub custom_label: String,
    /// A single chat line or slash command sent on press, without opening chat.
    #[serde(default)]
    pub chat_message: String,
    /// Custom-button indices toggled as a group. Deletion remaps these references.
    #[serde(default)]
    pub toggle_targets: Vec<usize>,
    /// Fixed screen-edge origins keep scaling continuous while a button is moved.
    /// Older profiles derive them once from their unscaled placements.
    #[serde(default)]
    pub scale_origins: Option<[[f32; 2]; 3]>,
    #[serde(default)]
    pub always_visible: bool,
    pub layouts: [Placement; 3],
}
impl CustomButton {
    pub fn new(key: String, index: usize) -> Self {
        Self {
            key,
            second_key: String::new(),
            third_key: String::new(),
            custom_label: String::new(),
            chat_message: String::new(),
            toggle_targets: Vec::new(),
            scale_origins: None,
            always_visible: false,
            layouts: [Placement::new(
                0.68 + (index % 3) as f32 * 0.1,
                0.35 + (index / 3 % 3) as f32 * 0.12,
                0.105,
            ); 3],
        }
    }
    pub fn scale_origin(&self, mode: usize) -> [f32; 2] {
        self.scale_origins.map_or_else(
            || {
                self.layouts[mode]
                    .center
                    .map(|v| if v < 0.5 { 0.0 } else { 1.0 })
            },
            |origins| origins[mode],
        )
    }
    /// Store a displayed, unmirrored center by inverting the profile's size/position scale.
    pub fn set_scaled_center(&mut self, mode: usize, center: [f32; 2], scale: f32) {
        let mut origins = self
            .scale_origins
            .unwrap_or_else(|| std::array::from_fn(|m| self.scale_origin(m)));
        for axis in 0..2 {
            let mut original = origins[mode][axis] + (center[axis] - origins[mode][axis]) / scale;
            if !(0.0..=1.0).contains(&original) {
                origins[mode][axis] = if center[axis] < 0.5 { 0.0 } else { 1.0 };
                original = origins[mode][axis] + (center[axis] - origins[mode][axis]) / scale;
            }
            self.layouts[mode].center[axis] = original.clamp(0.0, 1.0);
        }
        self.scale_origins = Some(origins);
    }
    pub fn valid_token(token: &str) -> bool {
        super::utilities::Utility::from_token(token).is_some()
            || token == "key.keyboard.unknown"
            || crate::keybinds::key_code(token).is_some()
            || crate::keybinds::mouse_button(token).is_some()
            || matches!(
                token,
                "mouse.scroll.up"
                    | "mouse.scroll.down"
                    | "mouse.virtual.toggle"
                    | "mouse.look"
                    | "mouse.keyboard"
            )
            || token
                .strip_prefix("action:")
                .is_some_and(|name| crate::keybinds::MAPPINGS.iter().any(|m| m.0 == name))
    }
    pub fn is_keyboard_binding(token: &str) -> bool {
        !token.is_empty()
            && token != "key.keyboard.unknown"
            && crate::keybinds::key_code(token).is_some()
    }
    pub fn is_mouse_binding(token: &str) -> bool {
        !token.is_empty()
            && token != "key.keyboard.unknown"
            && !Self::is_keyboard_binding(token)
            && Self::valid_token(token)
    }
    /// Sets a single exclusive binding (Keyboard OR Mouse), clearing any secondary/tertiary slots.
    pub fn set_exclusive_binding(&mut self, token: String) {
        self.key = token;
        self.second_key.clear();
        self.third_key.clear();
    }
    pub fn event_slot(&self, slot: usize) -> &str {
        match slot {
            0 => &self.key,
            1 => &self.second_key,
            _ => &self.third_key,
        }
    }
    pub fn set_event_slot(&mut self, slot: usize, token: String) {
        match slot {
            0 => {
                self.key = if token.is_empty() {
                    "key.keyboard.unknown".into()
                } else {
                    token
                };
            }
            1 => {
                if (self.key.is_empty() || self.key == "key.keyboard.unknown")
                    && !token.is_empty()
                    && token != "key.keyboard.unknown"
                {
                    self.key = token;
                } else {
                    self.second_key = token;
                }
            }
            _ => {
                if (self.key.is_empty() || self.key == "key.keyboard.unknown")
                    && !token.is_empty()
                    && token != "key.keyboard.unknown"
                {
                    self.key = token;
                } else {
                    self.third_key = token;
                }
            }
        }
    }
    pub fn active_tokens(&self) -> Vec<String> {
        let mut out = Vec::new();
        for t in [&self.key, &self.second_key, &self.third_key] {
            if !t.is_empty()
                && t != "key.keyboard.unknown"
                && Self::valid_token(t)
                && !out.contains(t)
            {
                out.push(t.clone());
            }
        }
        if !self.chat_message.trim().is_empty() {
            out.push(format!("chat:{}", self.chat_message.trim()));
        }
        if !self.toggle_targets.is_empty() {
            let targets = self
                .toggle_targets
                .iter()
                .map(usize::to_string)
                .collect::<Vec<_>>();
            out.push(format!("buttons.toggle:{}", targets.join(",")));
        }
        out
    }
    pub fn label(&self) -> String {
        if !self.custom_label.trim().is_empty() {
            return self.custom_label.trim().to_owned();
        }
        let tokens = self.active_tokens();
        if tokens.is_empty() {
            return "Button".into();
        }
        let parts: Vec<String> = tokens.iter().map(|t| friendly_token_name(t)).collect();
        parts.join("+")
    }
}

pub fn friendly_token_name(token: &str) -> String {
    if let Some(kind) = super::utilities::Utility::from_token(token) {
        return crate::lang::get(kind.metadata().1);
    }
    if token.starts_with("chat:") {
        return crate::lang::get("starling.controls.quick_message");
    }
    if token.starts_with("buttons.toggle:") {
        return crate::lang::get("starling.controls.toggle_targets");
    }
    match token {
        "" | "key.keyboard.unknown" => "Unassigned".into(),
        "key.mouse.left" => "LMB (Attack)".into(),
        "key.mouse.right" => "RMB (Use)".into(),
        "key.mouse.middle" => "MMB (Pick)".into(),
        "key.mouse.4" => "Mouse 4".into(),
        "key.mouse.5" => "Mouse 5".into(),
        "mouse.scroll.up" => "Wheel Up".into(),
        "mouse.scroll.down" => "Wheel Down".into(),
        "mouse.virtual.toggle" => "Virtual Mouse".into(),
        "mouse.look" => "Mouse Look".into(),
        "mouse.keyboard" => "Keyboard".into(),
        _ => {
            if let Some(name) = token.strip_prefix("action:") {
                let tr = crate::text::Text::translate(name, &[]).plain();
                if tr == name || tr.starts_with("key.") {
                    match name {
                        "key.attack" => "Attack / Mine".into(),
                        "key.use" => "Use / Place".into(),
                        "key.forward" => "Walk Forward".into(),
                        "key.left" => "Strafe Left".into(),
                        "key.back" => "Walk Back".into(),
                        "key.right" => "Strafe Right".into(),
                        "key.jump" => "Jump".into(),
                        "key.sneak" => "Sneak".into(),
                        "key.sprint" => "Sprint".into(),
                        "key.drop" => "Drop Item".into(),
                        "key.inventory" => "Inventory".into(),
                        "key.chat" => "Open Chat".into(),
                        "key.playerlist" => "Player List".into(),
                        "key.pickItem" => "Pick Block".into(),
                        "key.command" => "Command /".into(),
                        "key.toggleGui" => "Hide HUD (F1)".into(),
                        "key.screenshot" => "Screenshot (F2)".into(),
                        "key.togglePerspective" => "Perspective (F5)".into(),
                        "key.swapOffhand" => "Swap Hands (F)".into(),
                        "key.advancements" => "Advancements (L)".into(),
                        "key.debug.overlay" => "Debug Info (F3)".into(),
                        other => other.trim_start_matches("key.").into(),
                    }
                } else {
                    tr
                }
            } else {
                let d = crate::keybinds::display_name(token).plain();
                if d.starts_with("key.keyboard.") {
                    token.trim_start_matches("key.keyboard.").to_uppercase()
                } else {
                    d
                }
            }
        }
    }
}

pub fn choices(raw_keys: bool) -> Vec<(String, String)> {
    if raw_keys {
        crate::keybinds::keyboard_keys()
            .iter()
            .map(|name| ((*name).into(), friendly_token_name(name)))
            .collect()
    } else {
        crate::keybinds::MAPPINGS
            .iter()
            .filter(|m| m.1 != "key.keyboard.unknown")
            .map(|(name, _, _)| {
                let tok = format!("action:{name}");
                let lbl = friendly_token_name(&tok);
                (tok, lbl)
            })
            .collect()
    }
}
impl TouchControls {
    pub(super) fn inventory_token(control: Control) -> Option<&'static str> {
        match control {
            Control::Sneak => Some("key.keyboard.left.shift"),
            Control::Attack => Some("action:key.attack"),
            Control::Use => Some("action:key.use"),
            _ => None,
        }
    }
    pub fn inventory_update(
        &mut self,
        id: u64,
        point: [f32; 2],
        started: bool,
        ended: bool,
    ) -> bool {
        if self.custom_fingers.contains_key(&id) || (started && self.custom_at(point).is_some()) {
            return self.custom_update(id, point, started, ended);
        }
        if started
            && self.custom_at(point).is_none()
            && let Some(token) = self.control_at(point).and_then(Self::inventory_token)
        {
            let pressed = !self.custom_fingers.values().any(|v| v == token);
            self.custom_fingers.insert(id, token.into());
            self.fingers.insert(id, (Role::Ignore, point));
            if pressed {
                self.custom_events.push((token.into(), true));
            }
            return true;
        }
        false
    }
    /// Handles touch input for `visible_in_menu` GoyControl buttons & auxiliary controls while any
    /// menu (Main Title Menu, Inventory, Container, Pause, Options) is open.
    pub fn menu_update(&mut self, id: u64, point: [f32; 2], started: bool, ended: bool) -> bool {
        if self.custom_fingers.contains_key(&id) || (started && self.custom_at(point).is_some()) {
            self.custom_update(id, point, started, ended)
        } else {
            self.inventory_update(id, point, started, ended)
        }
    }
    pub fn fit_placement(&self, mut p: Placement) -> Placement {
        p.size = (p.size * self.settings.button_scale)
            .min(self.aspect())
            .min(1.0);
        let half = [p.size / self.aspect() / 2.0, p.size / 2.0];
        for (i, half) in half.into_iter().enumerate() {
            p.center[i] = p.center[i].clamp(half, 1.0 - half);
        }
        self.keep_clear(p)
    }
    /// `p` moved out of the camera cutout's strip (#166) while the player keeps the controls
    /// clear of it. Only what reaches into the strip moves, and nothing on a screen without one;
    /// the saved layout stays as it is.
    pub(super) fn keep_clear(&self, mut p: Placement) -> Placement {
        if self.settings.avoid_cutout && self.safe != [0.0; 4] {
            let rect = p.rect(self.aspect());
            let [dx, dy] = if self.settings.fit_cutout {
                layout::safe_fit(rect, self.safe)
            } else {
                layout::safe_shift(rect, self.safe)
            };
            p.center[0] += dx;
            p.center[1] += dy;
        }
        p
    }
    pub fn custom_placement(&self, index: usize) -> Placement {
        let Some(btn) = self.settings.custom_buttons.get(index) else {
            return Placement::new(0.5, 0.5, 0.105);
        };
        let mode = self.settings.mode.index();
        let mut p = btn.layouts[mode];
        if self.settings.control_style == ControlStyle::GoyControl {
            let origin = btn.scale_origin(mode);
            for axis in 0..2 {
                p.center[axis] =
                    origin[axis] + (p.center[axis] - origin[axis]) * self.settings.button_scale;
            }
        }
        if self.settings.left_handed {
            p.center[0] = 1.0 - p.center[0];
        }
        self.fit_placement(p)
    }
    pub fn custom_visible_for_state(&self, index: usize, in_menu: bool) -> bool {
        if index >= self.settings.custom_buttons.len() {
            return false;
        }
        let p = self.custom_placement(index);
        // A button at 0 opacity is still there: it isn't drawn (`draw_custom`, the GoyControl
        // UI's pass) but takes its touches, as the built-in controls do at 0, and the layout
        // editor can still pick it. Hiding is the visible-in-game/menu switches' (#preview 02/12:
        // "whenever you put the buttons to 0 opacity you can't click them").
        if self.editor.is_some() {
            return true;
        }
        if self.hidden_custom.contains(&index) {
            return false;
        }
        if self.settings.custom_buttons[index].key == "mouse.virtual.toggle"
            && (!self.settings.virtual_mouse_enabled
                || in_menu && self.settings.control_style == super::ControlStyle::Mcpe)
        {
            return false;
        }
        if in_menu {
            p.visible_in_menu
        } else {
            p.visible_in_game
        }
    }
    /// Release the outgoing layout and restore transient visibility for its replacement.
    pub fn reset_layout_state(&mut self) {
        self.clear();
        self.hidden_custom.clear();
    }
    /// Toggle a group for this session, releasing keys owned by buttons being hidden.
    /// The editor always shows the saved layout; opening it restores transient groups.
    pub fn toggle_custom_group(&mut self, targets: &[usize]) {
        let targets: Vec<_> = targets
            .iter()
            .copied()
            .filter(|&i| i < self.settings.custom_buttons.len())
            .collect();
        let hide = targets.iter().any(|i| !self.hidden_custom.contains(i));
        for index in targets {
            if !hide {
                self.hidden_custom.remove(&index);
                continue;
            }
            self.hidden_custom.insert(index);
            let tokens = self.settings.custom_buttons[index].active_tokens();
            if let Some(key) = tokens.first() {
                let fingers: Vec<_> = self
                    .custom_fingers
                    .iter()
                    .filter_map(|(&id, token)| (token == key).then_some(id))
                    .collect();
                for id in fingers {
                    self.custom_fingers.remove(&id);
                    self.fingers.insert(id, (Role::Ignore, [0.0; 2]));
                }
                for token in &tokens {
                    self.latched_custom.remove(token);
                }
                self.release_custom_key(key.clone());
            }
        }
    }
    pub fn custom_at(&self, point: [f32; 2]) -> Option<usize> {
        (0..self.settings.custom_buttons.len()).rev().find(|&i| {
            self.custom_visible_for_state(i, self.in_menu)
                && layout::contains(self.custom_placement(i).rect(self.aspect()), point)
        })
    }
    pub(super) fn custom_update(
        &mut self,
        id: u64,
        point: [f32; 2],
        started: bool,
        ended: bool,
    ) -> bool {
        if let Some(key) = self.custom_fingers.get(&id).cloned() {
            if ended {
                self.custom_fingers.remove(&id);
                self.fingers.remove(&id);
                self.release_custom_key(key);
                return true;
            }
            // If this custom button has Pass-through enabled in gameplay, let TouchControls::update
            // also compute camera look delta for this finger!
            let passthrough = !self.in_menu
                && self
                    .fingers
                    .get(&id)
                    .is_some_and(|(r, _)| matches!(r, Role::Look { .. }));
            // A finger that slides off its button onto another swipeable one lets go of the first
            // and presses the second, as a finger from outside does. Before, a held finger kept
            // its first button whatever it slid onto (#1173, #554: swiping from a hotbar + Use
            // button to the next did only the first). A pass-through button's finger turns the
            // view and stays.
            if !started
                && !passthrough
                && let Some(index) = self.custom_at(point)
                && self.custom_placement(index).swipeable
                && let Some(btn) = self.settings.custom_buttons.get(index)
            {
                let active = btn.active_tokens();
                if let Some(next) = active.first().cloned()
                    && next != key
                    && !self.custom_fingers.values().any(|k| *k == next)
                    && !self.latched_custom.contains(&next)
                {
                    self.custom_fingers.remove(&id);
                    self.release_custom_key(key);
                    self.custom_fingers.insert(id, next.clone());
                    self.custom_events.push((next, true));
                    for extra in active.into_iter().skip(1) {
                        self.custom_events.push((extra, true));
                    }
                    self.clicked = true;
                }
            }
            return !passthrough;
        }
        // Swipeable custom buttons activate when a moving finger slides over them.
        if !started
            && !ended
            && let Some(index) = self.custom_at(point)
        {
            let placement = self.custom_placement(index);
            if placement.swipeable
                && let Some(btn) = self.settings.custom_buttons.get(index)
            {
                let key = btn.key.clone();
                let second_key = btn.second_key.clone();
                let third_key = btn.third_key.clone();
                if key != "key.keyboard.unknown"
                    && !self.custom_fingers.values().any(|k| *k == key)
                    && !self.latched_custom.contains(&key)
                {
                    self.custom_fingers.insert(id, key.clone());
                    self.custom_events.push((key, true));
                    for extra in [second_key, third_key] {
                        if !extra.is_empty()
                            && CustomButton::valid_token(&extra)
                            && extra != "key.keyboard.unknown"
                        {
                            self.custom_events.push((extra, true));
                        }
                    }
                    self.clicked = true;
                }
            }
        }
        if started
            && let Some(index) = self.custom_at(point)
            && let Some(btn) = self.settings.custom_buttons.get(index)
        {
            let active = btn.active_tokens();
            let Some(key) = active.first().cloned() else {
                return false;
            };
            let extras: Vec<String> = active.into_iter().skip(1).collect();
            let placement = self.custom_placement(index);
            self.clicked = true;
            let shortcut = !btn.chat_message.trim().is_empty()
                || !btn.toggle_targets.is_empty()
                || self.settings.utilities.action(&key).is_some()
                || extras
                    .iter()
                    .any(|token| self.settings.utilities.action(token).is_some());
            if placement.toggleable && key != "mouse.virtual.toggle" && !shortcut {
                let now_on = !self.latched_custom.remove(&key);
                if now_on {
                    self.latched_custom.insert(key.clone());
                }
                self.custom_events.push((key, now_on));
                for extra in extras {
                    if now_on {
                        self.latched_custom.insert(extra.clone());
                    } else {
                        self.latched_custom.remove(&extra);
                    }
                    self.custom_events.push((extra, now_on));
                }
                if !placement.passthrough || self.in_menu {
                    self.fingers.insert(id, (Role::Ignore, point));
                    return true;
                }
                return false;
            }
            let pressed = !self.custom_fingers.values().any(|k| *k == key)
                && !self.latched_custom.contains(&key);
            self.custom_fingers.insert(id, key.clone());
            if pressed {
                self.custom_events.push((key, true));
                for extra in extras {
                    self.custom_events.push((extra, true));
                }
            }
            if placement.passthrough && !self.in_menu {
                self.fingers.insert(
                    id,
                    (
                        Role::Look {
                            start: point,
                            since: Instant::now(),
                            dragged: true,
                            held_use: false,
                            committed: false,
                        },
                        point,
                    ),
                );
            } else {
                self.fingers.insert(id, (Role::Ignore, point));
            }
            return true;
        }
        false
    }
    /// Lets go of `key`, which a finger stopped holding, and of the second and third keys of the
    /// buttons it is the key of: unless another finger still holds it or it is latched.
    fn release_custom_key(&mut self, key: String) {
        if self.custom_fingers.values().any(|k| *k == key) || self.latched_custom.contains(&key) {
            return;
        }
        let mut extra_tokens = Vec::new();
        for btn in &self.settings.custom_buttons {
            let active = btn.active_tokens();
            if active.first() == Some(&key) {
                for extra in active.into_iter().skip(1) {
                    if !self.latched_custom.contains(&extra) && !extra_tokens.contains(&extra) {
                        extra_tokens.push(extra);
                    }
                }
            }
        }
        self.custom_events.push((key, false));
        for extra in extra_tokens {
            self.custom_events.push((extra, false));
        }
    }
    pub fn held_custom_tokens(&self) -> impl Iterator<Item = &str> {
        let extra_tokens = self
            .settings
            .custom_buttons
            .iter()
            .filter(|btn| {
                !btn.key.is_empty()
                    && btn.key != "key.keyboard.unknown"
                    && (self.custom_fingers.values().any(|k| *k == btn.key)
                        || self.latched_custom.contains(&btn.key))
            })
            .flat_map(|btn| [btn.second_key.as_str(), btn.third_key.as_str()])
            .filter(|t| {
                !t.is_empty() && *t != "key.keyboard.unknown" && CustomButton::valid_token(t)
            });
        self.custom_fingers
            .values()
            .chain(self.latched_custom.iter())
            .map(String::as_str)
            .chain(extra_tokens)
    }
    pub fn has_pending_key_events(&self) -> bool {
        !self.custom_events.is_empty()
    }
    pub fn key_events(&mut self) -> Vec<(String, bool)> {
        std::mem::take(&mut self.custom_events)
    }
    pub(super) fn clear_custom(&mut self) {
        let mut keys: std::collections::BTreeSet<_> = std::mem::take(&mut self.custom_fingers)
            .into_values()
            .collect();
        keys.extend(std::mem::take(&mut self.latched_custom));
        let mut all_tokens = keys.clone();
        for btn in &self.settings.custom_buttons {
            if keys.contains(&btn.key)
                || (!btn.second_key.is_empty() && keys.contains(&btn.second_key))
                || (!btn.third_key.is_empty() && keys.contains(&btn.third_key))
            {
                for extra in [&btn.key, &btn.second_key, &btn.third_key] {
                    if !extra.is_empty()
                        && CustomButton::valid_token(extra)
                        && extra != "key.keyboard.unknown"
                    {
                        all_tokens.insert(extra.clone());
                    }
                }
            }
        }
        self.custom_events
            .extend(all_tokens.into_iter().map(|k| (k, false)));
    }
    pub(super) fn draw_custom(&self, b: &mut HudBatch, a: &HudAtlas) {
        let hud_scale = if self.editor.is_some() {
            1.0
        } else {
            self.hud_opacity_scale.clamp(0.0, 1.0)
        };
        if hud_scale <= 0.001 && self.editor.is_none() {
            return;
        }
        for (i, button) in self.settings.custom_buttons.iter().enumerate() {
            if self.editor.is_none() && !self.custom_visible_for_state(i, self.in_menu) {
                continue;
            }
            let p = self.custom_placement(i);
            let is_goy =
                self.settings.control_style == layout::ControlStyle::GoyControl || p.use_goy_style;
            if is_goy && self.goy_rendered_by_ui && self.editor.is_none() {
                continue;
            }
            let [nx, ny, nw, nh] = p.rect(self.aspect());
            let rect = [nx * b.width, ny * b.height, nw * b.width, nh * b.height];
            let held = self.custom_fingers.values().any(|key| *key == button.key);
            let utility_on = self
                .settings
                .utilities
                .action(&button.key)
                .is_some_and(|kind| self.settings.utilities.enabled(kind));
            let toggled = self.latched_custom.contains(&button.key) || utility_on;
            let pressed = held || toggled;
            let base_opacity = if self.editor.is_some() {
                p.opacity.max(0.25)
            } else {
                p.opacity
            };
            let opacity = (base_opacity * hud_scale).clamp(0.0, 1.0);
            if opacity <= 0.001 {
                continue;
            }
            if is_goy {
                draw_goy_static_button(b, a, rect, &p, &button.label(), held, toggled, opacity);
            } else {
                text_button(
                    b,
                    a,
                    rect,
                    &button.label(),
                    pressed,
                    rgba(255, 255, 255, (opacity * 255.0).round() as u8),
                    true,
                );
            }
        }
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn shortcut_only_buttons_emit_once_per_press_and_groups_release_hidden_keys() {
        let mut controls = TouchControls::default();
        controls.viewport(2048, 1024);
        let mut shortcut = CustomButton::new("key.keyboard.unknown".into(), 0);
        shortcut.chat_message = "/buymenu".into();
        shortcut.toggle_targets = vec![1];
        controls.settings.custom_buttons =
            vec![shortcut, CustomButton::new("key.keyboard.w".into(), 1)];
        let point = controls.custom_placement(0).center;
        controls.update(1, point, true, false);
        assert_eq!(
            controls.key_events(),
            vec![
                ("chat:/buymenu".into(), true),
                ("buttons.toggle:1".into(), true)
            ]
        );
        controls.update(1, point, false, true);
        assert!(controls.key_events().iter().all(|(_, down)| !down));
        controls.update(1, point, true, false);
        assert_eq!(
            controls
                .key_events()
                .iter()
                .filter(|(_, down)| *down)
                .count(),
            2
        );
        controls.update(1, point, false, true);
        controls.key_events();
        let target = controls.custom_placement(1).center;
        controls.update(2, target, true, false);
        assert_eq!(controls.key_events(), vec![("key.keyboard.w".into(), true)]);
        controls.toggle_custom_group(&[1]);
        assert!(!controls.custom_visible_for_state(1, false));
        assert!(
            !controls
                .held_custom_tokens()
                .any(|token| token == "key.keyboard.w")
        );
        assert!(
            controls
                .key_events()
                .contains(&("key.keyboard.w".into(), false))
        );
        assert!(controls.custom_at(target).is_none());
        controls.toggle_custom_group(&[1]);
        assert!(controls.custom_visible_for_state(1, false));
        controls.update(2, target, false, true);
        assert!(!controls.key_events().iter().any(|(_, down)| *down));
    }

    #[test]
    fn utility_buttons_emit_both_taps_even_with_a_latching_layout() {
        for token in ["utility:fullbright", "key.keyboard.f6"] {
            let mut controls = TouchControls::default();
            controls.viewport(2048, 1024);
            controls.settings.utilities.bind(
                super::super::utilities::Utility::Fullbright,
                Some("key.keyboard.f6"),
            );
            let mut button = CustomButton::new(token.into(), 0);
            for placement in &mut button.layouts {
                placement.toggleable = true;
            }
            controls.settings.custom_buttons.push(button);
            let point = controls.custom_placement(0).center;
            for _ in 0..2 {
                controls.update(1, point, true, false);
                assert_eq!(controls.key_events(), [(token.to_owned(), true)]);
                controls.update(1, point, false, true);
                assert_eq!(controls.key_events(), [(token.to_owned(), false)]);
            }
        }
    }

    #[test]
    fn imported_button_scale_moves_neighbors_and_preserves_their_gap() {
        let mut controls = TouchControls::default();
        controls.viewport(2048, 1024);
        controls.settings.control_style = ControlStyle::GoyControl;
        for (index, x) in [0.125, 0.1875].into_iter().enumerate() {
            let mut button = CustomButton::new("key.keyboard.w".into(), index);
            button.layouts = [Placement::new(x, 0.75, 0.09375); 3];
            controls.settings.custom_buttons.push(button);
        }
        let first = controls.custom_placement(0).rect(controls.aspect());
        let second = controls.custom_placement(1).rect(controls.aspect());
        let gap = second[0] - first[0] - first[2];
        controls.settings.button_scale = 2.0;
        let resized_first = controls.custom_placement(0).rect(controls.aspect());
        let resized_second = controls.custom_placement(1).rect(controls.aspect());
        assert_eq!(
            resized_second[0] - resized_first[0] - resized_first[2],
            gap * 2.0
        );
        assert_ne!(resized_first[0], first[0]);
        assert_eq!(
            controls.custom_at(controls.custom_placement(1).center),
            Some(1)
        );
        controls.settings.custom_buttons[0].set_scaled_center(0, [0.625, 0.5], 2.0);
        assert_eq!(controls.custom_placement(0).center, [0.625, 0.5]);
        controls.settings.custom_buttons[0].set_scaled_center(0, [0.75, 0.5], 2.0);
        assert_eq!(controls.custom_placement(0).center, [0.75, 0.5]);
    }

    use super::*;
    #[test]
    fn inventory_modifier_and_mouse_hold_independently_and_cancel_cleanly() {
        let mut t = TouchControls::default();
        t.viewport(1920, 1080);
        t.inventory_mode = true;
        t.settings.mode = Mode::Crosshair;
        for (id, control, token) in [
            (1, Control::Sneak, "key.keyboard.left.shift"),
            (2, Control::Attack, "action:key.attack"),
            (3, Control::Use, "action:key.use"),
        ] {
            assert!(t.visible(control));
            assert!(t.inventory_update(id, t.placement(control).center, true, false));
            assert_eq!(t.key_events(), [(token.to_owned(), true)]);
        }
        t.clear_world_gesture();
        assert_eq!(t.held_custom_tokens().count(), 3);
        assert_eq!(t.poll_state(), PadState::default());
        assert!(t.inventory_update(2, [0.0, 0.0], false, true));
        assert_eq!(t.key_events(), [("action:key.attack".into(), false)]);
        t.clear();
        let released = t.key_events();
        assert!(released.contains(&("key.keyboard.left.shift".into(), false)));
        assert!(released.contains(&("action:key.use".into(), false)));
    }
    #[test]
    fn inventory_overlay_preserves_configured_visibility_and_placements() {
        let mut touch = TouchControls::default();
        for mode in Mode::ALL {
            touch.settings.mode = mode;
            touch.settings.button_visibility[Control::Attack as usize] = 2;
            let before: Vec<_> = Control::ALL
                .into_iter()
                .map(|c| (c, touch.visible(c), touch.placement(c).center))
                .collect();
            touch.inventory_mode = true;
            for (control, visible, center) in before {
                assert_eq!(touch.visible(control), visible);
                assert_eq!(touch.placement(control).center, center);
            }
            touch.inventory_mode = false;
        }
    }
    #[test]
    fn unassigned_button_emits_no_input() {
        let mut touch = TouchControls::default();
        touch.viewport(1920, 1080);
        touch
            .settings
            .custom_buttons
            .push(CustomButton::new("key.keyboard.unknown".into(), 0));
        let point = touch.custom_placement(0).center;
        touch.update(1, point, true, false);
        assert!(touch.key_events().is_empty());
    }
    #[test]
    fn custom_keys_hold_through_motion_and_shared_keys_release_only_after_last_finger() {
        let mut t = TouchControls::default();
        t.viewport(1920, 1080);
        t.settings
            .custom_buttons
            .push(CustomButton::new("key.keyboard.z".into(), 0));
        let p = t.custom_placement(0).center;
        t.update(1, p, true, false);
        t.update(2, p, true, false);
        assert_eq!(t.key_events(), [("key.keyboard.z".into(), true)]);
        t.update(1, [0.99, 0.1], false, false);
        assert!(t.key_events().is_empty());
        t.update(1, p, false, true);
        assert!(t.key_events().is_empty());
        t.update(2, p, false, true);
        assert_eq!(t.key_events(), [("key.keyboard.z".into(), false)]);
    }
    #[test]
    fn cancellation_releases_all_custom_keys_and_scaling_preserves_saved_sizes() {
        let mut t = TouchControls::default();
        t.viewport(1920, 1080);
        let mut btn = CustomButton::new("key.keyboard.z".into(), 0);
        btn.set_event_slot(1, "key.keyboard.x".into());
        btn.set_event_slot(2, "key.mouse.left".into());
        t.settings.custom_buttons.push(btn);
        let stored = t.settings.custom_buttons[0].layouts[0].size;
        t.settings.button_scale = 2.0;
        assert_eq!(t.custom_placement(0).size, stored * 2.0);
        t.update(1, t.custom_placement(0).center, true, false);
        let down = t.key_events();
        assert_eq!(down.len(), 3);
        t.clear();
        let up = t.key_events();
        assert!(up.contains(&("key.keyboard.z".into(), false)));
        assert!(up.contains(&("key.keyboard.x".into(), false)));
        assert!(up.contains(&("key.mouse.left".into(), false)));
        assert_eq!(t.settings.custom_buttons[0].layouts[0].size, stored);
    }
    #[test]
    fn a_held_finger_slides_onto_the_next_swipeable_button() {
        // #1173: a hotbar slot + Use button beside the next, both with Swipe on.
        let mut t = TouchControls::default();
        t.viewport(1920, 1080);
        let mode = t.settings.mode.index();
        for (i, key) in ["key.keyboard.4", "key.keyboard.5", "key.keyboard.6"]
            .into_iter()
            .enumerate()
        {
            let mut btn = CustomButton::new(key.into(), i);
            btn.set_event_slot(1, "key.mouse.right".into());
            btn.layouts[mode].swipeable = i < 2;
            t.settings.custom_buttons.push(btn);
        }
        let [a, b, c] = [0, 1, 2].map(|i| t.custom_placement(i).center);
        t.update(1, a, true, false);
        assert_eq!(
            t.key_events(),
            [
                ("key.keyboard.4".into(), true),
                ("key.mouse.right".into(), true)
            ]
        );
        t.update(1, b, false, false);
        assert_eq!(
            t.key_events(),
            [
                ("key.keyboard.4".into(), false),
                ("key.mouse.right".into(), false),
                ("key.keyboard.5".into(), true),
                ("key.mouse.right".into(), true)
            ]
        );
        // Onto a button without Swipe the finger keeps the one it holds.
        t.update(1, c, false, false);
        assert!(t.key_events().is_empty());
        t.update(1, c, false, true);
        assert_eq!(
            t.key_events(),
            [
                ("key.keyboard.5".into(), false),
                ("key.mouse.right".into(), false)
            ]
        );
    }
}
