//! Only in this fork: what the program "Avvio Claude" tells about itself, for its island.
//! It writes a small file every few seconds (`finestra/smooth.go` there), and we only ever read it.
use serde::Deserialize;
use std::collections::VecDeque;

/// How old, in seconds, the file may be. It is written every 30 at least, so an older one means that nobody writes it any more.
const FRESH: i64 = 90;
/// More of anything has no room in the panel.
const MOST: usize = 6;
/// How many readings the curve shows.
pub const CURVE: usize = 60;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Ok,
    Sync,
    #[serde(rename = "errore")]
    Error,
    /// Also whatever a newer version may say.
    #[default]
    #[serde(other, rename = "avviso")]
    Warning,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Computer {
    #[serde(rename = "nome")]
    pub name: String,
    pub on: bool,
    #[serde(rename = "pausa")]
    pub paused: bool,
    /// How much of everything it has, 0–100.
    pub pct: f32,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Project {
    #[serde(rename = "nome")]
    pub name: String,
    /// Claude is open there, on this computer.
    #[serde(rename = "aperto")]
    pub open: bool,
    #[serde(rename = "occ")]
    pub busy: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Avvio {
    #[serde(rename = "ora")]
    written: i64,
    /// The name of this computer.
    #[serde(rename = "qui")]
    pub here: String,
    #[serde(rename = "livello")]
    pub level: Level,
    #[serde(rename = "testo")]
    pub says: String,
    /// Bytes per second.
    #[serde(rename = "giu")]
    pub down: f64,
    #[serde(rename = "su")]
    pub up: f64,
    pub computer: Vec<Computer>,
    /// So many projects have Claude open, also those the list has no room for.
    #[serde(rename = "aperti")]
    pub open: usize,
    #[serde(rename = "progetti")]
    pub projects: Vec<Project>,
}

/// A name that can stand in a command line between quotes, and is no path.
fn plain(name: &str) -> bool {
    !name.trim().is_empty() && name.len() <= 128 && !name.starts_with('.') && !name.contains(|c: char| c.is_control() || r#"\/:*?"<>|"#.contains(c))
}

impl Avvio {
    /// What the file says, unless it is too old, or no such file. `now` in seconds since 1970.
    pub fn read(text: &str, now: i64) -> Option<Avvio> {
        let mut a: Avvio = serde_json::from_str(text).ok()?;
        // Without a time it is not from there.
        if a.written <= 0 || now.saturating_sub(a.written).saturating_abs() > FRESH {
            return None;
        }
        a.computer.truncate(MOST);
        a.projects.retain(|p| plain(&p.name));
        a.projects.truncate(MOST);
        (a.down, a.up) = (a.down.max(0.0), a.up.max(0.0));
        Some(a)
    }
    /// How far the computers are that are there, 0–1: as far as the last of them.
    pub fn done(&self) -> Option<f32> {
        self.computer.iter().filter(|c| c.on && !c.paused).map(|c| (c.pct / 100.0).clamp(0.0, 1.0)).reduce(f32::min)
    }
    /// Claude is at work in one of them.
    pub fn busy(&self) -> bool {
        self.projects.iter().any(|p| p.busy)
    }
}

/// What to show, and how fast it was lately.
#[derive(Default)]
pub struct Shown {
    pub now: Option<Avvio>,
    pub traffic: VecDeque<(f32, f32)>,
    /// Somebody can see it, so the file is being read.
    pub watched: bool,
}
impl Shown {
    /// The next reading. Says whether there is anything new to see.
    pub fn next(&mut self, a: Option<Avvio>) -> bool {
        let same = |x: &Option<Avvio>, y: &Option<Avvio>| match (x, y) {
            (Some(x), Some(y)) => Avvio { written: y.written, ..x.clone() } == *y,
            (None, None) => true,
            _ => false,
        };
        let changed = !same(&self.now, &a);
        self.traffic.push_back(a.as_ref().map_or((0.0, 0.0), |a| (a.down as f32, a.up as f32)));
        while self.traffic.len() > CURVE {
            self.traffic.pop_front();
        }
        self.now = a;
        // A curve moves on until there is nothing left on it.
        changed || self.traffic.iter().any(|t| *t != (0.0, 0.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const FILE: &str = r#"{"v":1,"ora":1000,"qui":"PC","livello":"sync","testo":"In corso","giu":2048,"su":0,"aperti":7,
        "computer":[{"nome":"Server","on":true,"pct":98.5},{"nome":"Portatile","on":false,"pct":0},{"nome":"Fermo","on":true,"pausa":true,"pct":3}],
        "progetti":[{"nome":"smooth","aperto":true,"occ":true},{"nome":"a & b"},{"nome":"x\" & calc"},{"nome":"..\\su"}]}"#;

    #[test]
    fn reads_what_avvio_claude_writes() {
        let a = Avvio::read(FILE, 1030).unwrap();
        assert_eq!((a.level, a.here.as_str(), a.down, a.done()), (Level::Sync, "PC", 2048.0, Some(0.985)));
        assert_eq!(a.projects.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["smooth", "a & b"], "nothing that could leave its quotes");
        assert_eq!((a.open, a.busy()), (7, true));
    }
    #[test]
    fn an_old_or_broken_file_is_none() {
        assert_eq!(Avvio::read(FILE, 1000 + FRESH + 1), None);
        assert_eq!(Avvio::read(FILE, 1000 - FRESH - 1), None);
        for t in ["", "{", "[]", "7", r#"{"ora":"x"}"#] {
            assert_eq!(Avvio::read(t, 0), None, "{t}");
        }
        let newer = Avvio::read(r#"{"ora":5,"livello":"altro","nuovo":[1]}"#, 5).unwrap();
        assert_eq!((newer.level, newer.done()), (Level::Warning, None));
    }
    #[test]
    fn is_only_painted_when_there_is_something_new() {
        let quiet = |t| Avvio::read(&FILE.replace("2048", "0").replace("1000", t), t.parse().unwrap());
        let mut s = Shown::default();
        assert!(s.next(quiet("1000")));
        assert!(!s.next(quiet("1003")), "only the time is another");
        assert!(s.next(Avvio::read(FILE, 1000)));
        for _ in 0..CURVE - 1 {
            assert!(s.next(quiet("1000")), "the curve still moves");
        }
        assert!(!s.next(quiet("1000")));
        assert!(s.next(None));
        assert_eq!(s.traffic.len(), CURVE);
    }
}
