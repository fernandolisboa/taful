//! Solver spots in lessons (D33): a fenced block that puts one decision of
//! the postflop library in the text. The reader picks an action and gets the
//! grade, frequencies and EVs the table gives, then the author's note.
//!
//! ````text
//! ```spot
//! config: btn-bb-srp             # one of CONFIGS
//! flop: Kd 7c 2h                 # the exact flop; spaces are optional
//! turn: 4s                       # once the line reaches it
//! river: 9d
//! line: BB:x,BTN:b180,BB:c / BB:x  # postflop actions before the decision,
//!                                #   streets separated by `/`; amounts in
//!                                #   chips (100 = 1 bb), `a` = all-in
//! hero: BTN As Kd                # who decides (acts right after the line)
//! opponent: nit                  # optional: a bot profile (bots/<id>.toml)
//! note: Shown after the answer. The note is everything from here to
//! the end of the block.
//! ```
//! ````
//!
//! An empty `line` (or none) is the first decision on the flop. Only the
//! note is translated: every locale must have the same spots.
//!
//! [`SpotDraft::check`] plays the hand on the rules engine without a
//! library. What only the library knows (a size outside the tree, a pruned
//! node, a hand with no data) is reported by `tools/lesson-spots`.

use std::collections::BTreeSet;

use taful_core::action::{Action, Line, Street};
use taful_core::cards::{Card, CardSet, Hand, parse_cards};
use taful_core::config::GameConfig;
use taful_core::engine::{GameState, Phase};
use taful_core::position::{Position, Seat};

/// The info string of a spot block.
pub const KIND: &str = "spot";

/// The keys of a spot block.
const KEYS: [&str; 8] = [
    "config", "flop", "turn", "river", "line", "hero", "opponent", "note",
];

/// The postflop library's configurations and their preflop lines, pinned so
/// content can be checked without the library. A test compares them with the
/// build manifest.
pub const CONFIGS: [(&str, &str); 5] = [
    ("btn-bb-srp", "UTG:f,HJ:f,CO:f,BTN:r250,SB:f,BB:c"),
    ("co-bb-srp", "UTG:f,HJ:f,CO:r250,BTN:f,SB:f,BB:c"),
    ("sb-bb-srp", "UTG:f,HJ:f,CO:f,BTN:f,SB:r300,BB:c"),
    ("btn-sb-3bp", "UTG:f,HJ:f,CO:f,BTN:r250,SB:r950,BB:f,BTN:c"),
    ("co-btn-3bp", "UTG:f,HJ:f,CO:r250,BTN:r750,SB:f,BB:f,CO:c"),
];

/// The game every configuration is solved for.
fn game() -> GameConfig {
    GameConfig::cash(6, 100)
}

/// A solver spot as authored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpotDraft {
    /// A configuration id of [`CONFIGS`].
    pub config: String,
    /// 3 to 5 cards, in deal order.
    pub board: Vec<Card>,
    /// Postflop actions before the decision, one list per street from the
    /// flop (the last one is the decision's street, possibly empty).
    pub line: Vec<Vec<(Position, Action)>>,
    pub hero: Position,
    pub hand: Hand,
    /// A bot profile id; `None` = the reference.
    pub opponent: Option<String>,
    /// The author's note, shown after the answer (may be empty).
    pub note: String,
}

impl SpotDraft {
    /// Parses the text of a spot block.
    pub fn parse(text: &str) -> Result<SpotDraft, String> {
        let mut config = None;
        let mut hero = None;
        let mut opponent = None;
        let mut line = None;
        let (mut flop, mut turn, mut river) = (None, None, None);
        let mut note = String::new();
        let mut seen = BTreeSet::new();
        let mut lines = text.lines();
        while let Some(raw) = lines.next() {
            let bare = raw.split('#').next().unwrap_or("").trim();
            if bare.is_empty() {
                continue;
            }
            let err = |e: String| format!("spot: {e}");
            let (key, value) = bare
                .split_once(':')
                .map(|(k, v)| (k.trim(), v.trim()))
                .ok_or_else(|| err(format!("`{bare}` is not `key: value`")))?;
            if !seen.insert(key.to_owned()) {
                return Err(err(format!("`{key}` given twice")));
            }
            let cards = |n: usize| -> Result<Vec<Card>, String> {
                let c = parse_cards(&value.replace(' ', ""))
                    .map_err(|e| format!("spot: {key}: {e}"))?;
                if c.len() != n {
                    return Err(format!("spot: {key} needs {n} card(s), has {}", c.len()));
                }
                Ok(c)
            };
            match key {
                "config" => config = Some(value.to_owned()),
                "opponent" => opponent = Some(value.to_owned()).filter(|o| !o.is_empty()),
                "flop" => flop = Some(cards(3)?),
                "turn" => turn = Some(cards(1)?),
                "river" => river = Some(cards(1)?),
                "line" => {
                    line = Some(
                        value
                            .split('/')
                            .map(|s| s.replace(' ', "").parse::<Line>().map(|l| l.0))
                            .collect::<Result<Vec<_>, _>>()
                            .map_err(|e| err(format!("line: {e}")))?,
                    )
                }
                "hero" => {
                    let (pos, hand) = value
                        .split_once(' ')
                        .ok_or_else(|| err("hero is a position and two cards".into()))?;
                    let pos: Position = pos.parse().map_err(|e| err(format!("hero: {e}")))?;
                    let c = parse_cards(&hand.replace(' ', ""))
                        .map_err(|e| err(format!("hero: {e}")))?;
                    let hand = match c[..] {
                        [a, b] => Hand::new(a, b),
                        _ => None,
                    }
                    .ok_or_else(|| err("hero needs two different cards".into()))?;
                    hero = Some((pos, hand));
                }
                "note" => {
                    // The rest of the block, as one paragraph; `#` is text.
                    let first = raw.split_once(':').map_or("", |(_, v)| v);
                    let rest: Vec<&str> = lines.by_ref().collect();
                    // A field down here would be read as note text.
                    if let Some(k) = rest.iter().find_map(|l| {
                        let k = l.split_once(':')?.0.trim();
                        KEYS.contains(&k).then_some(k)
                    }) {
                        return Err(err(format!("`{k}` comes after the note, which is last")));
                    }
                    note = std::iter::once(first)
                        .chain(rest)
                        .flat_map(str::split_whitespace)
                        .collect::<Vec<_>>()
                        .join(" ");
                    if let Some(m) = ["**", "](", "`"].iter().find(|m| note.contains(**m)) {
                        return Err(err(format!("the note is plain text, without `{m}`")));
                    }
                }
                _ => return Err(err(format!("unknown key `{key}`"))),
            }
        }
        let missing = |k: &str| format!("spot: missing `{k}`");
        let mut board = flop.ok_or_else(|| missing("flop"))?;
        if river.is_some() && turn.is_none() {
            return Err(missing("turn"));
        }
        board.extend(turn.into_iter().flatten());
        board.extend(river.into_iter().flatten());
        let (hero, hand) = hero.ok_or_else(|| missing("hero"))?;
        Ok(SpotDraft {
            config: config.ok_or_else(|| missing("config"))?,
            board,
            line: line.unwrap_or_else(|| vec![Vec::new()]),
            hero,
            hand,
            opponent,
            note,
        })
    }

    /// The spot without its note: what every locale must agree on.
    pub fn shape(&self) -> SpotDraft {
        SpotDraft {
            note: String::new(),
            ..self.clone()
        }
    }

    /// Identifies the spot in storage: everything but the note, so editing
    /// the spot makes it a new one and rewording the note does not. The
    /// flop's order does not matter.
    pub fn key(&self) -> String {
        let mut board = self.board.clone();
        let flop = board.len().min(3);
        board[..flop].sort_by_key(|&c| std::cmp::Reverse(c));
        let cards: String = board.iter().map(ToString::to_string).collect();
        let line: Vec<String> = self
            .line
            .iter()
            .map(|s| Line(s.clone()).to_string())
            .collect();
        format!(
            "{}|{cards}|{}|{}|{}|{}",
            self.config,
            line.join("/"),
            self.hero,
            self.hand,
            self.opponent.as_deref().unwrap_or("reference"),
        )
    }

    /// Everything wrong with the spot that shows without a library: the
    /// configuration, the profile, the cards, and the hand played on the
    /// rules engine up to hero's decision. `profiles` are the known bot
    /// profile ids.
    pub fn check<'a>(&self, profiles: impl IntoIterator<Item = &'a str>) -> Vec<String> {
        let mut errs = Vec::new();
        if let Some(o) = &self.opponent
            && !profiles.into_iter().any(|p| p == o)
        {
            errs.push(format!("unknown profile `{o}`"));
        }
        let mut used = CardSet::EMPTY;
        let dealt: Vec<Card> = self
            .board
            .iter()
            .copied()
            .chain(Card::all().filter(|c| self.hand.mask().contains(*c)))
            .collect();
        for &c in &dealt {
            if used.contains(c) {
                errs.push(format!("{c} shows twice"));
            }
            used.insert(c);
        }
        let Some((_, preflop)) = CONFIGS.iter().find(|(id, _)| *id == self.config) else {
            let known: Vec<&str> = CONFIGS.iter().map(|(id, _)| *id).collect();
            errs.push(format!(
                "unknown configuration `{}` (known: {})",
                self.config,
                known.join(", ")
            ));
            return errs;
        };
        if errs.is_empty()
            && let Err(e) = self.play(preflop, used)
        {
            errs.push(e);
        }
        errs
    }

    /// Plays the hand to hero's decision.
    fn play(&self, preflop: &str, used: CardSet) -> Result<(), String> {
        let config = game();
        let n = usize::from(config.table_size);
        let seat_of = |p: Position| (0..n).find(|&s| Position::of(n, 0, s) == p);
        let hero: Seat = seat_of(self.hero).ok_or("hero is not at a 6-max table")?;
        // The other seats' cards do not matter to the rules.
        let mut deck = Card::all().filter(|c| !used.contains(*c));
        let mut card = || deck.next().expect("52 cards");
        let holes: Vec<Option<Hand>> = (0..n)
            .map(|s| {
                if s == hero {
                    Some(self.hand)
                } else {
                    Hand::new(card(), card())
                }
            })
            .collect();
        let engine = |e| format!("{e:?}");
        let mut state = GameState::new_with_holes(config, 0, 0, &holes).map_err(engine)?;
        let line: Line = preflop.parse()?;
        for &(_, a) in &line.0 {
            state = state.apply(a).map_err(engine)?;
        }
        let streets = [Street::Flop, Street::Turn, Street::River];
        if self.line.len() > streets.len() {
            return Err("the line has more than three streets".into());
        }
        for (i, (actions, street)) in self.line.iter().zip(streets).enumerate() {
            let have = state.board().len();
            match state.phase() {
                Phase::NeedsBoard(st) if st == street => {}
                Phase::NeedsBoard(_) | Phase::ToAct(_) => {
                    return Err(format!(
                        "the line moves on (`/`) before the {} betting is over",
                        street_name(streets[i.saturating_sub(1)])
                    ));
                }
                _ => return Err("the line goes on after the hand is over".into()),
            }
            let need = street.board_len();
            let cards = self
                .board
                .get(have..need)
                .ok_or_else(|| format!("the line reaches the {}: no card", street_name(street)))?;
            state = state.deal_board(cards).map_err(engine)?;
            for &(pos, a) in actions {
                let acting = state.to_act().map(|s| state.position(s));
                if acting != Some(pos) {
                    return Err(match acting {
                        Some(p) => format!("{pos}:{a}: it is {p}'s turn"),
                        None => format!("{pos}:{a}: the {} is over", street_name(street)),
                    });
                }
                state = state
                    .apply(a)
                    .map_err(|e| format!("{pos}:{a} is not legal: {e:?}"))?;
            }
        }
        match state.to_act() {
            Some(s) if s == hero => {}
            Some(s) => {
                return Err(format!(
                    "{} decides after the line, not {}",
                    state.position(s),
                    self.hero
                ));
            }
            None => {
                return Err(
                    "nobody decides after the line (add `/` for the next street, or shorten it)"
                        .into(),
                );
            }
        }
        if state.board().len() != self.board.len() {
            return Err(format!(
                "the board has {} cards but the decision is on the {}",
                self.board.len(),
                street_name(state.street())
            ));
        }
        Ok(())
    }
}

fn street_name(s: Street) -> &'static str {
    match s {
        Street::Preflop => "preflop",
        Street::Flop => "flop",
        Street::Turn => "turn",
        Street::River => "river",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TURN: &str = "config: btn-bb-srp\nflop: Kd 7c 2h # dry\nturn: 4s\n\
        line: BB:x,BTN:b180,BB:c / BB:x\nhero: BTN As Kc\nopponent: nit\n\
        note: Bet #1 again:\n  the turn changes little.\n";

    fn errs(text: &str) -> Vec<String> {
        SpotDraft::parse(text)
            .unwrap()
            .check(["nit", "calling-station"])
    }

    #[test]
    fn parses_and_checks() {
        let s = SpotDraft::parse(TURN).unwrap();
        assert_eq!(s.board.len(), 4);
        assert_eq!(s.line.len(), 2);
        assert_eq!(s.hero, Position::Btn);
        assert_eq!(s.note, "Bet #1 again: the turn changes little.");
        assert_eq!(
            s.key(),
            "btn-bb-srp|Kd7c2h4s|BB:x,BTN:b180,BB:c/BB:x|BTN|AsKc|nit"
        );
        assert_eq!(s.shape().key(), s.key());
        let reordered = SpotDraft::parse(&TURN.replace("Kd 7c 2h", "2h Kd 7c")).unwrap();
        assert_eq!(reordered.key(), s.key());
        assert_eq!(errs(TURN), Vec::<String>::new());
        // No line: the first decision on the flop, out of position.
        assert!(errs("config: sb-bb-srp\nflop: Kd7c2h\nhero: SB AsKc").is_empty());
        // Facing an all-in is a decision too.
        assert!(errs("config: btn-sb-3bp\nflop: Kd7c2h\nline: SB:a\nhero: BTN AsKc").is_empty());
    }

    #[test]
    fn bad_blocks_do_not_parse() {
        for (text, want) in [
            ("flop: Kd7c2h\nhero: BB AsKc", "missing `config`"),
            ("config: btn-bb-srp\nhero: BB AsKc", "missing `flop`"),
            ("config: btn-bb-srp\nflop: Kd7c2h", "missing `hero`"),
            ("config: x\nflop: Kd7c", "needs 3"),
            ("config: x\nflop: Kd7cZz", "flop"),
            ("config: x\nconfig: y", "twice"),
            ("size: x", "unknown key"),
            ("hello", "key: value"),
            ("hero: BB As", "two different cards"),
            ("hero: BB AsAs", "duplicate card"),
            ("line: BB:q", "line"),
            ("note: Why.\nopponent: nit", "`opponent` comes after"),
            ("note: See **this**", "plain text"),
            ("note: See [equity](term:equity)", "plain text"),
            (
                "config: x\nflop: Kd7c2h\nriver: 4s\nhero: BB AsKc",
                "`turn`",
            ),
        ] {
            let e = SpotDraft::parse(text).unwrap_err();
            assert!(e.contains(want), "{text:?}: {e}");
        }
    }

    #[test]
    fn rules_are_checked() {
        let spot = |rest: &str| errs(&format!("config: btn-bb-srp\nflop: Kd7c2h\n{rest}"));
        for (rest, want) in [
            ("hero: BB AsKd", "Kd shows twice"),
            ("hero: BB AsKc\nopponent: shark", "unknown profile"),
            ("hero: BTN AsKc", "BB decides after the line, not BTN"),
            ("line: BTN:x\nhero: BB AsKc", "it is BB's turn"),
            ("line: BB:c\nhero: BTN AsKc", "not legal"),
            ("line: BB:b20\nhero: BTN AsKc", "not legal"),
            ("line: BB:x,BTN:x\nhero: BB AsKc", "nobody decides"),
            ("line: BB:x /\nhero: BB AsKc\nturn: 4s", "before the flop"),
            ("line: BB:x,BTN:x /\nhero: BB AsKc", "no card"),
            ("line: BB:x,BTN:x,BB:x\nhero: BB AsKc", "is over"),
            ("line: BB:b180,BTN:f /\nhero: BB AsKc\nturn: 4s", "over"),
            ("turn: 4s\nhero: BB AsKc", "the board has 4 cards"),
            ("line: ///\nhero: BB AsKc", "more than three"),
        ] {
            let e = spot(rest);
            assert!(e.len() == 1 && e[0].contains(want), "{rest:?}: {e:?}");
        }
        assert!(errs("config: x\nflop: Kd7c2h\nhero: BB AsKc")[0].contains("unknown config"));
    }

    /// The pinned table is the library the build makes.
    #[test]
    fn configs_match_the_build_manifest() {
        let manifest: toml::Table = toml::from_str(include_str!(
            "../../../tools/library-build/manifests/postflop-6max-100bb.toml"
        ))
        .unwrap();
        let built: Vec<(&str, &str)> = manifest["spots"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| (s["id"].as_str().unwrap(), s["line"].as_str().unwrap()))
            .collect();
        assert_eq!(built, CONFIGS);
    }
}
