//! The table screen's keys, the same in the four styles (#156):
//!
//! - F, C, R (or 1–6 with several sizes) and A play the action whose button
//!   shows that key ([`action_keys`]);
//! - Space or Enter does what the main button says: deals the next spot or
//!   hand, skips the replay, goes on with a guided hand;
//! - Left and Right step through the hand; Backspace plays it again;
//! - while the layout is edited, the arrows move the focused panel (with
//!   Shift, resize it) and Esc leaves the edit.

use gpui::{Context, KeyDownEvent, Stateful, Window};
use taful_app::layout::PanelId;
use taful_app::model::Trainers;
use taful_app::preflop::Action;

use super::{Mode, TableScreen};
use crate::felt::action_keys;
use crate::focus::Press;
use crate::style::by_style;

impl TableScreen {
    /// Hero's options now: empty unless hero can act.
    pub(crate) fn open_actions(&self, t: &Trainers) -> Vec<Action> {
        if self.busy.is_some() || self.playing() {
            return Vec::new();
        }
        match self.mode {
            Mode::Guided => self.guided_actions(),
            Mode::Hand => self
                .hand
                .as_ref()
                .filter(|h| h.end.is_none())
                .map(|h| h.hero_actions(&t.preflop))
                .unwrap_or_default(),
            _ => match (&self.question, &self.answer) {
                (Some(q), None) => q.actions(t),
                _ => Vec::new(),
            },
        }
    }

    /// The deal is over and the next one can start.
    pub(crate) fn can_deal(&self) -> bool {
        if self.busy.is_some() || self.playing() {
            return false;
        }
        match self.mode {
            Mode::Hand => self.hand.as_ref().is_some_and(|h| h.end.is_some()),
            Mode::Guided => self.guided_done(),
            _ => self.answer.is_some(),
        }
    }

    /// A key press on the table screen; `true` when it did something.
    pub(crate) fn on_key(
        &mut self,
        ev: &KeyDownEvent,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let ks = &ev.keystroke;
        if ks.modifiers.control || ks.modifiers.alt || ks.modifiers.platform {
            return false;
        }
        let key = ks.key.as_str();
        // While the layout is edited nothing is played.
        if self.is_editing() {
            match (key, self.edit_focused(window)) {
                ("escape", _) => self.cancel_edit(cx),
                (_, Some(id)) => self.edit_key(id, key, ks.modifiers.shift, cx),
                _ => {}
            }
            return true;
        }
        // An open list closes and the key does nothing else: no hand is
        // played behind it.
        if by_style!(self.ui.style, close_menu(self)) {
            cx.notify();
            return true;
        }
        match key {
            "left" | "right" => {
                return by_style!(self.ui.style, story_step(self, key == "left", cx));
            }
            // A held key repeats: it would answer one deal after another.
            _ if ev.is_held => return false,
            "backspace" if self.playback.is_some() => self.replay_again(cx),
            "space" | "enter" if self.playing() => self.skip_replay(cx),
            "space" | "enter" if self.guided_says() => self.guided_continue(cx),
            "space" | "enter" if self.can_deal() => {
                self.deal(cx);
                cx.notify();
            }
            _ => {
                let Ok(t) = self.trainers.clone() else {
                    return false;
                };
                let actions = self.open_actions(&t);
                let hit = action_keys(&actions)
                    .iter()
                    .position(|k| k.eq_ignore_ascii_case(key));
                match hit {
                    Some(i) => self.act(actions[i], cx),
                    None => return false,
                }
            }
        }
        true
    }

    /// One moment back or forward in the hand on the table.
    pub(crate) fn step_story(&mut self, back: bool, cx: &mut Context<Self>) -> bool {
        let Some(p) = &self.playback else {
            return false;
        };
        let to = match back {
            true => p.at.saturating_sub(1),
            false => (p.at + 1).min(p.last()),
        };
        self.jump_to(to, cx);
        true
    }

    /// A button that shows the key that presses it too.
    pub(crate) fn keyed(
        &self,
        id: impl Into<gpui::ElementId>,
        label: String,
        key: &str,
        primary: bool,
        cx: &mut Context<Self>,
        on: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> Stateful<gpui::Div> {
        crate::widgets::button_keyed(id, label, key, true, primary, &self.ui, &self.palette)
            .press(cx.listener(move |this, _, _, cx| on(this, cx)))
    }

    /// The label of the key that presses the main button.
    pub(crate) fn space(&self) -> String {
        self.ui.i18n.tr("cockpit-key-space")
    }

    /// The panel of the layout editor Tab is on.
    pub(crate) fn edit_focused(&self, window: &Window) -> Option<PanelId> {
        if !self.is_editing() {
            return None;
        }
        self.edit_focus
            .iter()
            .find(|(_, h)| h.is_focused(window))
            .map(|(id, _)| *id)
    }
}
