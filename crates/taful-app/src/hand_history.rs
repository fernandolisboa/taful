//! Hand-history text from PokerStars and GG (GGPoker), parsed into plain
//! data (D31, #106). No rules engine here: [`crate::import`] maps a parsed
//! hand onto the engine and grades it.
//!
//! Only cash No Limit Hold'em is read. Everything else is rejected with a
//! reason ([`Rejected`]) instead of failing the whole file: other games,
//! tournaments, antes, straddles, irregular blinds (dead blinds, a missing
//! small blind) and money added to the pot by the site (GG's Cash Drop).
//!
//! Amounts are kept in hundredths of the currency unit (cents), exactly as
//! written; the importer scales them to big blinds.

use std::collections::HashMap;

use taful_core::cards::{Card, Hand};

/// Where a stored hand comes from: a site's hand history, or logged by
/// hand at a live table ([`crate::live`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Site {
    PokerStars,
    Gg,
    Live,
}

impl Site {
    pub const ALL: [Site; 3] = [Site::PokerStars, Site::Gg, Site::Live];

    /// Stable id (`hands.source`, i18n `import-site-<id>`).
    pub fn id(self) -> &'static str {
        match self {
            Site::PokerStars => "pokerstars",
            Site::Gg => "gg",
            Site::Live => "live",
        }
    }

    pub fn parse(id: &str) -> Option<Site> {
        Site::ALL.into_iter().find(|s| s.id() == id)
    }
}

/// Amount in hundredths of the table's currency (cents, or chips × 100).
pub type Amount = u64;

/// One player's betting action as written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RawKind {
    Fold,
    Check,
    /// Chips added to call.
    Call(Amount),
    /// A bet of this size.
    Bet(Amount),
    /// A raise to this street total.
    Raise(Amount),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawAction {
    pub player: String,
    pub kind: RawKind,
    /// "and is all-in".
    pub all_in: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeatLine {
    /// Seat number as printed (1-based, may have gaps).
    pub seat: u32,
    pub name: String,
    pub stack: Amount,
}

/// A hand as the site wrote it.
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedHand {
    pub site: Site,
    /// The site's hand id (`RC1234567890`, `243798273402`).
    pub id: String,
    /// When the site says the hand was played (ms since the epoch).
    pub played_at: Option<i64>,
    pub sb: Amount,
    pub bb: Amount,
    /// The button's seat number.
    pub button: u32,
    /// Players dealt in, by seat number.
    pub seats: Vec<SeatLine>,
    pub hero: String,
    pub hero_cards: Hand,
    /// `(player, amount)` of the small and big blind posts, in order.
    pub small_blind: Option<(String, Amount)>,
    pub big_blind: Option<(String, Amount)>,
    /// Actions per street, preflop first.
    pub streets: Vec<Vec<RawAction>>,
    /// The board (the first run when the hand was run more than once).
    pub board: Vec<Card>,
    /// Hole cards shown at showdown (or after).
    pub shown: HashMap<String, Hand>,
    /// What each player took from the pot (after rake), including an
    /// all-in cash-out.
    pub collected: HashMap<String, Amount>,
}

/// Why a hand was not imported. `id` names the i18n message
/// (`import-why-<id>`); `detail` is shown with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rejected {
    /// Another game (Omaha, limit, short deck…): the game's name.
    Game(String),
    Tournament,
    Ante,
    Straddle,
    /// Dead blinds, a missing or extra blind post, a button on an empty seat.
    Blinds,
    /// Money the site added to the pot (GG's Cash Drop).
    ExtraMoney,
    /// No `Dealt to` line with hero's cards.
    NoHero,
    /// More or fewer players than a table holds.
    Players,
    /// Text the importer cannot follow (what and where).
    Malformed(String),
}

impl Rejected {
    pub fn id(&self) -> &'static str {
        match self {
            Rejected::Game(_) => "game",
            Rejected::Tournament => "tournament",
            Rejected::Ante => "ante",
            Rejected::Straddle => "straddle",
            Rejected::Blinds => "blinds",
            Rejected::ExtraMoney => "extra-money",
            Rejected::NoHero => "no-hero",
            Rejected::Players => "players",
            Rejected::Malformed(_) => "malformed",
        }
    }

    pub fn detail(&self) -> &str {
        match self {
            Rejected::Game(s) | Rejected::Malformed(s) => s,
            _ => "",
        }
    }

    /// Where the importer stopped following a malformed hand, for the error
    /// log: never the hand's own text, which the log promises not to hold.
    pub fn place(&self) -> Option<&str> {
        let Rejected::Malformed(s) = self else {
            return None;
        };
        Some(if s.starts_with("line ") {
            s
        } else if s.starts_with("header") {
            "header"
        } else {
            "the actions do not follow the rules"
        })
    }
}

impl std::fmt::Display for Rejected {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.detail() {
            "" => f.write_str(self.id()),
            d => write!(f, "{}: {d}", self.id()),
        }
    }
}

/// One hand's text in a file: its site and id when the header could be
/// read, and the parse result.
#[derive(Debug, Clone, PartialEq)]
pub struct HandText {
    pub site: Site,
    pub id: String,
    pub parsed: Result<ParsedHand, Rejected>,
}

/// Every hand in a hand-history file, in file order. Text that does not
/// start with a known header is skipped.
pub fn parse_file(text: &str) -> Vec<HandText> {
    split_hands(text)
        .into_iter()
        .map(|lines| match header(lines[0]) {
            Some((site, id, _)) => HandText {
                site,
                id: id.to_string(),
                parsed: parse_hand(&lines),
            },
            // A header in another language or an old format: reported.
            None => HandText {
                site: Site::PokerStars,
                id: foreign_id(lines[0]),
                parsed: Err(Rejected::Malformed(format!("header: {}", lines[0]))),
            },
        })
        .collect()
}

/// Lines of each hand: a hand starts at a header line.
fn split_hands(text: &str) -> Vec<Vec<&str>> {
    let mut hands: Vec<Vec<&str>> = Vec::new();
    for raw in text.lines() {
        // Byte order mark, Windows line ends, stray spaces.
        let line = raw.trim_start_matches('\u{feff}').trim();
        if header(line).is_some() || foreign_header(line) {
            hands.push(vec![line]);
        } else if let Some(h) = hands.last_mut()
            && !line.is_empty()
        {
            h.push(line);
        }
    }
    hands
}

/// A PokerStars header this parser cannot read (the client writes hand
/// histories in its own language; older files say `Game #`): it still
/// starts a hand, so the hand is reported instead of merged into the last.
fn foreign_header(line: &str) -> bool {
    line.starts_with("PokerStars ") && line.contains('#') && line.contains(':')
}

/// The id after `#` in a header, as far as it can be read.
fn foreign_id(line: &str) -> String {
    line.split_once('#')
        .map(|(_, r)| r.split([':', ' ']).next().unwrap_or("").to_string())
        .filter(|id| !id.is_empty())
        .unwrap_or_else(|| "?".into())
}

/// `(site, hand id, rest of the line)` of a header line.
fn header(line: &str) -> Option<(Site, &str, &str)> {
    let (site, after) = if let Some(r) = line.strip_prefix("PokerStars ") {
        let i = r.find("Hand #")?;
        // `PokerStars Hand #`, `PokerStars Zoom Hand #`, `PokerStars Home Game Hand #`.
        if r[..i].len() > 12 {
            return None;
        }
        (Site::PokerStars, &r[i + "Hand #".len()..])
    } else {
        (Site::Gg, line.strip_prefix("Poker Hand #")?)
    };
    let (id, rest) = after.split_once(':')?;
    let id = id.trim();
    if id.is_empty() || id.contains(' ') {
        return None;
    }
    Some((site, id, rest.trim()))
}

/// An amount as written: `$1,234.50`, `€0.05`, `0.10`, `1,000`.
pub fn parse_amount(s: &str) -> Option<Amount> {
    let s = s
        .trim()
        .trim_start_matches(|c: char| !c.is_ascii_digit() && c != '.')
        .trim_end_matches(|c: char| !c.is_ascii_digit());
    let s: String = s.chars().filter(|&c| c != ',').collect();
    if s.is_empty() {
        return None;
    }
    let (whole, frac) = s.split_once('.').unwrap_or((&s, ""));
    if frac.len() > 2
        || !whole
            .chars()
            .chain(frac.chars())
            .all(|c| c.is_ascii_digit())
    {
        return None;
    }
    let whole: u64 = if whole.is_empty() {
        0
    } else {
        whole.parse().ok()?
    };
    let frac: u64 = match frac.len() {
        0 => 0,
        1 => frac.parse::<u64>().ok()? * 10,
        _ => frac.parse().ok()?,
    };
    whole.checked_mul(100)?.checked_add(frac)
}

/// The cards inside the last `[...]` of `s`.
fn bracket_cards(s: &str) -> Option<Vec<Card>> {
    let open = s.rfind('[')?;
    let close = open + s[open..].find(']')?;
    s[open + 1..close]
        .split_whitespace()
        .map(|c| c.parse::<Card>().ok())
        .collect()
}

fn hand_of(cards: &[Card]) -> Option<Hand> {
    match cards {
        [a, b] => Hand::new(*a, *b),
        _ => None,
    }
}

/// Header after the hand id: game, stakes, date.
struct Header {
    sb: Amount,
    bb: Amount,
    played_at: Option<i64>,
}

fn parse_header(site: Site, rest: &str) -> Result<Header, Rejected> {
    let bad = |m: &str| Rejected::Malformed(format!("header: {m}"));
    if rest.starts_with("Tournament") || rest.contains("Tournament #") {
        return Err(Rejected::Tournament);
    }
    // `{Club #123} Hold'em No Limit ($0.05/$0.10 USD) - 2023/02/17 …`
    let rest = match rest.strip_prefix('{') {
        Some(r) => r.split_once('}').map_or(r, |(_, b)| b).trim(),
        None => rest,
    };
    let open = rest.find('(').ok_or_else(|| bad("no stakes"))?;
    let game = rest[..open].trim();
    if game != "Hold'em No Limit" {
        return Err(Rejected::Game(game.to_string()));
    }
    let close = open + rest[open..].find(')').ok_or_else(|| bad("no stakes"))?;
    let stakes: Vec<&str> = rest[open + 1..close].split('/').collect();
    let (sb, bb) = match stakes.as_slice() {
        [sb, bb] => (parse_amount(sb), parse_amount(bb)),
        // A third number is an ante.
        [_, _, _] => return Err(Rejected::Ante),
        _ => (None, None),
    };
    let (Some(sb), Some(bb)) = (sb, bb) else {
        return Err(bad("stakes"));
    };
    if bb == 0 || sb > bb {
        return Err(bad("stakes"));
    }
    let date = rest[close + 1..].trim().trim_start_matches('-').trim();
    Ok(Header {
        sb,
        bb,
        played_at: played_at(site, date),
    })
}

/// When the hand was played. PokerStars writes the player's zone and, in
/// brackets, Eastern Time (or only ET); GG writes UTC.
fn played_at(site: Site, date: &str) -> Option<i64> {
    let (text, zone) = match site {
        Site::PokerStars => {
            let et = match (date.find('['), date.find(']')) {
                (Some(a), Some(b)) if a < b => &date[a + 1..b],
                _ => date,
            };
            let t = et.trim();
            let t = t.strip_suffix("ET").map_or(t, str::trim);
            (t, "America/New_York")
        }
        Site::Gg | Site::Live => (date, "UTC"),
    };
    let dt = jiff::civil::DateTime::strptime("%Y/%m/%d %H:%M:%S", text.trim()).ok()?;
    let tz = jiff::tz::TimeZone::get(zone).unwrap_or(jiff::tz::TimeZone::UTC);
    Some(dt.to_zoned(tz).ok()?.timestamp().as_millisecond())
}

/// `Seat 3: name ($10.50 in chips)` (optionally `is sitting out`).
fn seat_line(line: &str) -> Option<(SeatLine, bool)> {
    let r = line.strip_prefix("Seat ")?;
    let (num, rest) = r.split_once(": ")?;
    let seat: u32 = num.trim().parse().ok()?;
    let chips = rest.find(" in chips")?;
    let open = rest[..chips].rfind('(')?;
    let name = rest[..open].trim_end().to_string();
    let stack = parse_amount(&rest[open + 1..chips])?;
    let after = &rest[chips..];
    let out = after.contains("sitting out") || after.contains("out of hand");
    Some((SeatLine { seat, name, stack }, out))
}

/// The seated player whose name starts `line` followed by `sep`, longest
/// name first (names may contain spaces and colons).
fn speaker<'a>(names: &[&'a str], line: &'a str, sep: &str) -> Option<(&'a str, &'a str)> {
    names
        .iter()
        .filter(|n| line.len() > n.len() && line.starts_with(**n))
        .filter_map(|n| line[n.len()..].strip_prefix(sep).map(|rest| (*n, rest)))
        .max_by_key(|(n, _)| n.len())
}

/// The amount right after `verb ` in `rest`.
fn amount_after(rest: &str, verb: &str) -> Option<Amount> {
    parse_amount(rest.strip_prefix(verb)?.split_whitespace().next()?)
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Section {
    Setup,
    Street(usize),
    Showdown,
    Summary,
}

fn parse_hand(lines: &[&str]) -> Result<ParsedHand, Rejected> {
    let (site, id, rest) = header(lines[0]).ok_or(Rejected::Malformed("header".into()))?;
    let head = parse_header(site, rest)?;
    let mut button: Option<u32> = None;
    let mut seats: Vec<SeatLine> = Vec::new();
    let mut out: Vec<String> = Vec::new();
    let mut dealt: Vec<String> = Vec::new();
    let mut hero: Option<(String, Hand)> = None;
    let mut small_blind = None;
    let mut big_blind = None;
    let mut streets: Vec<Vec<RawAction>> = vec![Vec::new()];
    let mut board: Vec<Card> = Vec::new();
    let mut shown: HashMap<String, Hand> = HashMap::new();
    let mut collected: HashMap<String, Amount> = HashMap::new();
    let mut section = Section::Setup;
    let mut runs = 0;

    for (n, &line) in lines.iter().enumerate().skip(1) {
        let bad = |m: &str| Rejected::Malformed(format!("line {}: {m}", n + 1));
        if let Some(marker) = line.strip_prefix("*** ") {
            let name = marker.split(" ***").next().unwrap_or("").trim();
            let (street, first) = match name {
                "HOLE CARDS" => (Some(0), true),
                "FLOP" => (Some(1), true),
                "TURN" => (Some(2), true),
                "RIVER" => (Some(3), true),
                "FIRST FLOP" => (Some(1), true),
                "FIRST TURN" => (Some(2), true),
                "FIRST RIVER" => (Some(3), true),
                n if n.starts_with("SECOND ") || n.starts_with("THIRD ") => {
                    runs += 1;
                    (None, false)
                }
                "SHOW DOWN" | "SHOWDOWN" | "FIRST SHOW DOWN" | "FIRST SHOWDOWN" => {
                    section = section.max(Section::Showdown);
                    (None, false)
                }
                "SUMMARY" => {
                    section = Section::Summary;
                    (None, false)
                }
                _ => (None, false),
            };
            if let (Some(st), true) = (street, first)
                && runs == 0
            {
                // A street is dealt only after the one before it.
                if st > 0 {
                    let cards = bracket_cards(marker).ok_or_else(|| bad("board"))?;
                    let all = if st == 1 {
                        cards
                    } else {
                        board.iter().copied().chain(cards).collect()
                    };
                    if all.len() != st + 2 {
                        return Err(bad("board"));
                    }
                    board = all;
                    while streets.len() <= st {
                        streets.push(Vec::new());
                    }
                }
                section = Section::Street(st);
            }
            continue;
        }

        match section {
            Section::Setup => {
                if let Some(r) = line.strip_prefix("Table ") {
                    let at = r.find("Seat #").ok_or_else(|| bad("button"))?;
                    let num = r[at + "Seat #".len()..]
                        .split_whitespace()
                        .next()
                        .and_then(|s| s.parse().ok())
                        .ok_or_else(|| bad("button"))?;
                    button = Some(num);
                    continue;
                }
                if let Some((s, sitting_out)) = seat_line(line) {
                    if sitting_out {
                        out.push(s.name.clone());
                    }
                    seats.push(s);
                    continue;
                }
                let names: Vec<&str> = seats.iter().map(|s| s.name.as_str()).collect();
                if line.starts_with("Cash Drop") {
                    return Err(Rejected::ExtraMoney);
                }
                // `name will be allowed to play after the button`: waits
                // for the big blind, not dealt in.
                if let Some((who, _)) = speaker(&names, line, " will be allowed to play") {
                    out.push(who.to_string());
                    continue;
                }
                let Some((who, act)) = speaker(&names, line, ": ") else {
                    continue;
                };
                if act.starts_with("is sitting out") || act.starts_with("sits out") {
                    out.push(who.to_string());
                    continue;
                }
                if act.starts_with("posts the ante") || act.starts_with("posts ante") {
                    return Err(Rejected::Ante);
                }
                if act.contains("straddle") {
                    return Err(Rejected::Straddle);
                }
                if let Some(a) = amount_after(act, "posts small blind") {
                    if small_blind.is_some() {
                        return Err(Rejected::Blinds);
                    }
                    small_blind = Some((who.to_string(), a));
                } else if let Some(a) = amount_after(act, "posts big blind") {
                    if big_blind.is_some() {
                        return Err(Rejected::Blinds);
                    }
                    big_blind = Some((who.to_string(), a));
                } else if act.starts_with("posts") {
                    // Dead blinds, `posts small & big blinds`.
                    return Err(Rejected::Blinds);
                }
            }
            Section::Street(st) => {
                if line.starts_with("Cash Drop") {
                    return Err(Rejected::ExtraMoney);
                }
                if let Some(r) = line.strip_prefix("Dealt to ") {
                    let cards = r.contains('[').then(|| bracket_cards(r)).flatten();
                    let name = r.split(" [").next().unwrap_or(r).trim().to_string();
                    if let Some(h) = cards.as_deref().and_then(hand_of) {
                        if hero.is_some() {
                            // Several players with cards: a hand seen as an
                            // observer or replayer, not one hero played.
                            return Err(Rejected::NoHero);
                        }
                        hero = Some((name.clone(), h));
                    }
                    dealt.push(name);
                    continue;
                }
                let names: Vec<&str> = seats.iter().map(|s| s.name.as_str()).collect();
                if let Some((who, a)) = collect_line(&names, line) {
                    *collected.entry(who.to_string()).or_default() += a;
                    continue;
                }
                let Some((who, act)) = speaker(&names, line, ": ") else {
                    continue;
                };
                if act.contains("straddle") {
                    return Err(Rejected::Straddle);
                }
                if act.starts_with("posts") {
                    return Err(Rejected::Blinds);
                }
                if let Some(a) = cash_out(act) {
                    *collected.entry(who.to_string()).or_default() += a;
                    continue;
                }
                if let Some(cards) = act.strip_prefix("shows ").and_then(bracket_cards) {
                    if let Some(h) = hand_of(&cards) {
                        shown.insert(who.to_string(), h);
                    }
                    continue;
                }
                let all_in = act.contains("all-in");
                let kind = if act.starts_with("folds") {
                    RawKind::Fold
                } else if act.starts_with("checks") {
                    RawKind::Check
                } else if act.starts_with("calls") {
                    RawKind::Call(amount_after(act, "calls").ok_or_else(|| bad("call"))?)
                } else if act.starts_with("bets") {
                    RawKind::Bet(amount_after(act, "bets").ok_or_else(|| bad("bet"))?)
                } else if act.starts_with("raises") {
                    let to = act.split(" to ").nth(1).ok_or_else(|| bad("raise"))?;
                    RawKind::Raise(
                        parse_amount(to.split_whitespace().next().unwrap_or(""))
                            .ok_or_else(|| bad("raise"))?,
                    )
                } else {
                    // Mucks, chat, time bank, sitting out…
                    continue;
                };
                streets[st].push(RawAction {
                    player: who.to_string(),
                    kind,
                    all_in,
                });
            }
            Section::Showdown | Section::Summary => {
                let names: Vec<&str> = seats.iter().map(|s| s.name.as_str()).collect();
                if section == Section::Showdown {
                    if let Some((who, a)) = collect_line(&names, line) {
                        *collected.entry(who.to_string()).or_default() += a;
                        continue;
                    }
                    if let Some((who, act)) = speaker(&names, line, ": ") {
                        if let Some(a) = cash_out(act) {
                            *collected.entry(who.to_string()).or_default() += a;
                        } else if let Some(h) = act
                            .strip_prefix("shows ")
                            .and_then(bracket_cards)
                            .as_deref()
                            .and_then(hand_of)
                        {
                            shown.insert(who.to_string(), h);
                        }
                    }
                    continue;
                }
                // Summary: `Seat 3: Hero (button) showed [Ah Kd] and won …`
                // or `mucked [..]`.
                if let Some(r) = line.strip_prefix("Seat ")
                    && let Some((_, rest)) = r.split_once(": ")
                    && let Some((who, _)) = names
                        .iter()
                        .filter(|n| rest.starts_with(**n))
                        .map(|n| (*n, ()))
                        .max_by_key(|(n, _)| n.len())
                    && (rest.contains("showed [") || rest.contains("mucked ["))
                {
                    let at = rest.find("showed [").or_else(|| rest.find("mucked ["));
                    if let Some(h) = at
                        .and_then(|i| bracket_cards(&rest[..i + rest[i..].find(']')? + 1]))
                        .as_deref()
                        .and_then(hand_of)
                    {
                        shown.entry(who.to_string()).or_insert(h);
                    }
                }
            }
        }
    }

    let (hero, hero_cards) = hero.ok_or(Rejected::NoHero)?;
    let button = button.ok_or(Rejected::Malformed("no button".into()))?;
    // GG lists every player dealt in; PokerStars only hero, so there a
    // listed player is in unless sitting out.
    let seats: Vec<SeatLine> = if site == Site::Gg && dealt.len() > 1 {
        seats
            .into_iter()
            .filter(|s| dealt.contains(&s.name))
            .collect()
    } else {
        seats
            .into_iter()
            .filter(|s| !out.contains(&s.name))
            .collect()
    };
    if !(2..=9).contains(&seats.len()) {
        return Err(Rejected::Players);
    }
    if !seats.iter().any(|s| s.name == hero) {
        return Err(Rejected::NoHero);
    }
    shown.insert(hero.clone(), hero_cards);
    Ok(ParsedHand {
        site,
        id: id.to_string(),
        played_at: head.played_at,
        sb: head.sb,
        bb: head.bb,
        button,
        seats,
        hero,
        hero_cards,
        small_blind,
        big_blind,
        streets,
        board,
        shown,
        collected,
    })
}

/// `name collected $1.20 from pot` (or `from side pot-1`, `from main pot`).
fn collect_line<'a>(names: &[&'a str], line: &'a str) -> Option<(&'a str, Amount)> {
    let (who, rest) = speaker(names, line, " collected ")?;
    Some((who, parse_amount(rest.split_whitespace().next()?)?))
}

/// GG's all-in insurance: `Receives Cashout ($4.20)`; PokerStars' all-in
/// cash out: `Cashed out the hand for $4.20`.
fn cash_out(act: &str) -> Option<Amount> {
    if let Some(r) = act.strip_prefix("Receives Cashout") {
        return parse_amount(r.trim().trim_start_matches('(').trim_end_matches(')'));
    }
    let r = act
        .strip_prefix("Cashed out the hand for")
        .or_else(|| act.strip_prefix("cashed out the hand for"))?;
    parse_amount(r.split_whitespace().next()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_malformed_hand_is_logged_without_its_text() {
        let place = |s: &str| Rejected::Malformed(s.into()).place().map(str::to_owned);
        assert_eq!(place("line 12: board").as_deref(), Some("line 12: board"));
        assert_eq!(place("header: Hand #1 AhKd").as_deref(), Some("header"));
        assert!(!place("Ana bets 5").unwrap().contains("Ana"));
        assert_eq!(Rejected::NoHero.place(), None);
    }

    #[test]
    fn amounts() {
        assert_eq!(parse_amount("$0.05"), Some(5));
        assert_eq!(parse_amount("$1,234.5"), Some(123_450));
        assert_eq!(parse_amount("€10"), Some(1000));
        assert_eq!(parse_amount("($3)"), Some(300));
        assert_eq!(parse_amount("1,000"), Some(100_000));
        assert_eq!(parse_amount("$0.005"), None);
        assert_eq!(parse_amount("abc"), None);
    }

    #[test]
    fn headers() {
        assert_eq!(
            header("PokerStars Hand #243798273402:  Hold'em No Limit ($0.05/$0.10 USD)")
                .map(|h| (h.0, h.1)),
            Some((Site::PokerStars, "243798273402"))
        );
        assert_eq!(
            header("PokerStars Zoom Hand #1: Hold'em No Limit ($0.05/$0.10)").map(|h| h.0),
            Some(Site::PokerStars)
        );
        assert_eq!(
            header("Poker Hand #RC123: Hold'em No Limit ($0.02/$0.05)").map(|h| (h.0, h.1)),
            Some((Site::Gg, "RC123"))
        );
        assert!(header("Seat 1: x ($1 in chips)").is_none());
    }

    #[test]
    fn dates() {
        // 15:30 Eastern in February is 20:30 UTC.
        let ms = played_at(
            Site::PokerStars,
            "2023/02/17 21:30:12 CET [2023/02/17 15:30:12 ET]",
        )
        .unwrap();
        let utc = jiff::Timestamp::from_millisecond(ms).unwrap().to_string();
        assert_eq!(utc, "2023-02-17T20:30:12Z");
        let ms = played_at(Site::Gg, "2024/01/15 20:11:05").unwrap();
        let utc = jiff::Timestamp::from_millisecond(ms).unwrap().to_string();
        assert_eq!(utc, "2024-01-15T20:11:05Z");
    }
}
