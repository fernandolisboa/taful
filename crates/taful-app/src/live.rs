//! A hand logged at a live table (D31, #107): the user sets the table
//! (players, hero's position, blinds, stacks, hero's cards), then enters
//! every action in order and the board as the streets come. The rules
//! engine checks each entry, so a logged hand is always legal.
//!
//! Opponents' cards are unknown unless the user writes them down (at
//! showdown, say): the engine holds placeholders for them that never
//! collide with a known card or the board, and the replay stores them
//! empty, like an imported hand's. A finished hand is graded and stored
//! the way an imported one is ([`crate::import`]).

use std::sync::Arc;

pub use taful_core::action::{Action, Street};
pub use taful_core::cards::{Card, CardSet, Hand, Rank, Suit};
use taful_core::config::{BB_CHIPS, Blinds, Chips, Format, GameConfig, Rake, Stacks};
pub use taful_core::engine::{ActionBounds, EngineError, GameState, Phase};
use taful_core::eval::RsPokerEvaluator;
pub use taful_core::position::{Position, Seat};
use taful_store::Millis;

use crate::hand::Replay;
use crate::hand_history::{Amount, Site};
use crate::import::{ImportedHand, MAX_CHIPS, Session, chips, fill_holes};
use crate::services::App;
use crate::training::Trainers;
use crate::{Error, Result};

/// Hands' `mode` for logged hands.
pub const MODE: &str = "logged";

/// Players a table can deal in.
pub const PLAYERS: std::ops::RangeInclusive<usize> = 2..=9;

/// The button's seat in a logged hand (seats are numbered from it).
const BUTTON: Seat = 0;

/// What the user sets before the first action. Money is in hundredths of
/// the table's currency (cents), as typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveSetup {
    /// Players dealt in.
    pub players: usize,
    pub hero: Position,
    pub sb: Amount,
    pub bb: Amount,
    /// Every seat's stack at the start, by seat ([`LiveSetup::seat_of`]).
    pub stacks: Vec<Amount>,
    pub hero_cards: Hand,
}

impl LiveSetup {
    /// The seat at `position` on a table of `players` (the button is seat
    /// 0, the small blind seat 1…).
    pub fn seat_of(players: usize, position: Position) -> Option<Seat> {
        (0..players).find(|&s| Position::of(players, BUTTON, s) == position)
    }

    /// Positions of a table of `players`, in seat order.
    pub fn positions(players: usize) -> Vec<Position> {
        (0..players)
            .map(|s| Position::of(players, BUTTON, s))
            .collect()
    }
}

/// Why a setup or an entry was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiveError {
    /// Not 2–9 players, or the position is not at such a table.
    Players,
    /// A blind is zero, or the small blind is above the big blind.
    Blinds,
    /// That seat's stack is zero or absurdly large.
    Stack(Seat),
    /// A card is already hero's, an opponent's, or on the board.
    CardTaken,
    /// Not the right number of cards for the street.
    CardCount,
    /// A bet or raise below the minimum.
    BelowMinimum,
    /// The engine refused it (out of turn, below the minimum raise…).
    Engine(EngineError),
}

impl LiveError {
    /// Stable id (i18n `live-error-<id>`).
    pub fn id(&self) -> &'static str {
        match self {
            LiveError::Players => "players",
            LiveError::Blinds => "blinds",
            LiveError::Stack(_) => "stack",
            LiveError::CardTaken => "card-taken",
            LiveError::CardCount => "card-count",
            LiveError::BelowMinimum => "below-minimum",
            LiveError::Engine(_) => "engine",
        }
    }
}

impl From<EngineError> for LiveError {
    fn from(e: EngineError) -> Self {
        LiveError::Engine(e)
    }
}

/// One entry, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Act(Action),
    /// A street came: this many cards of [`LiveHand::board`].
    Deal(usize),
}

/// A hand being logged.
#[derive(Debug, Clone)]
pub struct LiveHand {
    config: GameConfig,
    /// The table's big blind in money (amounts typed are scaled by it).
    bb: Amount,
    hero: Seat,
    /// Hole cards the user knows: hero's, and any written down.
    known: Vec<Option<Hand>>,
    board: Vec<Card>,
    steps: Vec<Step>,
    /// The table after every step (unknown cards are placeholders).
    state: GameState,
    started_at: Millis,
    /// Makes the stored hand's id unique (with `started_at`).
    nonce: u64,
}

impl LiveHand {
    pub fn new(setup: &LiveSetup, started_at: Millis, nonce: u64) -> Result<LiveHand, LiveError> {
        let n = setup.players;
        if !PLAYERS.contains(&n) || setup.stacks.len() != n {
            return Err(LiveError::Players);
        }
        let hero = LiveSetup::seat_of(n, setup.hero).ok_or(LiveError::Players)?;
        if setup.sb == 0 || setup.bb == 0 || setup.sb > setup.bb {
            return Err(LiveError::Blinds);
        }
        let stacks: Vec<Chips> = setup.stacks.iter().map(|&a| chips(a, setup.bb)).collect();
        if let Some(s) = stacks.iter().position(|&c| c == 0 || c >= MAX_CHIPS) {
            return Err(LiveError::Stack(s));
        }
        let config = GameConfig {
            table_size: n as u8,
            format: Format::Cash,
            blinds: Blinds {
                sb: chips(setup.sb, setup.bb).max(1),
                bb: BB_CHIPS,
                ante: 0,
                ante_kind: Default::default(),
            },
            stacks: Stacks::PerSeat { chips: stacks },
            rake: Rake::ZERO,
        };
        config
            .validate()
            .map_err(|e| LiveError::Engine(EngineError::InvalidConfig(format!("{e:?}"))))?;
        let mut known = vec![None; n];
        known[hero] = Some(setup.hero_cards);
        let state = deal(&config, &known, &[])?;
        Ok(LiveHand {
            config,
            bb: setup.bb,
            hero,
            known,
            board: Vec::new(),
            steps: Vec::new(),
            state,
            started_at,
            nonce,
        })
    }

    /// The table now. Opponents' unknown cards are placeholders: see
    /// [`LiveHand::unknown`].
    pub fn state(&self) -> &GameState {
        &self.state
    }

    pub fn hero(&self) -> Seat {
        self.hero
    }

    pub fn config(&self) -> &GameConfig {
        &self.config
    }

    /// Seats whose cards the user has not written down.
    pub fn unknown(&self) -> Vec<bool> {
        self.known.iter().map(Option::is_none).collect()
    }

    pub fn known(&self, seat: Seat) -> Option<Hand> {
        self.known.get(seat).copied().flatten()
    }

    /// Cards that cannot be picked again: known hole cards and the board.
    pub fn used(&self) -> CardSet {
        let mut used = CardSet::from_cards(&self.board);
        for h in self.known.iter().flatten() {
            used = used.union(h.mask());
        }
        used
    }

    /// The street whose cards the table waits for.
    pub fn needs_board(&self) -> Option<Street> {
        match self.state.phase() {
            Phase::NeedsBoard(st) => Some(st),
            _ => None,
        }
    }

    /// How many cards the waiting street takes (3 for the flop).
    pub fn cards_needed(&self) -> usize {
        self.needs_board()
            .map_or(0, |st| st.board_len() - self.board.len())
    }

    pub fn is_finished(&self) -> bool {
        self.state.phase() == Phase::Finished
    }

    /// Whether anything was entered after the setup.
    pub fn has_steps(&self) -> bool {
        !self.steps.is_empty()
    }

    /// What the player to act may do.
    pub fn bounds(&self) -> Option<ActionBounds> {
        self.state.bounds()
    }

    /// Chips (1 bb = 100) of a typed amount.
    pub fn to_chips(&self, money: Amount) -> Chips {
        chips(money, self.bb)
    }

    /// A chip amount in the table's money (hundredths), rounded.
    pub fn to_money(&self, c: Chips) -> Amount {
        (u128::from(c) * u128::from(self.bb) + u128::from(BB_CHIPS) / 2) as Amount
            / Amount::from(BB_CHIPS as u32)
    }

    /// The bet or raise to a street total of `money` for the player to
    /// act: all-in at or above their stack. Typed amounts that round a
    /// chip or two under the minimum raise count as the minimum.
    pub fn aggressive(&self, money: Amount) -> Result<Action, LiveError> {
        let b = self
            .bounds()
            .ok_or(LiveError::Engine(EngineError::WrongPhase))?;
        let (Some(min), Some(max)) = (b.min_to, b.max_to) else {
            return Err(LiveError::Engine(EngineError::IllegalAction(
                "no raise allowed".into(),
            )));
        };
        let to = self.to_chips(money);
        if to >= max {
            return Ok(Action::AllIn);
        }
        let to = if to < min && min - to <= 2 { min } else { to };
        if to < min {
            return Err(LiveError::BelowMinimum);
        }
        Ok(if b.is_bet {
            Action::Bet(to)
        } else {
            Action::Raise(to)
        })
    }

    /// Enter the next action (the engine checks it).
    pub fn act(&mut self, action: Action) -> Result<(), LiveError> {
        self.state = self.state.apply(action)?;
        self.steps.push(Step::Act(action));
        Ok(())
    }

    /// Enter the waiting street's cards.
    pub fn deal(&mut self, cards: &[Card]) -> Result<(), LiveError> {
        if cards.is_empty() || cards.len() != self.cards_needed() {
            return Err(LiveError::CardCount);
        }
        let set = CardSet::from_cards(cards);
        if set.len() != cards.len() || set.intersects(self.used()) {
            return Err(LiveError::CardTaken);
        }
        let mut next = self.clone();
        next.board.extend_from_slice(cards);
        next.steps.push(Step::Deal(cards.len()));
        next.rebuild()?;
        *self = next;
        Ok(())
    }

    /// Write down (or clear) an opponent's cards.
    pub fn set_known(&mut self, seat: Seat, hand: Option<Hand>) -> Result<(), LiveError> {
        if seat == self.hero || seat >= self.known.len() {
            return Err(LiveError::Players);
        }
        let mut next = self.clone();
        next.known[seat] = None;
        if let Some(h) = hand
            && next.used().intersects(h.mask())
        {
            return Err(LiveError::CardTaken);
        }
        next.known[seat] = hand;
        next.rebuild()?;
        *self = next;
        Ok(())
    }

    /// Take back the last entry. False when there is none.
    pub fn undo(&mut self) -> bool {
        let Some(step) = self.steps.pop() else {
            return false;
        };
        if let Step::Deal(n) = step {
            self.board.truncate(self.board.len() - n);
        }
        self.rebuild().expect("a prefix of a legal hand is legal");
        true
    }

    /// Replay every entry on a fresh deal (placeholders change as cards
    /// become known).
    fn rebuild(&mut self) -> Result<(), LiveError> {
        let mut s = deal(&self.config, &self.known, &self.board)?;
        let mut dealt = 0;
        for step in &self.steps {
            s = match *step {
                Step::Act(a) => s.apply(a)?,
                Step::Deal(n) => {
                    let s = s.deal_board(&self.board[dealt..dealt + n])?;
                    dealt += n;
                    s
                }
            };
        }
        self.state = s;
        Ok(())
    }

    /// Hero's result in bb, once the hand is over and it is known: no
    /// showdown, or every player at showdown has cards written down.
    pub fn hero_net_bb(&self) -> Option<f64> {
        if !self.is_finished() {
            return None;
        }
        let players = self.state.players();
        if players[self.hero].folded {
            return Some(-(players[self.hero].total_commit as f64) / BB_CHIPS as f64);
        }
        let contenders: Vec<Seat> = (0..players.len()).filter(|&s| !players[s].folded).collect();
        if contenders.len() > 1 && contenders.iter().any(|&s| self.known[s].is_none()) {
            return None;
        }
        let net = self.state.settle(&RsPokerEvaluator).ok()?.net[self.hero];
        Some(net as f64 / BB_CHIPS as f64)
    }

    /// Opponents still in at the end whose cards are not written down
    /// (asked for at showdown).
    pub fn showdown_unknown(&self) -> Vec<Seat> {
        if !self.is_finished() {
            return Vec::new();
        }
        let players = self.state.players();
        let live: Vec<Seat> = (0..players.len()).filter(|&s| !players[s].folded).collect();
        if live.len() < 2 {
            return Vec::new();
        }
        live.into_iter()
            .filter(|&s| self.known[s].is_none())
            .collect()
    }

    /// Grade the finished hand (rivers may be solved: run it off the UI
    /// thread).
    pub fn grade(&self, trainers: &Trainers) -> Result<ImportedHand> {
        if !self.is_finished() {
            return Err(Error::NotFound("the logged hand is not over".into()));
        }
        let engine = |e: EngineError| Error::NotFound(format!("logged hand: {e}"));
        let start = deal(&self.config, &self.known, &self.board)
            .map_err(|e| Error::NotFound(format!("logged hand: {e:?}")))?;
        let mut session = Session::new(
            &trainers.preflop,
            trainers.post(),
            start,
            self.hero,
            self.known.clone(),
        );
        let mut dealt = 0;
        for step in &self.steps {
            match *step {
                Step::Act(a) => session.act(a).map_err(engine)?,
                Step::Deal(n) => {
                    session
                        .deal(&self.board[dealt..dealt + n])
                        .map_err(engine)?;
                    dealt += n;
                }
            }
        }
        let (state, decisions, ungraded) = session.finish();
        Ok(ImportedHand {
            site: Site::Live,
            external_id: format!("{}-{:016x}", self.started_at, self.nonce),
            played_at: Some(self.started_at),
            config: self.config.clone(),
            replay: Replay {
                button: BUTTON,
                holes: self
                    .known
                    .iter()
                    .map(|k| k.map(|h| h.to_string()).unwrap_or_default())
                    .collect(),
                board: state.board().iter().map(Card::to_string).collect(),
                history: state.history().to_string(),
            },
            hero: self.hero,
            decisions,
            ungraded,
            hero_folded: state.players()[self.hero].folded,
            hero_net_bb: self.hero_net_bb(),
        })
    }
}

/// A fresh deal with `known` hole cards and placeholders for the rest.
fn deal(
    config: &GameConfig,
    known: &[Option<Hand>],
    board: &[Card],
) -> Result<GameState, LiveError> {
    let holes: Vec<Option<Hand>> = fill_holes(known, board).into_iter().map(Some).collect();
    Ok(GameState::new_with_holes(
        config.clone(),
        BUTTON,
        0,
        &holes,
    )?)
}

/// A logged hand to grade off the UI thread: [`LiveJob::run`], then
/// [`App::record_logged`] on the UI thread.
pub struct LiveJob {
    trainers: Arc<Trainers>,
    hand: LiveHand,
}

impl LiveJob {
    pub fn run(self) -> Result<ImportedHand> {
        self.hand.grade(&self.trainers)
    }
}

impl App {
    /// A new hand to log, started now.
    pub fn live_hand(&mut self, setup: &LiveSetup) -> std::result::Result<LiveHand, LiveError> {
        let nonce = self.next_seed();
        LiveHand::new(setup, self.now(), nonce)
    }

    /// Grading of a finished logged hand, to [`LiveJob::run`] off the UI
    /// thread.
    pub fn live_job(&mut self, hand: LiveHand) -> Result<LiveJob> {
        Ok(LiveJob {
            trainers: self.trainers()?,
            hand,
        })
    }

    /// Store a graded logged hand; its id, to open in hand review.
    pub fn record_logged(&mut self, hand: &ImportedHand) -> Result<String> {
        let mut id = None;
        self.store.atomic(|_| {
            id = Some(self.record_imported(hand)?);
            Ok::<_, Error>(())
        })?;
        Ok(id.expect("stored"))
    }
}

/// An amount typed by the user, in hundredths: `300`, `2,5`, `2.50`,
/// `1.000` or `1.000,50` (a lone separator before exactly three digits
/// groups thousands). `None` when it is not a plain positive amount.
pub fn parse_amount(text: &str) -> Option<Amount> {
    let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    if t.is_empty()
        || !t
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == ',')
    {
        return None;
    }
    let seps: Vec<usize> = t
        .char_indices()
        .filter(|(_, c)| *c == '.' || *c == ',')
        .map(|(i, _)| i)
        .collect();
    let decimal = match seps.last() {
        None => None,
        Some(&last) => {
            let kinds: std::collections::HashSet<char> =
                seps.iter().map(|&i| t.as_bytes()[i] as char).collect();
            let after = t.len() - last - 1;
            if kinds.len() == 2 || (seps.len() == 1 && after != 3) {
                Some(last)
            } else {
                None
            }
        }
    };
    let (int, frac) = match decimal {
        Some(i) => (&t[..i], &t[i + 1..]),
        None => (t.as_str(), ""),
    };
    // Thousands groups: every group after the first has three digits.
    let groups: Vec<&str> = int.split(['.', ',']).collect();
    if groups[0].is_empty() && groups.len() > 1
        || groups.iter().skip(1).any(|g| g.len() != 3)
        || frac.len() > 2
        || frac.contains(['.', ','])
    {
        return None;
    }
    let int: String = groups.concat();
    let whole: Amount = if int.is_empty() { 0 } else { int.parse().ok()? };
    let cents: Amount = match frac.len() {
        0 => 0,
        1 => frac.parse::<Amount>().ok()? * 10,
        _ => frac.parse().ok()?,
    };
    whole
        .checked_mul(100)?
        .checked_add(cents)
        .filter(|&a| a > 0)
}

/// An amount in hundredths as the user types it: `300`, `2,50` with a
/// `decimal` comma, `2.50` with a point.
pub fn format_amount(a: Amount, decimal: char) -> String {
    match a % 100 {
        0 => (a / 100).to_string(),
        c => format!("{}{decimal}{c:02}", a / 100),
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::model::Grade;
    use crate::services::tests::app_at;

    fn hand(s: &str) -> Hand {
        s.parse().unwrap()
    }

    fn cards(s: &str) -> Vec<Card> {
        taful_core::cards::parse_cards(s).unwrap()
    }

    /// 6 players at 1/2 with $200 each, hero on the button with `cards`.
    fn setup(hero: Position, cards: &str) -> LiveSetup {
        LiveSetup {
            players: 6,
            hero,
            sb: 100,
            bb: 200,
            stacks: vec![20_000; 6],
            hero_cards: hand(cards),
        }
    }

    fn trainers() -> Trainers {
        Trainers::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/postflop"))
            .unwrap()
    }

    #[test]
    fn amounts() {
        for (t, want) in [
            ("300", Some(30_000)),
            ("2,5", Some(250)),
            ("2.50", Some(250)),
            ("1.000", Some(100_000)),
            ("1,000", Some(100_000)),
            ("1.000,50", Some(100_050)),
            ("1,000.50", Some(100_050)),
            (" 15 ", Some(1_500)),
            (",5", Some(50)),
            ("0", None),
            ("", None),
            ("abc", None),
            ("1,2,3", None),
            ("2.555", Some(255_500)),
            ("2.5555", None),
            ("-5", None),
        ] {
            assert_eq!(parse_amount(t), want, "{t:?}");
        }
        assert_eq!(format_amount(30_000, ','), "300");
        assert_eq!(format_amount(250, ','), "2,50");
        assert_eq!(format_amount(205, '.'), "2.05");
    }

    #[test]
    fn setup_is_checked() {
        let ok = setup(Position::Btn, "AsKd");
        assert!(LiveHand::new(&ok, 0, 0).is_ok());
        let bad = |f: &dyn Fn(&mut LiveSetup)| {
            let mut s = ok.clone();
            f(&mut s);
            LiveHand::new(&s, 0, 0).unwrap_err()
        };
        assert_eq!(bad(&|s| s.players = 1), LiveError::Players);
        assert_eq!(bad(&|s| s.sb = 300), LiveError::Blinds);
        assert_eq!(bad(&|s| s.stacks[3] = 0), LiveError::Stack(3));
        // Heads-up has no UTG.
        assert_eq!(
            bad(&|s| {
                s.players = 2;
                s.stacks.truncate(2);
                s.hero = Position::Utg;
            }),
            LiveError::Players
        );
        let h = LiveHand::new(&ok, 0, 0).unwrap();
        assert_eq!(h.state().position(h.hero()), Position::Btn);
        assert_eq!(h.state().players()[h.hero()].hole, hand("AsKd"));
        assert_eq!(h.to_chips(200), 100);
        assert_eq!(h.to_money(250), 500);
    }

    #[test]
    fn entries_are_checked_and_undone() {
        let mut h = LiveHand::new(&setup(Position::Btn, "AsKd"), 0, 0).unwrap();
        // UTG acts first: the engine refuses a check facing the blind.
        assert!(matches!(h.act(Action::Check), Err(LiveError::Engine(_))));
        h.act(Action::Fold).unwrap();
        // A raise below the minimum is refused; $5 = 2.5 bb is fine.
        assert!(h.act(Action::Raise(150)).is_err());
        assert_eq!(h.aggressive(300), Err(LiveError::BelowMinimum));
        assert_eq!(h.aggressive(500).unwrap(), Action::Raise(250));
        h.act(h.aggressive(500).unwrap()).unwrap();
        // More than the stack is all-in.
        assert_eq!(h.aggressive(1_000_000).unwrap(), Action::AllIn);
        assert!(h.undo());
        assert!(h.undo());
        assert!(!h.state().players()[3].folded);
        assert!(!h.undo());
    }

    #[test]
    fn board_and_known_cards() {
        let mut h = LiveHand::new(&setup(Position::Btn, "AsKd"), 0, 0).unwrap();
        // UTG, HJ, CO fold; hero opens; SB folds; BB calls.
        for a in [Action::Fold, Action::Fold, Action::Fold] {
            h.act(a).unwrap();
        }
        h.act(Action::Raise(250)).unwrap();
        h.act(Action::Fold).unwrap();
        h.act(Action::Call).unwrap();
        assert_eq!(h.needs_board(), Some(Street::Flop));
        assert_eq!(h.cards_needed(), 3);
        assert_eq!(h.deal(&cards("Td9d")), Err(LiveError::CardCount));
        assert_eq!(h.deal(&cards("AsTd9d")), Err(LiveError::CardTaken));
        // Any free card works, even one a placeholder held.
        let placeholder = h.state().players()[2].hole;
        let flop = [placeholder.cards()[0], cards("Td")[0], cards("9d")[0]];
        h.deal(&flop).unwrap();
        assert_eq!(h.state().board(), &flop);
        assert!(
            !h.state().players()[2]
                .hole
                .mask()
                .intersects(CardSet::from_cards(&flop))
        );
        // Check it down.
        for street in ["2c", "3s"] {
            h.act(Action::Check).unwrap();
            h.act(Action::Check).unwrap();
            h.deal(&cards(street)).unwrap();
        }
        h.act(Action::Check).unwrap();
        h.act(Action::Check).unwrap();
        assert!(h.is_finished());
        // Showdown against unknown cards: no result until they are known.
        assert_eq!(h.showdown_unknown(), vec![2]);
        assert_eq!(h.hero_net_bb(), None);
        assert_eq!(
            h.set_known(2, Some(hand("AsQs"))),
            Err(LiveError::CardTaken)
        );
        h.set_known(2, Some(hand("5c4h"))).unwrap();
        assert!(h.showdown_unknown().is_empty());
        // A-K kicker wins the 5.5 bb pot: put in 2.5, takes 5.5.
        assert_eq!(h.hero_net_bb(), Some(3.0));
        // Undo the last check: not over any more.
        assert!(h.undo());
        assert!(!h.is_finished());
    }

    #[test]
    fn a_logged_hand_is_graded_stored_and_reopened() {
        let (mut a, _) = app_at(1_000_000);
        a.set_library_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/postflop"));
        // Hero on the button with 72o opens: a mistake the chart grades.
        let mut h = a.live_hand(&setup(Position::Btn, "7c2d")).unwrap();
        for act in [Action::Fold, Action::Fold, Action::Fold] {
            h.act(act).unwrap();
        }
        h.act(h.aggressive(600).unwrap()).unwrap(); // $6 = 3 bb, maps to 2.5 bb
        h.act(Action::Fold).unwrap();
        h.act(Action::Fold).unwrap();
        assert!(h.is_finished());
        assert_eq!(h.hero_net_bb(), Some(1.5));

        let graded = a.live_job(h).unwrap().run().unwrap();
        assert_eq!(graded.decisions.len(), 1);
        assert_eq!(graded.ungraded, None);
        let d = &graded.decisions[0].graded;
        assert_eq!(d.actions[d.chosen], Action::Raise(250));
        assert!(d.grade > Grade::Correct, "{:?}", d.grade);
        let id = a.record_logged(&graded).unwrap();

        let list = a.recent_hands().unwrap();
        let s = list.iter().find(|s| s.id == id).expect("listed");
        assert_eq!(s.source, Some(Site::Live));
        assert_eq!(s.hero_net_bb, Some(1.5));
        let review = a.hand_review(&id).unwrap();
        assert_eq!(review.decisions.len(), 1);
        assert_eq!(review.unknown.iter().filter(|&&u| u).count(), 5);
        // The real size is what the replay shows.
        let after = &review.states[review.decisions[0].step + 1];
        assert_eq!(after.players()[review.hero].street_commit, 300);
        // The mistake is a review item.
        assert!(a.store.count_due(i64::MAX, &["spot_template"]).unwrap() > 0);
    }

    /// The import fixture's first hand, logged by clicking: graded from
    /// the preflop open to the river, like the import grades it.
    #[test]
    fn a_solved_line_is_graded_to_the_river() {
        let s = LiveSetup {
            players: 6,
            hero: Position::Btn,
            sb: 5,
            bb: 10,
            stacks: vec![1_000, 1_000, 1_137, 1_040, 915, 1_200],
            hero_cards: hand("QdJd"),
        };
        let mut h = LiveHand::new(&s, 0, 0).unwrap();
        let bet = |h: &mut LiveHand, money| h.act(h.aggressive(money).unwrap()).unwrap();
        for _ in 0..3 {
            h.act(Action::Fold).unwrap();
        }
        bet(&mut h, 30);
        bet(&mut h, 95);
        h.act(Action::Fold).unwrap();
        h.act(Action::Call).unwrap();
        h.deal(&cards("Td9d6h")).unwrap();
        bet(&mut h, 100);
        h.act(Action::Call).unwrap();
        h.deal(&cards("2c")).unwrap();
        h.act(Action::Check).unwrap();
        bet(&mut h, 300);
        h.act(Action::Call).unwrap();
        h.deal(&cards("3s")).unwrap();
        h.act(Action::Check).unwrap();
        h.act(Action::Check).unwrap();
        h.set_known(1, Some(hand("AcAh"))).unwrap();
        let g = h.grade(&trainers()).unwrap();
        let streets: Vec<Street> = g.decisions.iter().map(|d| d.context.street).collect();
        assert_eq!(
            streets,
            [
                Street::Preflop,
                Street::Preflop,
                Street::Flop,
                Street::Turn,
                Street::River
            ],
            "{:?}",
            g.ungraded
        );
        assert_eq!(g.ungraded, None);
        assert_eq!(g.hero_net_bb, Some(-49.5));
        assert_eq!(g.replay.holes[1], hand("AcAh").to_string());
    }

    #[test]
    fn a_folded_hero_knows_the_result() {
        let mut h = LiveHand::new(&setup(Position::Bb, "7c2d"), 0, 0).unwrap();
        // Folds to the button, who opens; SB calls, hero (BB) folds.
        for a in [
            Action::Fold,
            Action::Fold,
            Action::Fold,
            Action::Raise(250),
            Action::Call,
        ] {
            h.act(a).unwrap();
        }
        h.act(Action::Fold).unwrap();
        for street in ["AhKhQh", "2s", "3s"] {
            h.deal(&cards(street)).unwrap();
            h.act(Action::Check).unwrap();
            h.act(Action::Check).unwrap();
        }
        assert!(h.is_finished());
        assert_eq!(h.showdown_unknown().len(), 2);
        assert_eq!(h.hero_net_bb(), Some(-1.0));
    }

    #[test]
    fn coverage_rules_apply() {
        let t = trainers();
        // Nine players: stored, not graded.
        let mut s = setup(Position::Btn, "AsKd");
        s.players = 9;
        s.stacks = vec![20_000; 9];
        let mut h = LiveHand::new(&s, 0, 0).unwrap();
        while h.state().to_act() != Some(h.hero()) {
            h.act(Action::Fold).unwrap();
        }
        h.act(Action::Raise(250)).unwrap();
        h.act(Action::Fold).unwrap();
        h.act(Action::Fold).unwrap();
        let g = h.grade(&t).unwrap();
        assert!(g.decisions.is_empty());
        assert_eq!(g.ungraded, Some(crate::import::Ungraded::TableSize));
        // A limp leaves the tree.
        let mut h = LiveHand::new(&setup(Position::Btn, "AsKd"), 0, 0).unwrap();
        h.act(Action::Call).unwrap();
        while !h.is_finished() {
            match h.needs_board() {
                Some(_) => {
                    let free: Vec<Card> = h
                        .used()
                        .complement()
                        .iter()
                        .take(h.cards_needed())
                        .collect();
                    // Placeholder cards may be taken: the hand rebuilds.
                    h.deal(&free).unwrap();
                }
                None => {
                    let b = h.bounds().unwrap();
                    h.act(if b.to_call > 0 {
                        Action::Fold
                    } else {
                        Action::Check
                    })
                    .unwrap();
                }
            }
        }
        let g = h.grade(&t).unwrap();
        assert_eq!(g.ungraded, Some(crate::import::Ungraded::OffTree));

        // CO opens, hero 3-bets, CO calls: the fixture library has no
        // CO vs BTN 3-bet pot, so the flop on is stored without grades.
        let mut h = LiveHand::new(&setup(Position::Btn, "AsKd"), 0, 0).unwrap();
        for a in [
            Action::Fold,
            Action::Fold,
            Action::Raise(250),
            Action::Raise(750),
            Action::Fold,
            Action::Fold,
            Action::Call,
        ] {
            h.act(a).unwrap();
        }
        h.deal(&cards("Td9d6h")).unwrap();
        h.act(Action::Check).unwrap();
        h.act(Action::Check).unwrap();
        h.deal(&cards("2c")).unwrap();
        h.act(Action::Check).unwrap();
        h.act(Action::Check).unwrap();
        h.deal(&cards("3s")).unwrap();
        h.act(Action::Check).unwrap();
        h.act(Action::Check).unwrap();
        let g = h.grade(&t).unwrap();
        assert_eq!(g.decisions.len(), 1);
        assert_eq!(g.ungraded, Some(crate::import::Ungraded::Unsolved));
        assert_eq!(g.ended_reason(), "left-unsolved");
    }
}
