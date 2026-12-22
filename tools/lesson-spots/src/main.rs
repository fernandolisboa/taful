//! `lesson-spots <LIBRARY> [CONTENT] [--only <lesson id,…>]`: looks up every
//! solver spot in the lessons (D33) in a postflop library folder and prints
//! what the reader will get (each action's frequency and EV), or why the
//! spot does not resolve. Exits non-zero if any spot does not. Run it in
//! release mode: a debug build solves rivers coarsely.
//!
//! `content-check` covers what needs no library; this covers the rest.

use std::fmt::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;

use taful_app::lesson_spot::SpotDraft;
use taful_app::preflop::GradedDecision;
use taful_app::training::Trainers;
use taful_content::{Files, Library, SOURCE_LOCALE};

const USAGE: &str = "usage: lesson-spots <LIBRARY> [CONTENT] [--only <lesson id,…>]";

struct Opts {
    library: PathBuf,
    content: PathBuf,
    only: Option<Vec<String>>,
}

fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Opts, String> {
    let mut paths = Vec::new();
    let mut only = None;
    let mut args = args.into_iter();
    while let Some(a) = args.next() {
        match a.as_str() {
            "--only" => {
                let ids = args.next().ok_or(USAGE)?;
                only = Some(ids.split(',').map(|s| s.trim().to_owned()).collect());
            }
            _ if a.starts_with('-') => return Err(USAGE.into()),
            _ => paths.push(PathBuf::from(a)),
        }
    }
    let mut paths = paths.into_iter();
    let (Some(library), content, None) = (paths.next(), paths.next(), paths.next()) else {
        return Err(USAGE.into());
    };
    Ok(Opts {
        library,
        content: content.unwrap_or_else(|| "content".into()),
        only,
    })
}

/// Every spot of the lessons, in lesson order: its report and whether it
/// resolves.
fn report(
    lib: &Library,
    trainers: &Trainers,
    only: Option<&[String]>,
    mut print: impl FnMut(&str),
) -> (usize, usize) {
    let (mut total, mut failed) = (0, 0);
    for (id, by_locale) in &lib.lessons {
        if only.is_some_and(|o| !o.contains(id)) {
            continue;
        }
        let Some(lesson) = by_locale.get(SOURCE_LOCALE) else {
            continue;
        };
        for (i, d) in lesson.spots().iter().enumerate() {
            total += 1;
            let mut out = format!("{id}, spot {}: {}\n", i + 1, d.key());
            match look_up(lib, trainers, d) {
                Ok(rows) => out.push_str(&table(&rows)),
                Err(errs) => {
                    failed += 1;
                    for e in errs {
                        let _ = writeln!(out, "  DOES NOT RESOLVE: {e}");
                    }
                }
            }
            print(&out);
        }
    }
    (total, failed)
}

/// The spot graded once per action, in tree order.
fn look_up(
    lib: &Library,
    trainers: &Trainers,
    d: &SpotDraft,
) -> Result<Vec<GradedDecision>, Vec<String>> {
    let errs = d.check(lib.profiles.keys().map(String::as_str));
    if !errs.is_empty() {
        return Err(errs);
    }
    let spot = trainers.lesson_spot(d).map_err(|e| vec![e.to_string()])?;
    spot.actions(trainers)
        .into_iter()
        .map(|a| trainers.answer(&spot, a).map_err(|e| vec![e.to_string()]))
        .collect()
}

fn table(rows: &[GradedDecision]) -> String {
    let mut out = String::new();
    let Some(first) = rows.first() else {
        return out;
    };
    let vs = first.vs_profile.as_ref();
    let _ = writeln!(
        out,
        "  pot {:.2} bb, amounts in chips (100 = 1 bb)",
        first.pot_bb
    );
    let _ = write!(
        out,
        "  {:<8}{:>7}{:>8}{:>10}",
        "action", "hand", "range", "EV bb"
    );
    if let Some(v) = vs {
        let _ = write!(out, "{:>10}  (EV against {})", "ref EV", v.profile);
    }
    out.push('\n');
    for (i, g) in rows.iter().enumerate() {
        let _ = write!(
            out,
            "  {:<8}{:>6.1}%{:>7.1}%{:>10.3}",
            g.actions[i].to_string(),
            g.hand_freqs[i] * 100.0,
            g.range_freqs[i] * 100.0,
            g.hand_evs[i],
        );
        if let Some(v) = vs {
            let _ = write!(out, "{:>10.3}", v.reference_evs[i]);
        }
        let _ = writeln!(out, "  {}", g.grade.id());
    }
    out
}

fn run() -> Result<bool, String> {
    let o = parse_args(std::env::args().skip(1))?;
    let files = Files::from_dir(&o.content).map_err(|e| format!("{}: {e}", o.content.display()))?;
    let (lib, findings) = Library::load(&files);
    for f in &findings {
        eprintln!("{f}");
    }
    // A block that does not parse is not in the list of spots below.
    let picked = |id: &String| o.only.as_ref().is_none_or(|only| only.contains(id));
    let mut broken = findings
        .iter()
        .map(ToString::to_string)
        .filter(|f| match &o.only {
            Some(only) => only.iter().any(|id| f.contains(&format!("/{id}.md"))),
            None => true,
        })
        .count();
    for (id, by_locale) in lib.lessons.iter().filter(|(id, _)| picked(id)) {
        if let Some(Err(errs)) = by_locale.get(SOURCE_LOCALE).map(|l| l.render(None)) {
            broken += errs.len();
            for e in errs {
                eprintln!("lessons/{SOURCE_LOCALE}/{id}.md: {e}");
            }
        }
    }
    if let Some(id) = o
        .only
        .iter()
        .flatten()
        .find(|id| !lib.lessons.contains_key(*id))
    {
        return Err(format!("no lesson `{id}` in {}", o.content.display()));
    }
    let trainers = Trainers::open(o.library.clone()).map_err(|e| e.to_string())?;
    if let Err(e) = &trainers.postflop {
        return Err(format!("{}: {e}", o.library.display()));
    }
    let (total, failed) = report(&lib, &trainers, o.only.as_deref(), |s| println!("{s}"));
    println!("{total} spot(s), {failed} not resolved");
    Ok(failed == 0 && broken == 0)
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("lesson-spots: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    fn lesson(id: &str, spots: &str) -> (String, String) {
        (
            format!("lessons/en-US/{id}.md"),
            format!("+++\nid = \"{id}\"\nversion = 1\ntitle = \"t\"\n+++\n{spots}"),
        )
    }

    #[test]
    fn every_spot_is_printed_or_explained() {
        let nit = include_str!("../../../content/bots/nit.toml");
        let mut files = vec![("bots/nit.toml".to_owned(), nit.to_owned())];
        files.push(lesson(
            "good",
            "```spot\nconfig: btn-sb-3bp\nflop: Th9h6s\nhero: SB AsAd\nopponent: nit\n```\n",
        ));
        files.push(lesson(
            "bad",
            "```spot\nconfig: btn-sb-3bp\nflop: Th9h6s\nline: SB:b300\nhero: BTN AsAd\n```\n\n\
             ```spot\nconfig: btn-sb-3bp\nflop: Th9h6s\nhero: SB ThAd\n```\n",
        ));
        let files = Files(files.into_iter().collect());
        let (lib, _) = Library::load(&files);
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../crates/taful-app/tests/fixtures/postflop-profiles");
        let trainers = Trainers::open(fixture).unwrap();
        let mut out = String::new();
        let got = report(&lib, &trainers, None, |s| out.push_str(s));
        assert_eq!(got, (3, 2), "{out}");
        assert!(out.contains("bad, spot 1"), "{out}");
        assert!(
            out.contains("SB:b300 is not in the tree; it has x"),
            "{out}"
        );
        assert!(out.contains("Th shows twice"), "{out}");
        assert!(out.contains("(EV against nit)"), "{out}");
        assert!(out.contains("best"), "{out}");
        let only = ["good".to_owned()];
        assert_eq!(report(&lib, &trainers, Some(&only), |_| ()), (1, 0));
    }

    #[test]
    fn arguments() {
        let args = |s: &str| parse_args(s.split_whitespace().map(str::to_owned));
        let o = args("lib --only a,b").unwrap();
        assert_eq!(o.library, PathBuf::from("lib"));
        assert_eq!(o.content, PathBuf::from("content"));
        assert_eq!(o.only.unwrap(), ["a", "b"]);
        assert_eq!(args("lib other").unwrap().content, PathBuf::from("other"));
        for bad in ["", "a b c", "lib --only", "lib --what"] {
            assert!(args(bad).is_err(), "{bad}");
        }
    }
}
