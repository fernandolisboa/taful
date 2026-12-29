//! App shell: navigation rail + the current screen, the window-wide key
//! handler (one focus target feeds the answer box of whichever screen is
//! up), and the background ticks (live timer, backup-by-use).

use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, Context, Entity, FocusHandle, FontWeight, KeyDownEvent, ScrollHandle, SharedString,
    Subscription, Task, Window, div, prelude::*, px,
};
use taful_app::App;

use crate::Ui;
use crate::focus::{self, Press, layer};
use crate::notice::NoticeKind;
use crate::placement::Placement;
use crate::screen::Screen;
use crate::screens::hand_review::HandReviewView;
use crate::screens::table::{TableEvent, TableScreen};
use crate::screens::{
    calc::CalcView, lesson::LessonView, review::ReviewView, settings::SettingsView,
};
use crate::style::{Style, by_style};
use crate::theme::Palette;
use crate::tray::{Tray, TrayCommand};
use crate::updater::{Status as UpdateStatus, Updater};

pub(crate) const NAV_WIDTH: f32 = 232.;
pub const CONTENT_MAX_WIDTH: f32 = 960.;
/// The widest a trainer or the settings is laid out (#154): past this the
/// columns would only drift apart.
pub const WORKBENCH_MAX_WIDTH: f32 = 1400.;
/// A window shorter than this has no room for all of Classic's navigation
/// rail: the tagline and the footer's first line go, and the gaps tighten.
const NAV_SHORT: f32 = 700.;
const SELECTION_BAR: f32 = 3.;
/// How often the live timer repaints while an exercise is running.
const TICK: Duration = Duration::from_millis(250);
/// App use is added to the backup clock in steps of this size.
const USE_STEP: Duration = Duration::from_secs(60);

/// How long the window must rest before its new place is stored.
const PLACEMENT_REST: Duration = Duration::from_secs(1);

/// What a key did to the answer box.
pub enum KeyResult {
    Edited,
    Submit,
    Escape,
    Ignored,
}

pub struct Shell {
    pub(crate) ui: Rc<Ui>,
    pub(crate) palette: Palette,
    pub(crate) app: App,
    pub(crate) screen: Screen,
    pub(crate) focus: FocusHandle,
    /// The control that last gave the keyboard back to the screen: Tab goes
    /// on from it.
    pub(crate) focus_last: Option<FocusHandle>,
    /// The control Tab left for a menu: closing the menu comes back to it.
    pub(crate) focus_opener: Option<FocusHandle>,
    /// The content pane's scroll position (reset on every screen change).
    pub(crate) scroll: ScrollHandle,
    /// The answer being typed (calc, numeric quiz questions, reviews).
    pub(crate) input: String,
    pub(crate) lesson: LessonView,
    pub(crate) calc: CalcView,
    pub(crate) textures: crate::screens::textures::TexturesView,
    pub(crate) review: ReviewView,
    pub(crate) settings: SettingsView,
    pub(crate) hand_review: HandReviewView,
    pub(crate) table: Entity<TableScreen>,
    /// The home screen's leaks, read again each time home is opened.
    pub(crate) leaks: Option<Vec<taful_app::model::Leak>>,
    /// What the Treinos cards show, read again each time it is opened.
    pub(crate) drills: Option<taful_app::drills::DrillsOverview>,
    /// The range trainer (#103), boxed: its grids are a few hundred bytes.
    pub(crate) ranges: Box<crate::screens::ranges::RangesView>,
    /// The guided tour on screen: which screen's, and the step shown.
    pub(crate) tour: Option<(Screen, usize)>,
    /// Screens whose tour was finished or skipped (`tour.seen`).
    pub(crate) tour_seen: String,
    /// The level question on screen (D25): first run, or changing it.
    pub(crate) level_question: Option<crate::level_question::LevelQuestion>,
    /// Set by Settings' "show tours again" until the screen changes.
    pub(crate) tour_reset_done: bool,
    /// Bumped on every screen change so the screen fades in again.
    pub(crate) screen_visit: usize,
    /// The width the frame leaves the screen's body, set by the style's
    /// frame before it asks for the body: what a fixed-width card may
    /// take at most (a small window leaves less than its design width).
    pub(crate) room_w: f32,
    /// The window's height under the title bar, read as a screen is drawn.
    pub(crate) view_h: f32,
    /// Each visual style's own state (D19); a style that keeps none
    /// leaves its slot unused.
    #[allow(dead_code)]
    pub(crate) salao: crate::salao::ShellState,
    #[allow(dead_code)]
    pub(crate) cockpit: crate::cockpit::ShellState,
    #[allow(dead_code)]
    pub(crate) baralho: crate::baralho::ShellState,
    /// The message on screen about a failed save or backup.
    pub(crate) notice: Option<crate::notice::Notice>,
    /// A failed backup was told in this session: the clock tries again every
    /// minute, the message does not.
    backup_told: bool,
    /// The window's last known place, when it last changed, and what is
    /// stored of it.
    placement: Option<Placement>,
    placement_moved: Option<Instant>,
    placement_stored: Option<String>,
    /// Auto-update state (D18).
    pub(crate) updater: Updater,
    /// The notification-area icon (Windows).
    tray: Option<Tray>,
    _tray_task: Option<Task<()>>,
    _ticker: Task<()>,
    _subscriptions: Vec<Subscription>,
}

impl Shell {
    pub fn new(ui: Rc<Ui>, mut app: App, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let palette = Palette::new(&ui.theme.colors);
        let focus = cx.focus_handle();
        let trainers = app.trainers().map_err(|e| e.to_string());
        // The screens only say what to do about these.
        match &trainers {
            Ok(t) => {
                if let Err(e) = &t.postflop
                    && !t.postflop_missing()
                {
                    taful_app::log_error!("opening the postflop library failed: {e}");
                }
            }
            Err(e) => taful_app::log_error!("opening the preflop charts failed: {e}"),
        }
        // TAFUL_LAYOUT=<preset> (screenshots) beats the saved layout.
        let set = crate::style::layout_set(ui.style);
        let layout = std::env::var("TAFUL_LAYOUT")
            .ok()
            .and_then(|id| taful_app::layout::Layout::builtin_of(set, &id))
            .unwrap_or_else(|| app.active_layout(set).1);
        crate::motion::set(crate::motion::Motion::from_setting(
            app.string_setting(taful_app::keys::UI_ANIMATIONS)
                .as_deref(),
        ));
        crate::motion::set_speed(crate::motion::Speed::from_setting(
            app.string_setting(taful_app::keys::UI_ANIMATION_SPEED)
                .as_deref(),
        ));
        let auto_replay =
            app.string_setting(taful_app::keys::TABLE_REPLAY).as_deref() != Some("off");
        let table = cx.new(|cx| TableScreen::new(ui.clone(), trainers, layout, auto_replay, cx));
        window.focus(&focus);
        let ticker = cx.spawn(async move |this, cx| {
            let mut since_use = Duration::ZERO;
            loop {
                cx.background_executor().timer(TICK).await;
                since_use += TICK;
                let add_use = since_use >= USE_STEP;
                if add_use {
                    since_use = Duration::ZERO;
                }
                let alive = this.update(cx, |shell, cx| {
                    if add_use && let Err(e) = shell.app.note_use(USE_STEP.as_millis() as i64) {
                        taful_app::log_error!("backup failed: {e}");
                        if !shell.backup_told {
                            shell.backup_told = true;
                            shell.show_notice(NoticeKind::Backup);
                            cx.notify();
                        }
                    }
                    if shell
                        .placement_moved
                        .is_some_and(|at| at.elapsed() >= PLACEMENT_REST)
                    {
                        shell.store_placement();
                    }
                    if shell.notice_tick() {
                        cx.notify();
                    }
                    if shell.ranges_tick() || shell.timer_running() {
                        cx.notify();
                    }
                    shell.update_tick(cx);
                });
                if alive.is_err() {
                    break;
                }
            }
        });
        let subscriptions = vec![
            cx.on_focus_lost(window, |this, window, cx| this.focus_lost(window, cx)),
            cx.subscribe_in(&table, window, Self::on_table_event),
            cx.observe_window_bounds(window, |shell, window, cx| {
                if let Some(now) = Placement::of(window, shell.placement.as_ref(), cx)
                    && shell.placement.as_ref() != Some(&now)
                {
                    shell.placement = Some(now);
                    shell.placement_moved = Some(Instant::now());
                }
            }),
            cx.on_release(|shell, cx| {
                shell.exit_backup(cx);
                shell.install_on_exit();
            }),
            cx.on_app_quit(|shell, cx| {
                shell.exit_backup(cx);
                shell.install_on_exit();
                async {}
            }),
        ];
        let placement = app
            .string_setting(taful_app::keys::UI_WINDOW)
            .and_then(|s| Placement::from_setting(&s));
        let updater = Updater::new(app.update_prefs());
        let (tray_tx, mut tray_rx) = futures::channel::mpsc::unbounded();
        let tray = Tray::new(&ui.i18n, tray_tx);
        let tray_task = tray.is_some().then(|| {
            cx.spawn_in(window, async move |this, cx| {
                use futures::StreamExt;
                while let Some(cmd) = tray_rx.next().await {
                    let alive =
                        this.update_in(cx, |shell, window, cx| shell.on_tray(cmd, window, cx));
                    if alive.is_err() {
                        break;
                    }
                }
            })
        });
        let mut shell = Self {
            ui,
            palette,
            app,
            // Dev override (and CI screenshots): TAFUL_SCREEN=table opens a screen.
            screen: std::env::var("TAFUL_SCREEN")
                .ok()
                .and_then(|id| Screen::from_id(&id))
                .unwrap_or(Screen::Home),
            focus,
            focus_last: None,
            focus_opener: None,
            scroll: ScrollHandle::new(),
            input: String::new(),
            lesson: LessonView::default(),
            calc: CalcView::default(),
            textures: Default::default(),
            review: ReviewView::default(),
            settings: SettingsView::default(),
            hand_review: HandReviewView::default(),
            leaks: None,
            drills: None,
            ranges: Box::new(crate::screens::ranges::RangesView::new(cx)),
            tour: None,
            tour_seen: String::new(),
            level_question: None,
            tour_reset_done: false,
            screen_visit: 0,
            room_w: f32::MAX,
            view_h: f32::MAX,
            salao: Default::default(),
            cockpit: Default::default(),
            baralho: Default::default(),
            notice: None,
            backup_told: false,
            placement,
            placement_moved: None,
            placement_stored: None,
            updater,
            tray,
            _tray_task: tray_task,
            table,
            _ticker: ticker,
            _subscriptions: subscriptions,
        };
        if let Some(tab) = std::env::var("TAFUL_SETTINGS_TAB")
            .ok()
            .and_then(|id| crate::screens::settings::Tab::from_id(&id))
        {
            shell.settings.tab = tab;
        }
        shell.tour_seen = shell
            .app
            .string_setting(taful_app::keys::TOUR_SEEN)
            .unwrap_or_default();
        if shell.app.take_exit_backup_failure() {
            shell.show_notice(NoticeKind::Backup);
        }
        // The level question comes first; the screen's tour waits for it.
        shell.maybe_ask_level();
        shell.maybe_start_tour();
        // Dev override (screenshots): see `calc_dev_answers`.
        if shell.screen == Screen::Calc && std::env::var_os("TAFUL_CALC_ANSWERS").is_some() {
            shell.calc_enter();
        }
        // Dev override (screenshots): TAFUL_LESSON=<id> opens that lesson.
        if let Ok(id) = std::env::var("TAFUL_LESSON") {
            shell.open_lesson(&id);
        }
        // Dev override (authoring, screenshots): TAFUL_LESSON_FILE=<path.md>
        // shows a lesson file that is not in the catalog.
        if let Some(path) = std::env::var_os("TAFUL_LESSON_FILE") {
            shell.lesson.preview = Some(path.into());
        }
        // Dev override (screenshots): TAFUL_GUIDED=<id> opens a guided hand on
        // the table, TAFUL_GUIDED_LESSON=<id> as if from that lesson.
        if let Ok(id) = std::env::var("TAFUL_GUIDED") {
            match shell.app.guided(&id) {
                Ok(run) => {
                    let lesson = std::env::var("TAFUL_GUIDED_LESSON").ok();
                    // TAFUL_GUIDED_AT=<n>[w]: n pauses on, then a wrong click.
                    let at = std::env::var("TAFUL_GUIDED_AT").unwrap_or_default();
                    let wrong = at.ends_with('w');
                    let pauses = at.trim_end_matches('w').parse().unwrap_or(0);
                    shell.table.update(cx, |t, cx| {
                        t.start_guided(run, lesson, cx);
                        t.guided_dev_advance(pauses, wrong, cx);
                    });
                }
                Err(e) => taful_app::log_error!("guided hand `{id}`: {e}"),
            }
        }
        // Dev override (screenshots): TAFUL_HAND_LOG=<stage> logs a sample hand.
        if let Ok(stage) = std::env::var("TAFUL_HAND_LOG") {
            shell.log_dev(&stage, cx);
        }
        if shell.screen == Screen::Textures {
            shell.textures_enter();
        }
        // Dev override (screenshots): TAFUL_HAND_OPEN=<n>[:<step>] opens a hand
        // (0: the list), TAFUL_HAND_SORT=ev sorts by EV lost.
        if shell.screen == Screen::HandReview
            && let Ok(spec) = std::env::var("TAFUL_HAND_OPEN")
        {
            shell.hand_dev_open(&spec);
        }
        // Dev override (screenshots): TAFUL_REVIEW_START=1 deals the first review.
        if shell.screen == Screen::Review && std::env::var_os("TAFUL_REVIEW_START").is_some() {
            shell.review_load_next(cx);
        }
        shell
    }

    /// Stores what the table graded (spec §14) and opens the hand review.
    fn on_table_event(
        &mut self,
        _: &Entity<TableScreen>,
        ev: &TableEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match ev {
            TableEvent::Answered(d, ctx) => {
                if let Err(e) = self.app.record_spot_decision(d, ctx, None) {
                    self.save_failed("storing a decision", &e);
                }
            }
            TableEvent::HandOver(h) => match self.app.record_hand(h) {
                Ok(id) => {
                    self.hand_review.last_stored = Some(id);
                    self.hand_review.loaded = false;
                }
                Err(e) => self.save_failed("storing a hand", &e),
            },
            TableEvent::SaveLayout(draft) => {
                let i18n = &self.ui.i18n;
                let name = self.app.new_layout_copy_name(|n| {
                    i18n.tr_args("settings-layout-copy-name", &[("n", n.into())])
                });
                let r = match self.app.save_edited_layout(draft, &name) {
                    Ok((_, layout)) => Ok(layout),
                    Err(e) => {
                        taful_app::log_error!("saving the edited layout failed: {e}");
                        Err(i18n.tr("layout-edit-save-failed"))
                    }
                };
                self.table.update(cx, |t, cx| t.layout_saved(r, cx));
            }
            TableEvent::AutoReplay(on) => {
                let value = if *on { "on" } else { "off" };
                if let Err(e) = self
                    .app
                    .set_string_setting(taful_app::keys::TABLE_REPLAY, value)
                {
                    self.save_failed("storing the replay setting", &e);
                }
            }
            TableEvent::GuidedDone(id) => {
                match self.app.finish_guided(id) {
                    Ok(fin) => self.lesson.guided_unlocked = fin.unlocked,
                    Err(e) => self.save_failed("noting a guided hand", &e),
                }
                // The lesson reader shows the new state when it opens again;
                // a quiz result from before the hand is out of date.
                self.lesson.open = None;
                self.lesson.quiz = None;
            }
            TableEvent::BackToLesson(id) => {
                self.open_lesson(id);
                self.select(Screen::Lesson, window, cx);
            }
            TableEvent::ReviewHand => {
                let id = self.hand_review.last_stored.clone();
                self.select(Screen::HandReview, window, cx);
                if let Some(id) = id {
                    self.open_hand(&id);
                }
            }
        }
        cx.notify();
    }

    /// A click on the tray icon or one of its menu items.
    fn on_tray(&mut self, cmd: TrayCommand, window: &mut Window, cx: &mut Context<Self>) {
        match cmd {
            TrayCommand::Open => window.activate_window(),
            TrayCommand::Update => {
                if matches!(self.updater.status, UpdateStatus::Ready { .. }) {
                    self.install_update(cx);
                    return;
                }
                window.activate_window();
                self.settings.tab = crate::screens::settings::Tab::Updates;
                self.select(Screen::Settings, window, cx);
                self.check_updates(true, cx);
            }
            TrayCommand::Quit => cx.quit(),
        }
    }

    /// Relabels the tray menu (locale, an update became ready or went away).
    pub(crate) fn sync_tray(&self) {
        if let Some(tray) = &self.tray {
            let ready = match &self.updater.status {
                UpdateStatus::Ready { release, .. } => Some(release.version.to_string()),
                _ => None,
            };
            tray.set_labels(&self.ui.i18n, ready.as_deref());
        }
    }

    /// Stores the window's place for the next start. A window at a forced
    /// size (`TAFUL_WINDOW`) leaves it alone.
    fn store_placement(&mut self) {
        self.placement_moved = None;
        if crate::window_override().is_some() {
            return;
        }
        let Some(text) = self.placement.as_ref().map(Placement::to_setting) else {
            return;
        };
        if self.placement_stored.as_ref() == Some(&text) {
            return;
        }
        // Nothing the user would miss: logged, not shown.
        match self
            .app
            .set_string_setting(taful_app::keys::UI_WINDOW, &text)
        {
            Ok(()) => self.placement_stored = Some(text),
            Err(e) => taful_app::log_error!("storing the window's place failed: {e}"),
        }
    }

    fn exit_backup(&mut self, cx: &mut gpui::App) {
        self.store_placement();
        // A full hand left on the table keeps its graded decisions.
        for h in self.table.update(cx, |t, _| t.take_left_hands()) {
            if let Err(e) = self.app.record_hand(&h) {
                taful_app::log_error!("storing the hand on exit failed: {e}");
            }
        }
        if let Err(e) = self.app.on_exit() {
            taful_app::log_error!("backup on exit failed: {e}");
        }
    }

    /// Whether a timed exercise is on screen (the timer needs repaints).
    pub(crate) fn timer_running(&self) -> bool {
        match self.screen {
            Screen::Calc => self.calc.running(),
            Screen::Review => self.review.calc_running(),
            Screen::Ranges => self.hands_timer_running(),
            _ => false,
        }
    }

    pub(crate) fn select(&mut self, screen: Screen, window: &mut Window, cx: &mut Context<Self>) {
        if self.screen != screen {
            self.tour_reset_done = false;
            self.screen_visit += 1;
            // Leaving mid-tour counts as skipping it (before calc_leave,
            // which would otherwise be undone by the tour's resume).
            self.tour_end();
            if self.screen == Screen::Calc {
                self.calc_leave();
            }
            if self.screen == Screen::Ranges {
                self.ranges_leave();
            }
            self.screen = screen;
            crate::tour::clear_anchors();
            self.input.clear();
            self.scroll_to_top();
            if screen == Screen::Review {
                self.review_enter();
            }
            if screen == Screen::Settings {
                self.settings.optimizer_status = None;
            }
            if screen == Screen::Calc {
                self.calc_enter();
            }
            if screen == Screen::Ranges && self.tour.is_none() {
                self.ranges_enter();
            }
            if screen == Screen::Textures {
                self.textures_enter();
            }
            if screen == Screen::HandReview {
                self.hand_review_enter();
            }
            self.maybe_start_tour();
            if screen == Screen::Home {
                self.leaks = None;
            }
            if screen == Screen::Trainers {
                self.drills = None;
            }
        }
        window.focus(&self.focus);
        cx.notify();
    }

    pub(crate) fn scroll_to_top(&self) {
        self.scroll.set_offset(gpui::point(px(0.), px(0.)));
    }

    /// Edits the shared answer box.
    pub(crate) fn edit_input(&mut self, ev: &KeyDownEvent) -> KeyResult {
        let ks = &ev.keystroke;
        if ks.modifiers.control || ks.modifiers.alt || ks.modifiers.platform {
            return KeyResult::Ignored;
        }
        match ks.key.as_str() {
            "enter" => return KeyResult::Submit,
            "escape" => return KeyResult::Escape,
            "backspace" => {
                self.input.pop();
                return KeyResult::Edited;
            }
            _ => {}
        }
        let Some(ch) = ks.key_char.as_deref().and_then(|s| s.chars().next()) else {
            return KeyResult::Ignored;
        };
        let allowed = ch.is_ascii_digit()
            || (matches!(ch, '.' | ',') && !self.input.contains(['.', ',']))
            || (ch == '-' && self.input.is_empty());
        if allowed && self.input.len() < 12 {
            self.input.push(ch);
            KeyResult::Edited
        } else {
            KeyResult::Ignored
        }
    }

    pub(crate) fn on_key(
        &mut self,
        ev: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Tab, and the keys of the control it is on.
        if self.focus_key(ev, window, cx) {
            return;
        }
        // The Glossário's search field takes its own keys (D28).
        if self.glossary_typing(window, cx) {
            return;
        }
        // So do the hand logger's amount fields (D31); Enter submits.
        if self.log_typing(window, cx) {
            if ev.keystroke.key == "enter" {
                self.log_enter(cx);
            }
            return;
        }
        if self.level_question_key(ev.keystroke.key.as_str(), cx) {
            return;
        }
        if self.tour.is_some() {
            // The tour owns the keyboard: no answer is typed behind it.
            match ev.keystroke.key.as_str() {
                "escape" => self.tour_end(),
                "enter" => self.tour_next(cx),
                _ => {}
            }
            cx.notify();
            return;
        }
        // No lesson opens behind the study modes.
        if self.screen == Screen::SkillTree && self.lesson.gear_open {
            if ev.keystroke.key == "escape" {
                self.lesson.gear_open = false;
                cx.notify();
            }
            return;
        }
        // The visual style's own shortcuts come before the screens'.
        if by_style!(self.ui.style, key(self, ev, window, cx)) {
            cx.notify();
            return;
        }
        if self.screen == Screen::Table {
            self.table.update(cx, |t, cx| t.on_key(ev, window, cx));
            cx.notify();
            return;
        }
        if self.screen == Screen::Settings {
            // The theme editor's hex and name fields.
            self.theme_editor_key(ev, cx);
            cx.notify();
            return;
        }
        if self.screen == Screen::Ranges {
            let ks = &ev.keystroke;
            let plain = !(ks.modifiers.control || ks.modifiers.alt || ks.modifiers.platform);
            if plain
                && self.ranges.focus.is_focused(window)
                && self.ranges_grid_key(ks.key.as_str(), ev.is_held)
            {
                cx.notify();
                return;
            }
            // A held key repeats: it would answer hand after hand.
            if !ev.is_held && plain {
                self.ranges_key(ks.key.as_str());
            }
            cx.notify();
            return;
        }
        // Space goes on like on the table.
        if self.screen == Screen::Review
            && ev.keystroke.key == "space"
            && self.review.feedback.is_some()
        {
            if !ev.is_held {
                self.review_key(KeyResult::Submit, cx);
            }
            cx.notify();
            return;
        }
        // A review's buttons show their keys: letters answer it.
        if self.screen == Screen::Review && self.review_letter(ev) {
            cx.notify();
            return;
        }
        if self.screen == Screen::HandReview {
            self.hand_review_key(ev, cx);
            cx.notify();
            return;
        }
        // The table's letters answer the lesson's spot on screen.
        if self.screen == Screen::Lesson && self.lesson_spot_key(ev, window) {
            cx.notify();
            return;
        }
        let result = self.edit_input(ev);
        match self.screen {
            Screen::Calc => self.calc_key(result, ev.is_held, cx),
            Screen::Review => self.review_key(result, cx),
            Screen::Lesson => self.quiz_key(result, ev.is_held, window, cx),
            _ => {}
        }
        let _ = window;
        cx.notify();
    }

    /// Re-reads strings and tokens after a locale or theme change.
    pub(crate) fn set_ui(&mut self, ui: Rc<Ui>, window: &mut Window, cx: &mut Context<Self>) {
        self.palette = Palette::new(&ui.theme.colors);
        window.set_window_title(&ui.i18n.tr("window-title"));
        let table_ui = ui.clone();
        self.table.update(cx, |table, cx| {
            table.set_ui(table_ui);
            cx.notify();
        });
        self.ui = ui;
        // Rendered lesson text and quiz prompts are per locale.
        self.lesson = LessonView::default();
        self.review = ReviewView::default();
        // A status line from before the switch is in the old language.
        self.settings.message = None;
        self.sync_tray();
    }

    /// Makes a visual style active (D19) and stores the choice. Each style
    /// but Classic brings its own colors; the user's theme stays saved.
    pub(crate) fn set_style(&mut self, style: Style, window: &mut Window, cx: &mut Context<Self>) {
        let set = crate::style::layout_set(self.ui.style);
        if let Err(e) = self.app.set_style(style) {
            self.save_failed("saving the visual style", &e);
        }
        // The theme editor edits the Classic style's colors.
        self.settings.theme_editor = None;
        let locale = self.ui.i18n.locale();
        let ui = Ui::new(locale, self.app.theme(), style);
        self.set_ui(Rc::new(ui), window, cx);
        // The table's panels follow the style's own layout (D32).
        // Styles that share a panel set keep the layout on screen.
        if crate::style::layout_set(style) != set {
            let (_, layout) = self.app.active_layout(crate::style::layout_set(style));
            self.table.update(cx, |t, _| t.set_layout(layout));
        }
        self.scroll_to_top();
    }

    pub(crate) fn nav(&mut self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let (p, t, i18n) = (&self.palette, &self.ui.theme, &self.ui.i18n);
        let short = f32::from(crate::caption::viewport(window).height) < NAV_SHORT;
        let due = self.app.due_count().unwrap_or(0);
        // The lesson reader and the trainers live under another item.
        let current = self.screen.nav_item();
        let item = |i: usize, screen: Screen, cx: &mut Context<Self>| {
            let selected = screen == current;
            let label: SharedString = i18n.tr(screen.nav_key()).into();
            div()
                .id(("nav", i))
                .flex()
                .items_center()
                .justify_between()
                .px(px(t.spacing.md))
                .py(px(t.spacing.sm))
                .rounded(px(t.radii.md))
                .border_l(px(SELECTION_BAR))
                .border_color(if selected { p.accent } else { p.surface })
                .cursor_pointer()
                .text_size(px(t.text_size.md))
                .when(selected, |d| {
                    d.bg(p.surface_raised)
                        .text_color(p.text)
                        .font_weight(FontWeight::SEMIBOLD)
                })
                .when(!selected, |d| {
                    d.text_color(p.text_muted)
                        .hover(|s| s.bg(p.surface_raised).border_color(p.surface_raised))
                })
                .press(cx.listener(move |this, _, window, cx| this.select(screen, window, cx)))
                .child(label)
                .when(screen == Screen::Review && due > 0, |d| {
                    d.child(
                        div()
                            .px(px(t.spacing.sm))
                            .rounded(px(t.radii.pill))
                            .bg(p.accent)
                            .text_color(p.on_accent)
                            .text_size(px(t.text_size.sm))
                            .child(due.to_string()),
                    )
                })
        };
        let mut n = 0;
        let mut items =
            div()
                .flex()
                .flex_col()
                .gap(px(if short { t.spacing.sm } else { t.spacing.lg }));
        for (heading, screens) in crate::screen::NAV_GROUPS {
            let mut g = div().flex().flex_col().gap(px(t.spacing.xs));
            if let Some(h) = heading {
                g = g.child(
                    div()
                        .px(px(t.spacing.md))
                        .pb(px(t.spacing.xs))
                        .text_size(px(t.text_size.sm))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text_muted)
                        .child(i18n.tr(h).to_uppercase()),
                );
            }
            for &screen in screens {
                g = g.child(item(n, screen, cx));
                n += 1;
            }
            items = items.child(g);
        }
        let settings = item(n, crate::screen::NAV_BOTTOM, cx);

        div()
            .relative()
            .w(px(NAV_WIDTH))
            .h_full()
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(if short { t.spacing.md } else { t.spacing.xl }))
            .p(px(t.spacing.lg))
            .bg(p.surface)
            .border_r_1()
            .border_color(p.border)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(t.spacing.xs))
                    .px(px(t.spacing.md))
                    .child(
                        div()
                            .text_size(px(t.text_size.xl))
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.accent)
                            .child(i18n.tr("app-name")),
                    )
                    .when(!short, |d| {
                        d.child(
                            div()
                                .text_size(px(t.text_size.sm))
                                .text_color(p.text_muted)
                                .child(i18n.tr("app-tagline")),
                        )
                    }),
            )
            .child(crate::tour::anchor("nav"))
            .child(items)
            .child(div().flex_1())
            .child(settings)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(t.spacing.xs))
                    .px(px(t.spacing.md))
                    .text_size(px(t.text_size.sm))
                    .text_color(p.text_muted)
                    .when(!short, |d| d.child(i18n.tr("footer-offline")))
                    .child(i18n.tr_args(
                        "footer-version",
                        &[(
                            "version",
                            crate::updater::current_version().to_string().into(),
                        )],
                    )),
            )
            .into_any_element()
    }

    /// Opens the current screen's tour on its first visit.
    /// `TAFUL_TOUR=0` (screenshots, CI) never opens one on its own.
    pub(crate) fn maybe_start_tour(&mut self) {
        if std::env::var("TAFUL_TOUR").as_deref() == Ok("0") || self.level_question.is_some() {
            return;
        }
        if !crate::tour::is_seen(&self.tour_seen, self.screen) {
            self.tour_start();
        }
    }

    /// Opens the current screen's tour at its first step. A timed
    /// question's clock is paused while the tour is open.
    pub(crate) fn tour_start(&mut self) {
        self.tour = Some((self.screen, 0));
        if self.screen == Screen::Calc {
            self.calc_leave();
        }
        if self.screen == Screen::Ranges {
            self.ranges_leave();
        }
    }

    pub(crate) fn tour_next(&mut self, cx: &mut Context<Self>) {
        if let Some((screen, i)) = self.tour {
            if i + 1 < crate::tour::steps(screen).len() {
                self.tour = Some((screen, i + 1));
            } else {
                self.tour_end();
            }
        }
        cx.notify();
    }

    /// Closes the tour and remembers the screen as seen.
    pub(crate) fn tour_end(&mut self) {
        let Some((screen, _)) = self.tour.take() else {
            return;
        };
        if screen == Screen::Calc && self.screen == Screen::Calc {
            self.calc_enter();
        }
        if screen == Screen::Ranges && self.screen == Screen::Ranges {
            self.ranges_enter();
        }
        self.tour_seen = crate::tour::with_seen(&self.tour_seen, screen);
        if let Err(e) = self
            .app
            .set_string_setting(taful_app::keys::TOUR_SEEN, &self.tour_seen)
        {
            self.save_failed("saving the tour state", &e);
        }
    }

    /// Forgets every seen tour; each screen shows its tour again.
    pub(crate) fn tour_reset(&mut self) {
        self.tour_seen.clear();
        self.tour_reset_done = true;
        if let Err(e) = self.app.set_string_setting(taful_app::keys::TOUR_SEEN, "") {
            self.save_failed("resetting the tours", &e);
        }
    }

    /// The coach mark over the anchored element (or centered when the
    /// anchor is not on screen, e.g. a quiz that is already open).
    pub(crate) fn tour_overlay(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        const CARD_W: f32 = 360.;
        const GAP: f32 = 12.;
        // Room kept for the card (its height is known only after layout).
        const CARD_H: f32 = 260.;
        let (screen, i) = self.tour?;
        let steps = crate::tour::steps(screen);
        let step = steps.get(i)?;
        let (p, t, i18n) = (&self.palette, &self.ui.theme, &self.ui.i18n);
        let vp = window.viewport_size();
        let (vw, vh) = (f32::from(vp.width), f32::from(vp.height));
        let bounds = crate::tour::anchor_bounds(step.anchor);
        if bounds.is_none() && crate::tour::retry_once(screen, i) {
            // The anchor may paint this frame; point at it on the next one.
            window.request_animation_frame();
        }
        let last = i + 1 == steps.len();
        // Each step fades in.
        let fade_id = gpui::ElementId::Name(format!("tour_{}_{i}", screen.id()).into());
        let card = div()
            .id("tour_card")
            .occlude()
            .absolute()
            .w(px(CARD_W))
            .flex()
            .flex_col()
            .gap(px(t.spacing.sm))
            .p(px(t.spacing.lg))
            .rounded(px(t.radii.lg))
            .bg(p.surface_raised)
            .border_1()
            .border_color(p.accent)
            .shadow_lg()
            .child(crate::widgets::eyebrow(
                i18n.tr_args(
                    "tour-step",
                    &[("n", (i + 1).into()), ("total", steps.len().into())],
                ),
                &self.ui,
                p,
            ))
            .child(crate::widgets::title(i18n.tr(step.title), &self.ui))
            .child(
                div()
                    .text_size(px(t.text_size.md))
                    .line_height(px(t.text_size.md * 1.5))
                    .child(i18n.tr(step.body)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pt(px(t.spacing.sm))
                    .child(
                        div()
                            .id("tour_skip")
                            .text_size(px(t.text_size.sm))
                            .text_color(p.text_muted)
                            .cursor_pointer()
                            .hover(|s| s.text_color(p.text))
                            .when(!last, |d| d.child(i18n.tr("tour-skip")))
                            .press(cx.listener(|this, _, _, cx| {
                                this.tour_end();
                                cx.notify();
                            })),
                    )
                    .child(
                        crate::widgets::button(
                            "tour_next",
                            i18n.tr(if last { "tour-done" } else { "tour-next" }),
                            true,
                            &self.ui,
                            p,
                        )
                        .press(cx.listener(|this, _, _, cx| this.tour_next(cx))),
                    ),
            );
        let Some(b) = bounds else {
            return Some(crate::motion::fade_in(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(card.relative()),
                fade_id,
            ));
        };
        let (bx, by) = (f32::from(b.origin.x), f32::from(b.origin.y));
        let (bw, bh) = (f32::from(b.size.width), f32::from(b.size.height));
        let ring = div()
            .absolute()
            .left(px(bx - 4.))
            .top(px(by - 4.))
            .w(px(bw + 8.))
            .h(px(bh + 8.))
            .rounded(px(t.radii.lg))
            .border_2()
            .border_color(p.accent);
        let clamp_x = |x: f32| x.clamp(GAP, (vw - CARD_W - GAP).max(GAP));
        // The card always stays inside the window, even when the anchor
        // is scrolled out of view (e.g. the quiz button under a long text).
        // Below the title bar (D22).
        let top_min = crate::caption::HEIGHT + GAP;
        let clamp_y = |y: f32| y.clamp(top_min, (vh - CARD_H - GAP).max(top_min));
        // Tall anchors (nav, felt): beside them; others: below, or above
        // when there is no room below.
        // `None`: above the anchor, the card's bottom edge on its top.
        let (x, top) = if bh > vh * 0.5 && bx + bw + GAP + CARD_W < vw {
            (bx + bw + GAP, Some(by + 40.))
        } else if bh > vh * 0.5 && bx > CARD_W + GAP {
            (bx - CARD_W - GAP, Some(by + 40.))
        } else if by + bh + GAP + CARD_H < vh {
            (clamp_x(bx), Some(by + bh + GAP))
        } else if by - GAP - CARD_H >= top_min && by <= vh {
            (clamp_x(bx), None)
        } else {
            (clamp_x(bx), Some(by - GAP - CARD_H))
        };
        let card = match top {
            Some(y) => card.left(px(x)).top(px(clamp_y(y))),
            None => card.left(px(x)).bottom(px(vh - by + GAP)),
        };
        Some(crate::motion::fade_in(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .child(ring)
                .child(card),
            fade_id,
        ))
    }

    /// Screen title plus a one-line "what is this screen" subtitle.
    pub(crate) fn header(&self, cx: &mut Context<Self>) -> AnyElement {
        let (p, t, i18n) = (&self.palette, &self.ui.theme, &self.ui.i18n);
        let subtitle = matches!(
            self.screen,
            Screen::Home
                | Screen::SkillTree
                | Screen::Trainers
                | Screen::Calc
                | Screen::Ranges
                | Screen::Textures
                | Screen::HandReview
                | Screen::Review
                | Screen::Settings
        );
        let title = div()
            .flex_none()
            .text_size(px(t.text_size.xl))
            .font_weight(FontWeight::BOLD)
            .child(i18n.tr(self.screen.nav_key()));
        let tour = self.tour_replay(cx);
        let body = subtitle.then(|| {
            div()
                .text_size(px(t.text_size.md))
                .text_color(p.text_muted)
                .child(i18n.tr(self.screen.body_key()))
        });
        // A trainer or the settings: title, description and Tour on one
        // line, which leaves the columns the height (#154).
        if self.screen.workbench() {
            return div()
                .relative()
                .flex()
                .items_center()
                .gap(px(t.spacing.md))
                .child(crate::tour::anchor("screen_title"))
                .child(
                    // A narrow pane puts the description on its own line.
                    div()
                        .flex()
                        .flex_shrink()
                        .min_w_0()
                        .flex_wrap()
                        .items_center()
                        .gap_x(px(t.spacing.md))
                        .child(title)
                        .children(body.map(|b| b.flex_shrink().min_w_0())),
                )
                .child(tour)
                .into_any_element();
        }
        div()
            .relative()
            .flex()
            .flex_col()
            .gap(px(t.spacing.xs))
            .child(crate::tour::anchor("screen_title"))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(t.spacing.md))
                    .child(title)
                    .child(tour),
            )
            .children(body)
            .into_any_element()
    }

    /// The pill that plays the screen's tour again.
    pub(crate) fn tour_replay(&self, cx: &mut Context<Self>) -> AnyElement {
        let (p, t, i18n) = (&self.palette, &self.ui.theme, &self.ui.i18n);
        div()
            .id("tour_replay")
            .flex_none()
            .px(px(t.spacing.sm))
            .rounded(px(t.radii.pill))
            .border_1()
            .border_color(p.border)
            .text_size(px(t.text_size.sm))
            .text_color(p.text_muted)
            .cursor_pointer()
            .hover(|s| s.border_color(p.accent).text_color(p.text))
            .press(cx.listener(|this, _, _, cx| {
                this.tour_start();
                cx.notify();
            }))
            .child(format!("? {}", i18n.tr("tour-replay")))
            .into_any_element()
    }

    /// The current screen's body, without title or scrolling. Home, the
    /// lessons tree and the table are drawn by the active visual style.
    pub(crate) fn screen_body(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.view_h = f32::from(crate::caption::viewport(window).height);
        match self.screen {
            Screen::Home => by_style!(self.ui.style, home(self, cx)),
            Screen::SkillTree => by_style!(self.ui.style, lessons(self, cx)),
            Screen::Lesson => self.lesson_view(cx),
            Screen::Trainers => self.drills_view(cx),
            Screen::Calc => self.calc_view(cx),
            Screen::Ranges => self.ranges_view(cx),
            Screen::Textures => self.textures_view(cx),
            Screen::Settings => self.settings_view(window, cx),
            Screen::Table => self.table.clone().into_any_element(),
            Screen::HandReview => self.hand_review_view(cx),
            Screen::Review => self.review_view(cx),
        }
    }

    /// Classic's frame: the navigation rail and the content pane.
    pub(crate) fn frame_classic(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let content = self.content(window, cx);
        let nav = self.nav(window, cx);
        div()
            .size_full()
            .flex()
            .child(nav)
            .child(content)
            .into_any_element()
    }

    pub(crate) fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (xl, xxl, gap) = {
            let t = &self.ui.theme;
            (t.spacing.xl, t.spacing.xxl, t.spacing.lg)
        };
        let viewport = f32::from(crate::caption::viewport(window).width);
        let pane = (viewport - NAV_WIDTH).max(0.);
        if self.screen.workbench()
            || matches!(
                self.screen,
                Screen::Table | Screen::HandReview | Screen::Review
            )
        {
            // Screens with a table, the trainers and the settings take the
            // whole pane (no reading column).
            let pane = if self.screen.workbench() {
                pane.min(WORKBENCH_MAX_WIDTH + 2. * xxl)
            } else {
                pane
            };
            self.room_w = (pane - 2. * xxl).max(0.);
            let body = self.screen_body(window, cx);
            return div()
                .id("content_wide")
                .flex_1()
                .h_full()
                .flex()
                .flex_col()
                .overflow_y_scroll()
                .track_scroll(&self.scroll)
                .child(crate::motion::fade_in(
                    div()
                        .flex()
                        .flex_col()
                        .flex_none()
                        // A definite width: a card or a row that wraps
                        // needs one to wrap at.
                        .w(px(pane))
                        .gap(px(gap))
                        .p(px(xxl))
                        // A narrow review has its title in its strip.
                        .when(!self.review_compact(), |d| d.child(self.header(cx)))
                        .child(body),
                    ("screen_fade", self.screen_visit),
                ))
                .into_any_element();
        }
        let column_width = pane.min(CONTENT_MAX_WIDTH + 2. * xxl);
        self.room_w = (column_width - 2. * xxl).max(0.);
        let body = self.screen_body(window, cx);
        div()
            .id("content")
            .flex_1()
            .h_full()
            .flex()
            .flex_col()
            .items_center()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(crate::motion::fade_in(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .gap(px(xl))
                    // A definite width: text measured under `w_full` + `max_w`
                    // wraps at the unclamped width and the column comes out
                    // too short to scroll to its end.
                    .w(px(column_width))
                    .p(px(xxl))
                    // The lesson page opens with its own heading (#155).
                    .when(self.screen != Screen::Lesson, |d| d.child(self.header(cx)))
                    .child(body),
                ("screen_fade", self.screen_visit),
            ))
            .into_any_element()
    }

    /// Stores and applies the animation level (settings).
    pub(crate) fn set_motion(&mut self, m: crate::motion::Motion) {
        crate::motion::set(m);
        if let Err(e) = self
            .app
            .set_string_setting(taful_app::keys::UI_ANIMATIONS, m.setting())
        {
            self.save_failed("storing the animation setting", &e);
        }
    }

    /// Stores and applies the animation speed (settings).
    pub(crate) fn set_motion_speed(&mut self, s: crate::motion::Speed) {
        crate::motion::set_speed(s);
        if let Err(e) = self
            .app
            .set_string_setting(taful_app::keys::UI_ANIMATION_SPEED, s.setting())
        {
            self.save_failed("storing the animation speed", &e);
        }
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::tour::begin_frame();
        self.focus_begin_frame(window, cx);
        let caption = crate::caption::bar(&self.palette, window);
        if self.screen == Screen::Lesson {
            self.lesson_prepare();
        }
        let frame = by_style!(self.ui.style, frame(self, window, cx));
        let popover = layer(focus::MENU, || self.study_popover(window, cx));
        let tour = layer(focus::DIALOG, || self.tour_overlay(window, cx));
        let level_question = layer(focus::DIALOG, || self.level_question_overlay(window, cx));
        let update_card = self.update_card(window, cx);
        let notice = self.notice_card(cx);
        div()
            .relative()
            .size_full()
            .flex()
            .bg(self.palette.background)
            .text_color(self.palette.text)
            .when_some(crate::style::font_family(self.ui.style), |d, family| {
                d.font_family(family)
            })
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            // The styles draw below the title bar (D22), laid out exactly as
            // in a window without it.
            .pt(px(crate::caption::HEIGHT))
            .child(frame)
            .child(div().absolute().top_0().left_0().w_full().child(caption))
            .children(popover)
            // The question is modal: the update card stays under its scrim.
            .children(update_card)
            .children(level_question)
            .children(tour)
            .children(notice)
            .child(self.focus_overlay(cx))
    }
}
