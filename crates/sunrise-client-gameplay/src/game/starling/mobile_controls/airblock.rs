//! Opt-in bridging through the existing client placement and server acknowledgement path.
use super::*;
use sunrise_gameplay_common::hit::Hit;
use sunrise_sim::first_person_sim::Hand;

impl crate::game::ClientGame<'_> {
    /// Attempt at most one placement per client tick, using the selected main-hand block.
    /// The camera and movement are untouched. Only loaded cells are queried; ordinary
    /// placement prediction checks support, collision and inventory, and the server decides.
    pub(in crate::game) fn mobile_airblock_tick(&mut self, lp: &mut crate::game::ClientTurn) {
        if !self.utility_enabled(Utility::AirBlock)
            || self.utility_enabled(Utility::Freecam)
            || !self.client.focused
            || self.pad_in_menu()
            || self.pause
            || self.client.title.0.is_some()
            || self.client.mobile.ui.floating_menu
            || self.client.mobile.controls.editor.is_some()
            || self.client.remote.is_none()
            || self.common.spectator(&lp.common)
            || self.hands_busy()
            || lp.common.pl.use_delay > 0
            || self.client.client_item_use.0.is_some()
            || self.client.remote.as_ref().is_some_and(|r| r.is_destroying)
        {
            return;
        }
        let Some(body) = lp.common.pl.player.as_ref() else {
            return;
        };
        if body.health.health() <= 0.0 || body.fall_flying || body.swimming || body.flying {
            return;
        }
        let Some(targets) = sunrise_client::android_controls::utilities::airblock_targets(
            [body.position.x, body.position.y, body.position.z],
            [body.velocity.x, body.velocity.y, body.velocity.z],
        ) else {
            return;
        };
        let Some(stack) = self.held(&lp.common).cloned() else {
            return;
        };
        if stack.count == 0
            || self
                .common
                .res
                .items()
                .get(&stack.item)
                .is_none_or(|item| item.block.is_none())
        {
            return;
        }
        let Some(eye) = self.camera_eye_position(lp) else {
            return;
        };
        for (i, target) in targets.into_iter().enumerate() {
            if targets[..i].contains(&target)
                || lp
                    .common
                    .lv
                    .world
                    .chunk_at(target[0] >> 4, target[2] >> 4)
                    .is_none()
                || !self
                    .common
                    .res
                    .facts()
                    .get(lp.common.lv.world.block(target[0], target[1], target[2]))
                    .replaceable
            {
                continue;
            }
            // The clicked neighbour must lead into the empty cell. Prefer the floor for
            // jumping upwards, then the sides for a bridge. Never click through a ceiling.
            for face in [[0, 1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]] {
                let pos = std::array::from_fn(|axis| target[axis] - face[axis]);
                if lp
                    .common
                    .lv
                    .world
                    .chunk_at(pos[0] >> 4, pos[2] >> 4)
                    .is_none()
                {
                    continue;
                }
                let support = lp.common.lv.world.block(pos[0], pos[1], pos[2]);
                if !self.common.res.facts().get(support).full_collision {
                    continue;
                }
                let point = std::array::from_fn(|axis| {
                    f64::from(pos[axis]) + 0.5 + f64::from(face[axis]) * 0.5
                });
                let distance: f64 = (0..3).map(|axis| (point[axis] - eye[axis]).powi(2)).sum();
                if distance > lp.common.pl.block_reach * lp.common.pl.block_reach {
                    continue;
                }
                let hit = Hit {
                    pos,
                    face,
                    point,
                    inside: false,
                };
                // Avoid opening a container or activating a block instead of placing.
                let (reaction, _) = self.remote_block_reacts(lp, &hit, Some(&stack), false);
                if reaction.consumes_action() {
                    continue;
                }
                let Some(preview) = self.remote_place_preview(lp, &hit, &stack, false) else {
                    continue;
                };
                if [preview.pos.x, preview.pos.y, preview.pos.z] != target
                    || !self
                        .common
                        .res
                        .facts()
                        .get(preview.sound_state)
                        .full_collision
                {
                    continue;
                }
                let _ = sunrise_client::logging::movement_trace(format_args!(
                    "tick={} AIRBLOCK target={target:?} support={pos:?}",
                    self.ticks
                ));
                self.with_interaction_swing_scope(|game| {
                    game.remote_use_block(
                        lp,
                        Hand::Main,
                        mod_api::InteractionAttempt::Held,
                        Some(hit),
                    );
                });
                return;
            }
        }
    }
}
