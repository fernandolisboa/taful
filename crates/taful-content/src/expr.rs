//! The placeholder expression language (spec §12.2).
//!
//! ```text
//! {{ calc: pot_odds(pot=100, bet=50) | pct(1) }}
//! {{ spot: srp-btn-bb.freq("BTN", "bet33") | pct(0) }}
//! ```
//!
//! Only the whitelisted pure functions in [`FUNCTIONS`] exist. There are no
//! variables, loops or user code. Arguments are named, each a number or a
//! double-quoted string. A placeholder that fails to parse or evaluate is a
//! render error, and `content-check` fails on any render error.

use std::fmt;

use taful_core::cards::{Board, Hand};
use taful_core::config::Chips;
use taful_core::{calc, equity, range::Range};

use crate::format::{self, Formatter};

/// One `{{ … }}` occurrence in a text.
#[derive(Debug, Clone, PartialEq)]
pub struct Placeholder {
    /// Byte range of the whole `{{ … }}` in the source text.
    pub span: std::ops::Range<usize>,
    /// The inside, whitespace-normalized: the snapshot key.
    pub source: String,
}

/// A parsed placeholder.
#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    pub call: Call,
    pub formatter: Option<Formatter>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Call {
    /// `calc: name(arg=value, …)`.
    Calc {
        name: String,
        args: Vec<(String, Arg)>,
    },
    /// `spot: <id>.<method>(values…)`, a reference-strategy citation.
    Spot {
        id: String,
        method: String,
        args: Vec<Arg>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Arg {
    Num(f64),
    Text(String),
}

/// What a call evaluates to.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Num(f64),
    Text(String),
}

/// A placeholder failed to parse or evaluate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExprError(pub String);

impl fmt::Display for ExprError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ExprError {}

fn err<T>(msg: impl Into<String>) -> Result<T, ExprError> {
    Err(ExprError(msg.into()))
}

/// Answers `spot:` citations from the reference strategy. The library lands
/// in M3/M4; until then citations are render errors.
pub trait SpotProvider {
    fn cite(&self, id: &str, method: &str, args: &[Arg]) -> Result<Value, ExprError>;
}

/// Finds every `{{ … }}` in `text`. An unclosed `{{` is an error.
pub fn find_placeholders(text: &str) -> Result<Vec<Placeholder>, ExprError> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(start) = text[from..].find("{{").map(|i| from + i) {
        let Some(end) = text[start + 2..].find("}}").map(|i| start + 2 + i) else {
            return err(format!("unclosed `{{{{` at byte {start}"));
        };
        let inner = &text[start + 2..end];
        out.push(Placeholder {
            span: start..end + 2,
            source: normalize(inner),
        });
        from = end + 2;
    }
    Ok(out)
}

/// Collapses whitespace outside string literals and trims.
fn normalize(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let (mut in_str, mut pending_space) = (false, false);
    for c in s.trim().chars() {
        if in_str {
            out.push(c);
            if c == '"' {
                in_str = false;
            }
            continue;
        }
        if c.is_whitespace() {
            pending_space = true;
            continue;
        }
        // Spaces only matter between two word characters.
        if pending_space && out.ends_with(|p: char| p.is_alphanumeric()) && c.is_alphanumeric() {
            out.push(' ');
        }
        pending_space = false;
        if c == '"' {
            in_str = true;
        }
        out.push(c);
        // Canonical spacing after separators, so `a=1,b=2` and `a = 1, b = 2`
        // share a snapshot key.
        if c == ',' || c == ':' {
            out.push(' ');
        }
        if c == '|' {
            out.insert(out.len() - 1, ' ');
            out.push(' ');
        }
    }
    out
}

// ---- parser -------------------------------------------------------------------------------

struct Parser<'a> {
    s: &'a [u8],
    src: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(src: &'a str) -> Self {
        Parser {
            s: src.as_bytes(),
            src,
            pos: 0,
        }
    }

    fn ws(&mut self) {
        while self.pos < self.s.len() && self.s[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn eat(&mut self, c: u8) -> bool {
        self.ws();
        if self.s.get(self.pos) == Some(&c) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expect(&mut self, c: u8) -> Result<(), ExprError> {
        if self.eat(c) {
            Ok(())
        } else {
            err(format!(
                "expected `{}` at column {} in `{}`",
                c as char,
                self.pos + 1,
                self.src
            ))
        }
    }

    /// `[a-z0-9_-]+` (ids may contain dashes; function names do not).
    fn ident(&mut self) -> Result<&'a str, ExprError> {
        self.ws();
        let start = self.pos;
        while self.pos < self.s.len()
            && (self.s[self.pos].is_ascii_alphanumeric() || matches!(self.s[self.pos], b'_' | b'-'))
        {
            self.pos += 1;
        }
        if start == self.pos {
            return err(format!(
                "expected a name at column {} in `{}`",
                start + 1,
                self.src
            ));
        }
        Ok(&self.src[start..self.pos])
    }

    fn arg(&mut self) -> Result<Arg, ExprError> {
        self.ws();
        match self.s.get(self.pos) {
            Some(b'"') => {
                self.pos += 1;
                let start = self.pos;
                while self.pos < self.s.len() && self.s[self.pos] != b'"' {
                    self.pos += 1;
                }
                if self.pos == self.s.len() {
                    return err(format!("unclosed string in `{}`", self.src));
                }
                let text = self.src[start..self.pos].to_owned();
                self.pos += 1;
                Ok(Arg::Text(text))
            }
            Some(c) if c.is_ascii_digit() || *c == b'-' || *c == b'.' => {
                let start = self.pos;
                self.pos += 1;
                while self.pos < self.s.len()
                    && (self.s[self.pos].is_ascii_digit() || self.s[self.pos] == b'.')
                {
                    self.pos += 1;
                }
                let t = &self.src[start..self.pos];
                t.parse::<f64>()
                    .ok()
                    .filter(|x| x.is_finite())
                    .map(Arg::Num)
                    .ok_or_else(|| ExprError(format!("bad number `{t}` in `{}`", self.src)))
            }
            _ => err(format!(
                "expected a number or a \"string\" at column {} in `{}`",
                self.pos + 1,
                self.src
            )),
        }
    }

    fn done(&mut self) -> bool {
        self.ws();
        self.pos == self.s.len()
    }
}

/// Parses the inside of a placeholder (without the braces).
pub fn parse(src: &str) -> Result<Expr, ExprError> {
    let mut p = Parser::new(src);
    let kind = p.ident()?;
    p.expect(b':')?;
    let call = match kind {
        "calc" => {
            let name = p.ident()?.to_owned();
            p.expect(b'(')?;
            let mut args = Vec::new();
            if !p.eat(b')') {
                loop {
                    let key = p.ident()?.to_owned();
                    p.expect(b'=')?;
                    let value = p.arg()?;
                    if args.iter().any(|(k, _)| *k == key) {
                        return err(format!("argument `{key}` given twice in `{src}`"));
                    }
                    args.push((key, value));
                    if p.eat(b')') {
                        break;
                    }
                    p.expect(b',')?;
                }
            }
            Call::Calc { name, args }
        }
        "spot" => {
            // `id.method(…)`: the id may contain dots? No: ids are [a-z0-9_-].
            let id = p.ident()?.to_owned();
            p.expect(b'.')?;
            let method = p.ident()?.to_owned();
            p.expect(b'(')?;
            let mut args = Vec::new();
            if !p.eat(b')') {
                loop {
                    args.push(p.arg()?);
                    if p.eat(b')') {
                        break;
                    }
                    p.expect(b',')?;
                }
            }
            Call::Spot { id, method, args }
        }
        other => return err(format!("unknown placeholder kind `{other}` (calc, spot)")),
    };
    let formatter = if p.eat(b'|') {
        let name = p.ident()?.to_owned();
        let arg = if p.eat(b'(') {
            let a = match p.arg()? {
                Arg::Num(n) if (0.0..=6.0).contains(&n) && n.fract() == 0.0 => n as u8,
                _ => return err(format!("formatter `{name}` takes 0–6 decimals in `{src}`")),
            };
            p.expect(b')')?;
            Some(a)
        } else {
            None
        };
        Some(Formatter::new(&name, arg)?)
    } else {
        None
    };
    if !p.done() {
        return err(format!(
            "unexpected text at column {} in `{src}`",
            p.pos + 1
        ));
    }
    Ok(Expr { call, formatter })
}

// ---- functions ---------------------------------------------------------------------------

/// Argument type of a whitelisted function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArgType {
    Num,
    Text,
}

/// A whitelisted function: name, named parameters (all required), body.
pub struct Function {
    pub name: &'static str,
    pub params: &'static [(&'static str, ArgType)],
    pub doc: &'static str,
    eval: fn(&Args<'_>) -> Result<Value, ExprError>,
}

/// Arguments after type checking.
pub struct Args<'a>(&'a [(String, Arg)]);

impl Args<'_> {
    fn num(&self, k: &str) -> f64 {
        match self.0.iter().find(|(n, _)| n == k) {
            Some((_, Arg::Num(x))) => *x,
            _ => unreachable!("type-checked"),
        }
    }
    fn text(&self, k: &str) -> &str {
        match self.0.iter().find(|(n, _)| n == k) {
            Some((_, Arg::Text(t))) => t,
            _ => unreachable!("type-checked"),
        }
    }
    fn count(&self, k: &str) -> Result<u32, ExprError> {
        let x = self.num(k);
        if x >= 0.0 && x.fract() == 0.0 && x <= 1e6 {
            Ok(x as u32)
        } else {
            err(format!("`{k}` must be a whole number ≥ 0, got {x}"))
        }
    }
    fn positive(&self, k: &str) -> Result<f64, ExprError> {
        let x = self.num(k);
        if x > 0.0 {
            Ok(x)
        } else {
            err(format!("`{k}` must be > 0, got {x}"))
        }
    }
    /// `rate` (0 up to, not including, 1) and `cap` (≥ 0).
    fn rake(&self) -> Result<(f64, f64), ExprError> {
        let (rate, cap) = (self.num("rate"), self.num("cap"));
        if !(0.0..1.0).contains(&rate) {
            return err(format!("`rate` must be in 0..1, got {rate}"));
        }
        if cap < 0.0 {
            return err(format!("`cap` must be ≥ 0, got {cap}"));
        }
        Ok((rate, cap))
    }
    fn hand(&self, k: &str) -> Result<Hand, ExprError> {
        self.text(k)
            .parse()
            .map_err(|e| ExprError(format!("`{k}`: {e}")))
    }
    fn board(&self, k: &str) -> Result<Board, ExprError> {
        let t = self.text(k);
        if t.is_empty() {
            return Ok(Board::new(&[]).expect("empty board"));
        }
        t.parse().map_err(|e| ExprError(format!("`{k}`: {e}")))
    }
    /// Space-separated numbers: prizes, first place first.
    fn list(&self, k: &str) -> Result<Vec<f64>, ExprError> {
        self.text(k)
            .split_whitespace()
            .map(|t| {
                t.parse()
                    .map_err(|_| ExprError(format!("`{k}`: bad number `{t}`")))
            })
            .collect()
    }
    /// Space-separated whole chip counts, one per player.
    fn stacks(&self, k: &str) -> Result<Vec<Chips>, ExprError> {
        self.text(k)
            .split_whitespace()
            .map(|t| {
                t.parse::<u32>()
                    .map(Chips::from)
                    .map_err(|_| ExprError(format!("`{k}`: bad stack `{t}`")))
            })
            .collect()
    }
    /// A player by their place in the stacks, counted from 1.
    fn player(&self, k: &str) -> Result<usize, ExprError> {
        match self.count(k)? {
            0 => err(format!("`{k}` counts from 1")),
            n => Ok(n as usize - 1),
        }
    }
    /// A chance or share, 0 to 1.
    fn share(&self, k: &str) -> Result<f64, ExprError> {
        let x = self.num(k);
        if (0.0..=1.0).contains(&x) {
            Ok(x)
        } else {
            err(format!("`{k}` must be in 0..=1, got {x}"))
        }
    }
    fn range(&self, k: &str) -> Result<Range, ExprError> {
        self.text(k)
            .parse()
            .map_err(|e| ExprError(format!("`{k}`: {e:?}")))
    }
}

use ArgType::{Num, Text};

const fn f(
    name: &'static str,
    params: &'static [(&'static str, ArgType)],
    doc: &'static str,
    eval: fn(&Args<'_>) -> Result<Value, ExprError>,
) -> Function {
    Function {
        name,
        params,
        doc,
        eval,
    }
}

fn num(x: f64) -> Result<Value, ExprError> {
    if x.is_finite() {
        Ok(Value::Num(x))
    } else {
        err("result is not a finite number")
    }
}

fn unseen(cards: u32) -> Result<u32, ExprError> {
    match cards {
        1 => Ok(46),
        2 => Ok(47),
        _ => err("`cards` (cards to come) must be 1 or 2"),
    }
}

/// Equity of `hero` against a range before the flop. Every runout against
/// every hand is too slow for a lesson, so it is simulated, always with the
/// same seed: the number is the same on every machine.
fn preflop_equity(hero: Hand, villain: &Range) -> Result<f64, ExprError> {
    let mut one = Range::empty();
    one.set(hero, 1.0);
    let empty = Board::new(&[]).expect("empty board");
    equity::range_vs_range_mc(&one, villain, &empty, 100_000, 0)
        .map(|e| e.equity)
        .map_err(|e| ExprError(e.to_string()))
}

/// Every function a placeholder may call.
pub const FUNCTIONS: &[Function] = &[
    f(
        "pot_odds",
        &[("pot", Num), ("bet", Num)],
        "Equity needed to call `bet` into `pot` (pot before the bet).",
        |a| num(calc::pot_odds(a.positive("pot")?, a.positive("bet")?)),
    ),
    f(
        "mdf",
        &[("pot", Num), ("bet", Num)],
        "Minimum defense frequency vs `bet` into `pot`.",
        |a| num(calc::mdf(a.positive("pot")?, a.positive("bet")?)),
    ),
    f(
        "alpha",
        &[("pot", Num), ("bet", Num)],
        "Fold frequency a bluff of `bet` into `pot` needs to break even.",
        |a| num(calc::alpha(a.positive("pot")?, a.positive("bet")?)),
    ),
    f(
        "bluff_ev",
        &[("folds", Num), ("pot", Num), ("bet", Num)],
        "EV of bluffing `bet` into `pot` with no equity when called, compared with giving up; the opponent folds a share `folds` (0–1).",
        |a| {
            let folds = a.num("folds");
            if !(0.0..=1.0).contains(&folds) {
                return err("`folds` must be in 0..1");
            }
            num(calc::bluff_ev(
                folds,
                a.positive("pot")?,
                a.positive("bet")?,
            ))
        },
    ),
    f(
        "spr",
        &[("stack", Num), ("pot", Num)],
        "Stack-to-pot ratio.",
        |a| num(calc::spr(a.positive("stack")?, a.positive("pot")?)),
    ),
    f(
        "geometric_bet",
        &[("pot", Num), ("stack", Num), ("streets", Num)],
        "Bet, as a fraction of the pot, that gets `stack` in over `streets` (1 to 3) called bets of the same fraction.",
        |a| {
            let n = a.count("streets")?;
            if !(1..=3).contains(&n) {
                return err("`streets` must be 1, 2 or 3");
            }
            num(calc::geometric_bet(
                a.positive("pot")?,
                a.positive("stack")?,
                n,
            ))
        },
    ),
    f(
        "call_ev",
        &[("equity", Num), ("pot", Num), ("bet", Num)],
        "EV of calling `bet` into `pot` (pot before the bet) with `equity` (0–1), no future betting.",
        |a| {
            let e = a.num("equity");
            if !(0.0..=1.0).contains(&e) {
                return err("`equity` must be in 0..1");
            }
            let (pot, bet) = (a.positive("pot")?, a.positive("bet")?);
            num(e * (pot + 2.0 * bet) - bet)
        },
    ),
    f(
        "hit_probability",
        &[("outs", Num), ("cards", Num)],
        "Exact chance to hit one of `outs` with `cards` (1 or 2) cards to come.",
        |a| {
            let (o, c) = (a.count("outs")?, a.count("cards")?);
            let u = unseen(c)?;
            if o > u {
                return err("more outs than unseen cards");
            }
            num(calc::hit_probability(o, c, u))
        },
    ),
    f(
        "flop_hit",
        &[("outs", Num)],
        "Exact chance the flop brings at least one of `outs` cards (a pair's set: 2).",
        |a| {
            let o = a.count("outs")?;
            if o > 50 {
                return err("more outs than unseen cards");
            }
            num(calc::flop_hit_probability(o))
        },
    ),
    f(
        "someone_has",
        &[("range", Text), ("players", Num)],
        "Chance that at least one of `players` holds a hand of `range`, each taken on their own.",
        |a| {
            let share = a.range("range")?.combos() / 1326.0;
            num(calc::someone_has(share, a.count("players")?))
        },
    ),
    f(
        "rake",
        &[("pot", Num), ("rate", Num), ("cap", Num)],
        "Rake taken from a final `pot`: `rate` (0–1) of it, at most `cap`.",
        |a| {
            let (rate, cap) = a.rake()?;
            num(calc::rake(a.positive("pot")?, rate, cap))
        },
    ),
    f(
        "pot_odds_raked",
        &[("pot", Num), ("bet", Num), ("rate", Num), ("cap", Num)],
        "Equity needed to call `bet` into `pot` (pot before the bet) when the winner pays rake.",
        |a| {
            let (rate, cap) = a.rake()?;
            num(calc::pot_odds_raked(
                a.positive("pot")?,
                a.positive("bet")?,
                rate,
                cap,
            ))
        },
    ),
    f(
        "rule_of_2_and_4",
        &[("outs", Num), ("cards", Num)],
        "Rule-of-2-and-4 estimate with the >8-outs correction.",
        |a| {
            let (o, c) = (a.count("outs")?, a.count("cards")?);
            unseen(c)?;
            num(calc::rule_of_2_and_4(o, c))
        },
    ),
    f(
        "outs",
        &[("hero", Text), ("villain", Text), ("board", Text)],
        "Exact number of next cards that put `hero` ahead of `villain`.",
        |a| {
            let board = a.board("board")?;
            if !matches!(board.len(), 3 | 4) {
                return err("`board` must be a flop or a turn");
            }
            let (h, v) = (a.hand("hero")?, a.hand("villain")?);
            let dead = h.mask().union(v.mask()).union(board.mask());
            if dead.len() != 4 + board.len() {
                return err("hands and board share a card");
            }
            num(calc::outs(h, v, &board).len() as f64)
        },
    ),
    f(
        "equity_vs_hand",
        &[("hero", Text), ("villain", Text), ("board", Text)],
        "Exact all-in equity (0–1) of `hero` vs `villain` on `board` (\"\" preflop).",
        |a| {
            let e = equity::hand_vs_hand(a.hand("hero")?, a.hand("villain")?, &a.board("board")?)
                .map_err(|e| ExprError(e.to_string()))?;
            num(e.equity)
        },
    ),
    f(
        "equity_vs_range",
        &[("hero", Text), ("villain", Text), ("board", Text)],
        "Equity (0–1) of `hero` vs the range `villain` on `board`: exact, or simulated to about 0.2 point preflop (\"\").",
        |a| {
            let (hero, villain, board) = (a.hand("hero")?, a.range("villain")?, a.board("board")?);
            if board.is_empty() {
                return num(preflop_equity(hero, &villain)?);
            }
            let e = equity::hand_vs_range(hero, &villain, &board)
                .map_err(|e| ExprError(e.to_string()))?;
            num(e.equity)
        },
    ),
    f(
        "icm",
        &[("stacks", Text), ("payouts", Text), ("player", Num)],
        "ICM value of a player (counted from 1) as a share (0–1) of all the prizes: stacks \"5000 3000 2000\", payouts \"50 30 20\". A stack of 0 busted in this hand.",
        |a| {
            calc::icm_share(
                &a.stacks("stacks")?,
                &a.list("payouts")?,
                a.player("player")?,
            )
            .map_or_else(|e| err(e.to_string()), num)
        },
    ),
    f(
        "icm_call",
        &[
            ("fold", Text),
            ("win", Text),
            ("lose", Text),
            ("payouts", Text),
            ("player", Num),
        ],
        "Equity a player needs to call an all-in by ICM, from everyone's stacks after a fold, a win and a loss.",
        |a| {
            calc::icm_call_equity(
                &a.stacks("fold")?,
                &a.stacks("win")?,
                &a.stacks("lose")?,
                &a.list("payouts")?,
                a.player("player")?,
            )
            .map_or_else(|e| err(e.to_string()), num)
        },
    ),
    f(
        "icm_bounty_call",
        &[
            ("fold", Text),
            ("win", Text),
            ("lose", Text),
            ("payouts", Text),
            ("player", Num),
            ("bounty", Num),
        ],
        "`icm_call` when winning also pays `bounty` in cash, in the same unit as the payouts.",
        |a| {
            calc::icm_bounty_call_equity(
                &a.stacks("fold")?,
                &a.stacks("win")?,
                &a.stacks("lose")?,
                &a.list("payouts")?,
                a.player("player")?,
                a.positive("bounty")?,
            )
            .map_or_else(|e| err(e.to_string()), num)
        },
    ),
    f(
        "icm_push_folds",
        &[
            ("hero", Text),
            ("calls", Text),
            ("fold", Text),
            ("steal", Text),
            ("win", Text),
            ("lose", Text),
            ("payouts", Text),
            ("player", Num),
        ],
        "How often the opponent must fold for a preflop all-in to break even by ICM, if they call with the range `calls`: everyone's stacks if hero folds, if the opponent folds, and after a call won and lost.",
        |a| {
            calc::icm_push_folds(
                preflop_equity(a.hand("hero")?, &a.range("calls")?)?,
                [
                    &a.stacks("fold")?,
                    &a.stacks("steal")?,
                    &a.stacks("win")?,
                    &a.stacks("lose")?,
                ],
                &a.list("payouts")?,
                a.player("player")?,
            )
            .map_or_else(|e| err(e.to_string()), num)
        },
    ),
    f(
        "chip_chop",
        &[("stacks", Text), ("payouts", Text), ("player", Num)],
        "Share (0–1) of the prizes left that a player takes in a deal by chips: the smallest prize each, the rest in proportion to the stacks.",
        |a| {
            calc::chip_chop(
                &a.stacks("stacks")?,
                &a.list("payouts")?,
                a.player("player")?,
            )
            .map_or_else(|e| err(e.to_string()), num)
        },
    ),
    f(
        "bounty_chips",
        &[("cash", Num), ("prize", Num), ("stack", Num)],
        "A bounty of `cash` in chips, at the price of the buy-in: `prize` (the part that is not bounty) bought a starting `stack`.",
        |a| {
            num(calc::bounty_chips(
                a.positive("cash")?,
                a.positive("prize")?,
                a.positive("stack")?,
            ))
        },
    ),
    f(
        "bounty_call",
        &[("pot", Num), ("bet", Num), ("bounty", Num)],
        "Equity needed to call an all-in of `bet` into `pot` when winning also pays a bounty worth `bounty` chips.",
        |a| {
            num(calc::bounty_call(
                a.positive("pot")?,
                a.positive("bet")?,
                a.positive("bounty")?,
            ))
        },
    ),
    f(
        "bubble_factor",
        &[
            ("stacks", Text),
            ("payouts", Text),
            ("player", Num),
            ("villain", Num),
        ],
        "ICM value lost over ICM value won when `player` and `villain` play for the smaller of their stacks.",
        |a| {
            calc::bubble_factor(
                &a.stacks("stacks")?,
                &a.list("payouts")?,
                a.player("player")?,
                a.player("villain")?,
            )
            .map_or_else(|e| err(e.to_string()), num)
        },
    ),
    f(
        "push_folds",
        &[("hero", Text), ("calls", Text)],
        "How often one opponent who calls an all-in with the range `calls` folds, given `hero`'s cards.",
        |a| num(calc::push_folds(a.hand("hero")?, &a.range("calls")?)),
    ),
    f(
        "push_ev",
        &[
            ("hero", Text),
            ("calls", Text),
            ("pot", Num),
            ("risk", Num),
            ("call", Num),
        ],
        "EV, compared with folding, of a preflop all-in against one opponent who calls with the range `calls`: `pot` in the middle before it, `risk` added by hero, `call` by the opponent.",
        |a| {
            let (hero, calls) = (a.hand("hero")?, a.range("calls")?);
            num(calc::push_ev(
                a.positive("pot")?,
                a.positive("risk")?,
                a.positive("call")?,
                calc::push_folds(hero, &calls),
                preflop_equity(hero, &calls)?,
            ))
        },
    ),
    f(
        "swing",
        &[("sd", Num), ("hands", Num)],
        "Standard deviation of the result over `hands`, from `sd` per 100 hands.",
        |a| num(calc::swing(a.positive("sd")?, a.positive("hands")?)),
    ),
    f(
        "loss_chance",
        &[("winrate", Num), ("sd", Num), ("hands", Num)],
        "Chance of being behind after `hands`, `winrate` and `sd` per 100 hands.",
        |a| {
            num(calc::loss_chance(
                a.num("winrate"),
                a.positive("sd")?,
                a.positive("hands")?,
            ))
        },
    ),
    f(
        "downswing_chance",
        &[("winrate", Num), ("sd", Num), ("depth", Num)],
        "Chance of ever being `depth` below the start, and the share of the time spent that far below the best result, `winrate` and `sd` per 100 hands.",
        |a| {
            num(calc::downswing_chance(
                a.num("winrate"),
                a.positive("sd")?,
                a.positive("depth")?,
            ))
        },
    ),
    f(
        "bankroll_needed",
        &[("winrate", Num), ("sd", Num), ("risk", Num)],
        "Bankroll that keeps the chance of ever losing it all at `risk` (0–1) without moving down, `winrate` (above 0) and `sd` per 100 hands.",
        |a| {
            let risk = a.positive("risk")?;
            if risk > 1.0 {
                return err("`risk` must be in 0..1");
            }
            num(calc::bankroll_needed(
                a.positive("winrate")?,
                a.positive("sd")?,
                risk,
            ))
        },
    ),
    f(
        "downswing_hands",
        &[("winrate", Num), ("sd", Num), ("depth", Num)],
        "Thousands of hands, on average, until the first fall of `depth` from the best result, `winrate` (above 0) and `sd` per 100 hands.",
        |a| {
            num(calc::downswing_hands(
                a.positive("winrate")?,
                a.positive("sd")?,
                a.positive("depth")?,
            ) / 1000.0)
        },
    ),
    f(
        "miss_all",
        &[("chance", Num), ("tries", Num)],
        "Chance that something with `chance` (0–1) each time never happens in `tries`.",
        |a| num(calc::miss_all(a.share("chance")?, a.count("tries")?)),
    ),
    f(
        "combos",
        &[("range", Text)],
        "Number of combos in a range (e.g. \"AKs\" = 4, \"QQ\" = 6, \"AKo\" = 12).",
        |a| num(a.range("range")?.combos()),
    ),
    f(
        "choose",
        &[("n", Num), ("k", Num)],
        "Binomial coefficient n choose k.",
        |a| {
            let (n, k) = (a.count("n")?, a.count("k")?);
            if k > n {
                return num(0.0);
            }
            let k = k.min(n - k);
            num((0..k).fold(1.0, |acc, i| acc * f64::from(n - i) / f64::from(i + 1)))
        },
    ),
    f(
        "add",
        &[("a", Num), ("b", Num)],
        "a + b (pots: the small blind plus the big blind).",
        |a| num(a.num("a") + a.num("b")),
    ),
    f(
        "mul",
        &[("a", Num), ("b", Num)],
        "a × b (counting: 3 aces × 4 kings).",
        |a| num(a.num("a") * a.num("b")),
    ),
    f(
        "min",
        &[("a", Num), ("b", Num)],
        "The smaller of a and b (effective stacks).",
        |a| num(a.num("a").min(a.num("b"))),
    ),
    f(
        "div",
        &[("a", Num), ("b", Num)],
        "a / b (unit changes: chips to big blinds).",
        |a| num(a.num("a") / a.positive("b")?),
    ),
    f(
        "cards",
        &[("c", Text)],
        "Cards as text, for the `cards` formatter (\"AhKh\").",
        |a| {
            let c = a.text("c");
            taful_core::cards::parse_cards(c).map_err(|e| ExprError(e.to_string()))?;
            Ok(Value::Text(c.to_owned()))
        },
    ),
];

fn function(name: &str) -> Option<&'static Function> {
    FUNCTIONS.iter().find(|f| f.name == name)
}

/// Evaluates a parsed expression.
pub fn eval(expr: &Expr, spots: Option<&dyn SpotProvider>) -> Result<Value, ExprError> {
    match &expr.call {
        Call::Calc { name, args } => {
            let Some(f) = function(name) else {
                return err(format!("unknown function `{name}`"));
            };
            for (k, v) in args {
                let Some((_, ty)) = f.params.iter().find(|(p, _)| p == k) else {
                    return err(format!("`{name}` has no argument `{k}`"));
                };
                let ok = matches!((ty, v), (Num, Arg::Num(_)) | (Text, Arg::Text(_)));
                if !ok {
                    let want = if *ty == Num {
                        "a number"
                    } else {
                        "a \"string\""
                    };
                    return err(format!("`{name}`: `{k}` must be {want}"));
                }
            }
            for (p, _) in f.params {
                if !args.iter().any(|(k, _)| k == p) {
                    return err(format!("`{name}` needs argument `{p}`"));
                }
            }
            (f.eval)(&Args(args))
        }
        Call::Spot { id, method, args } => match spots {
            Some(s) => s.cite(id, method, args),
            None => err(format!(
                "spot citation `{id}.{method}` needs the strategy library (M4)"
            )),
        },
    }
}

/// A rendered placeholder: display text and, for numbers, the value in the
/// formatter's unit (percentage points for `pct`), used by numeric quizzes.
#[derive(Debug, Clone, PartialEq)]
pub struct Rendered {
    pub text: String,
    pub value: Option<f64>,
}

/// Parses, evaluates and formats one placeholder source for `locale`.
pub fn render(
    source: &str,
    locale: &str,
    spots: Option<&dyn SpotProvider>,
) -> Result<Rendered, ExprError> {
    let expr = parse(source)?;
    let value = eval(&expr, spots)?;
    format::apply(expr.formatter.as_ref(), &value, locale)
}

/// Replaces every placeholder in `text`. Errors are collected per
/// placeholder; the text keeps the raw placeholder where one failed.
pub fn substitute(
    text: &str,
    locale: &str,
    spots: Option<&dyn SpotProvider>,
) -> (String, Vec<(String, ExprError)>) {
    let placeholders = match find_placeholders(text) {
        Ok(p) => p,
        Err(e) => return (text.to_owned(), vec![(String::new(), e)]),
    };
    let mut out = String::with_capacity(text.len());
    let mut errors = Vec::new();
    let mut last = 0;
    for p in placeholders {
        out.push_str(&text[last..p.span.start]);
        match render(&p.source, locale, spots) {
            Ok(r) => out.push_str(&r.text),
            Err(e) => {
                out.push_str(&text[p.span.clone()]);
                errors.push((p.source, e));
            }
        }
        last = p.span.end;
    }
    out.push_str(&text[last..]);
    (out, errors)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(src: &str) -> Result<String, ExprError> {
        render(src, "en-US", None).map(|r| r.text)
    }

    #[test]
    fn tournament_and_variance_functions() {
        assert_eq!(
            r("calc: icm(stacks=\"5000 3000 2000\", payouts=\"50 30 20\", player=1) | pct(1)")
                .unwrap(),
            "38.4%"
        );
        // Four equal stacks for three equal seats: 3/4 at risk to win 1/4.
        assert_eq!(
            r("calc: bubble_factor(stacks=\"10 10 10 10\", payouts=\"1 1 1\", player=1, villain=2)").unwrap(),
            "3.00"
        );
        assert_eq!(
            r("calc: icm_call(fold=\"10 10 10 10\", win=\"20 0 10 10\", lose=\"0 20 10 10\", payouts=\"1 1 1\", player=1) | pct(0)").unwrap(),
            "75%"
        );
        // Simulated, and close to the exact 81.9% of aces over kings.
        let kings = |f: &str| {
            r(&format!(
                "calc: {f}(hero=\"AhAd\", villain=\"KK\", board=\"\") | pct(0)"
            ))
        };
        assert_eq!(kings("equity_vs_range").unwrap(), "82%");
        assert_eq!(
            r("calc: push_folds(hero=\"AsKd\", calls=\"AA\") | pct(1)").unwrap(),
            "99.8%"
        );
        // Almost never called: the 1.5 in the middle.
        assert_eq!(
            r("calc: push_ev(hero=\"AsKd\", calls=\"AA\", pot=1.5, risk=9.5, call=9) | bb(1)")
                .unwrap(),
            "1.5 bb"
        );
        assert_eq!(
            r("calc: swing(sd=90, hands=10000) | bb(0)").unwrap(),
            "900 bb"
        );
        assert_eq!(
            r("calc: loss_chance(winrate=9, sd=90, hands=10000) | pct(1)").unwrap(),
            "15.9%"
        );
        assert_eq!(
            r("calc: downswing_chance(winrate=5, sd=100, depth=1000) | pct(1)").unwrap(),
            "36.8%"
        );
        assert_eq!(
            r("calc: miss_all(chance=0.5, tries=3) | pct(1)").unwrap(),
            "12.5%"
        );

        assert_eq!(
            r("calc: downswing_hands(winrate=5, sd=100, depth=1000) | int").unwrap(),
            "14"
        );
        // Uneven stacks: who is `player` and who is `villain` matters.
        let bubble = |p, v| {
            r(&format!("calc: bubble_factor(stacks=\"6000 3500 3000 1000\", payouts=\"50 30 20\", player={p}, villain={v})")).unwrap()
        };
        assert_eq!((bubble(1, 2), bubble(2, 1)), ("1.39".into(), "2.84".into()));
        // A push that is called often.
        assert_eq!(
            r("calc: push_ev(hero=\"Kh8c\", calls=\"22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s\", pot=2.5, risk=9.5, call=9) | bb(1)").unwrap(),
            "1.4 bb"
        );
        let many = vec!["5"; 17].join(" ");
        let e = r(&format!(
            "calc: icm(stacks=\"{many}\", payouts=\"1\", player=1)"
        ))
        .unwrap_err();
        assert!(e.0.contains("16 players"), "{e}");
        for bad in [
            "calc: icm(stacks=\"5 5\", payouts=\"1\", player=0)",
            "calc: icm(stacks=\"5 5\", payouts=\"1\", player=3)",
            "calc: icm(stacks=\"5 -5\", payouts=\"1\", player=1)",
            "calc: icm(stacks=\"5 5\", payouts=\"x\", player=1)",
            "calc: icm_call(fold=\"5 5\", win=\"10 0\", lose=\"0 9\", payouts=\"1\", player=1)",
            "calc: bubble_factor(stacks=\"5 5\", payouts=\"1\", player=1, villain=1)",
            "calc: loss_chance(winrate=5, sd=0, hands=100)",
            "calc: downswing_hands(winrate=0, sd=90, depth=1000)",
            "calc: miss_all(chance=2, tries=3)",
            "calc: bankroll_needed(winrate=0, sd=90, risk=0.05)",
            "calc: bankroll_needed(winrate=5, sd=90, risk=5)",
        ] {
            assert!(r(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn final_table_and_bounty_functions() {
        // Each value is worked by hand in `taful-core`'s `calc` tests.
        let seats = "fold=\"10 10 10 10\", win=\"20 0 10 10\", lose=\"0 20 10 10\", payouts=\"1 1 1\", player=1";
        assert_eq!(
            r(&format!(
                "calc: icm_bounty_call({seats}, bounty=0.25) | pct(0)"
            ))
            .unwrap(),
            "60%"
        );
        assert_eq!(
            r("calc: chip_chop(stacks=\"6 3 1\", payouts=\"50 30 20\", player=2) | pct(0)")
                .unwrap(),
            "32%"
        );
        assert_eq!(
            r("calc: bounty_chips(cash=5, prize=10, stack=10000) | int").unwrap(),
            r("calc: mul(a=5, b=1000) | int").unwrap()
        );
        assert_eq!(
            r("calc: bounty_call(pot=2000, bet=9000, bounty=5000) | pct(0)").unwrap(),
            "36%"
        );
        // Heads-up, winner takes all: 19 at risk for 3, and 22% equity for
        // kings against aces only, (19 − 8.9) / (22 − 8.9).
        let push = |hero: &str, lose: &str| {
            r(&format!(
                "calc: icm_push_folds(hero=\"{hero}\", calls=\"AA\", fold=\"19 21\", steal=\"22 18\", win=\"40 0\", lose=\"{lose}\", payouts=\"1\", player=1) | pct(0)"
            ))
        };
        assert_eq!(push("KhKd", "0 40").unwrap(), "80%");
        assert!(push("KhKd", "0 39").is_err());
        assert!(r("calc: bounty_call(pot=2000, bet=9000, bounty=0)").is_err());
        assert!(r("calc: chip_chop(stacks=\"6 3 1\", payouts=\"50 30\", player=1)").is_err());
    }

    #[test]
    fn spec_example() {
        assert_eq!(
            r("calc: pot_odds(pot=100, bet=50) | pct(1)").unwrap(),
            "25.0%"
        );
        assert_eq!(
            render("calc: pot_odds(pot=100, bet=50) | pct(1)", "pt-BR", None)
                .unwrap()
                .text,
            "25,0%"
        );
        let v = render("calc: pot_odds(pot=100, bet=50) | pct(1)", "en-US", None).unwrap();
        assert_eq!(v.value, Some(25.0));
    }

    #[test]
    fn functions() {
        assert_eq!(r("calc: mdf(pot=100, bet=50) | pct(0)").unwrap(), "67%");
        assert_eq!(r("calc: alpha(pot=100, bet=100) | pct(0)").unwrap(), "50%");
        assert_eq!(
            r("calc: bluff_ev(folds=0.4, pot=10, bet=5) | bb(1)").unwrap(),
            "1.0 bb"
        );
        assert!(r("calc: bluff_ev(folds=40, pot=10, bet=5) | bb(1)").is_err());
        assert_eq!(r("calc: spr(stack=400, pot=100) | ratio").unwrap(), "4.0:1");
        assert_eq!(
            r("calc: geometric_bet(pot=10, stack=40, streets=2) | pct(0)").unwrap(),
            "100%"
        );
        assert_eq!(r("calc: combos(range=\"AKs\") | int").unwrap(), "4");
        assert_eq!(r("calc: combos(range=\"AKo\") | int").unwrap(), "12");
        assert_eq!(r("calc: combos(range=\"QQ\") | int").unwrap(), "6");
        assert_eq!(r("calc: choose(n=52, k=2) | int").unwrap(), "1,326");
        assert_eq!(
            render("calc: choose(n=52, k=2) | int", "pt-BR", None)
                .unwrap()
                .text,
            "1.326"
        );
        assert_eq!(
            r("calc: outs(hero=\"AhJh\", villain=\"KsKc\", board=\"Kh7h2d\") | int").unwrap(),
            "8"
        );
        assert_eq!(
            r("calc: hit_probability(outs=9, cards=2) | pct(1)").unwrap(),
            "35.0%"
        );
        assert_eq!(r("calc: flop_hit(outs=2) | pct(1)").unwrap(), "11.8%");
        // 34 of 1,326 hands, eight players: 1 − (1 − 34/1326)^8.
        assert_eq!(
            r("calc: someone_has(range=\"QQ+, AKs, AKo\", players=8) | pct(1)").unwrap(),
            "18.8%"
        );
        assert_eq!(
            r("calc: rake(pot=200, rate=0.05, cap=3) | bb(0)").unwrap(),
            "3 bb"
        );
        assert_eq!(
            r("calc: pot_odds_raked(pot=10, bet=5, rate=0.05, cap=3) | pct(1)").unwrap(),
            "26.3%"
        );
        assert_eq!(
            r("calc: rule_of_2_and_4(outs=15, cards=2) | pct(0)").unwrap(),
            "53%"
        );
        assert_eq!(
            r("calc: call_ev(equity=0.25, pot=100, bet=50) | bb(1)").unwrap(),
            "0.0 bb"
        );
        assert_eq!(r("calc: cards(c=\"AhKs\") | cards").unwrap(), "A♥ K♠");
        assert_eq!(r("calc: mul(a=3, b=4) | int").unwrap(), "12");
        assert_eq!(r("calc: div(a=300, b=2) | int").unwrap(), "150");
        assert!(r("calc: div(a=1, b=0)").is_err());
        let e = render(
            "calc: equity_vs_range(hero=\"AsKs\", villain=\"QQ\", board=\"2c7dJh\") | pct(1)",
            "en-US",
            None,
        )
        .unwrap();
        assert!((20.0..30.0).contains(&e.value.unwrap()), "{e:?}");
    }

    #[test]
    fn errors() {
        for bad in [
            "calc: nope(x=1)",
            "calc: pot_odds(pot=100)",
            "calc: pot_odds(pot=100, bet=50, x=1)",
            "calc: pot_odds(pot=\"100\", bet=50)",
            "calc: pot_odds(pot=100, pot=100)",
            "calc: pot_odds(pot=100, bet=50) | nope",
            "calc: pot_odds(pot=100, bet=50) | pct(9)",
            "calc: pot_odds(pot=0, bet=50)",
            "calc: pot_odds(pot=100, bet=50) extra",
            "calc pot_odds(pot=100, bet=50)",
            "loop: x()",
            "calc: hit_probability(outs=9, cards=3)",
            "calc: geometric_bet(pot=10, stack=40, streets=0)",
            "calc: geometric_bet(pot=10, stack=40, streets=4)",
            "calc: flop_hit(outs=51)",
            "calc: rake(pot=20, rate=5, cap=3)",
            "calc: rake(pot=20, rate=0.05, cap=-1)",
            "calc: outs(hero=\"AhAh\", villain=\"KsKc\", board=\"Kh7h2d\")",
            "calc: cards(c=\"Zz\")",
            "spot: srp.freq(\"BTN\", \"bet33\")",
        ] {
            assert!(r(bad).is_err(), "{bad} should fail");
        }
    }

    #[test]
    fn finding_and_substituting() {
        let text = "Need {{ calc: pot_odds(pot=100,bet=50) | pct(1) }} and {{calc: mdf(pot=100, bet=50)|pct(0)}}.";
        let ps = find_placeholders(text).unwrap();
        assert_eq!(ps.len(), 2);
        assert_eq!(ps[0].source, "calc: pot_odds(pot=100, bet=50) | pct(1)");
        assert_eq!(ps[1].source, "calc: mdf(pot=100, bet=50) | pct(0)");
        let (out, errs) = substitute(text, "en-US", None);
        assert!(errs.is_empty());
        assert_eq!(out, "Need 25.0% and 67%.");
        assert!(find_placeholders("oops {{ calc: x(").is_err());
        let (out, errs) = substitute("a {{ calc: nope() }} b", "en-US", None);
        assert_eq!(errs.len(), 1);
        assert_eq!(out, "a {{ calc: nope() }} b");
    }

    #[test]
    fn normalization_keeps_strings() {
        assert_eq!(
            normalize(" calc:  combos( range = \"AKs, QQ\" )|int "),
            "calc: combos(range=\"AKs, QQ\") | int"
        );
    }

    #[test]
    fn spot_syntax_parses() {
        let e = parse("spot: srp-btn-bb.freq(\"BTN\", \"bet33\") | pct(0)").unwrap();
        assert_eq!(
            e.call,
            Call::Spot {
                id: "srp-btn-bb".into(),
                method: "freq".into(),
                args: vec![Arg::Text("BTN".into()), Arg::Text("bet33".into())],
            }
        );
        struct Fixed;
        impl SpotProvider for Fixed {
            fn cite(&self, _: &str, _: &str, _: &[Arg]) -> Result<Value, ExprError> {
                Ok(Value::Num(0.42))
            }
        }
        let out = render(
            "spot: srp-btn-bb.freq(\"BTN\", \"bet33\") | pct(0)",
            "en-US",
            Some(&Fixed),
        )
        .unwrap();
        assert_eq!(out.text, "42%");
    }
}
