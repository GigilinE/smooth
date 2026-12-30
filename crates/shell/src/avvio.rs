//! Only in this fork: the island of "Avvio Claude" and its panel. The program speaks Italian only, and so does this.
//! Everything of ours is here and in `core/avvio.rs`; elsewhere there are only calls, so that new versions of Smooth merge easily.
use crate::jobs::{Link, Msg};
use crate::state::{Act, State};
use crate::ui::{g, Kind, Ui};
use crate::views::bar::{percent, speed};
use smooth_core::avvio::{Avvio, Level, CURVE};
use smooth_core::color::{Color, Palette};
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};
use smooth_platform::util;
use std::path::PathBuf;

pub const NAME: &str = "Avvio Claude";
/// Milliseconds between two looks at the file, while somebody can see the island.
pub const EVERY: u64 = 3000;
/// It is never even close to that.
const LARGEST: u64 = 64 << 10;

const PAD: f32 = 18.0;
const STATUS: f32 = 44.0;
const TRAFFIC: f32 = 84.0;
const GAP: f32 = 10.0;
const HEAD: f32 = 26.0;
const LINE: f32 = 32.0;
const FOOT: f32 = 34.0;

fn local(rest: &str) -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join(rest)
}
/// The path is ours and never one from the file, and so are the few words it can be given.
fn run(args: String) -> Act {
    Act::Jump(local(r"Programs\ClaudeAvvio\claude-avvio-finestra.exe").to_string_lossy().into_owned(), args)
}

pub fn look(link: &Link) {
    let link = link.clone();
    util::thread("avvio", move || {
        let file = local(r"ClaudeAvvio\smooth.json");
        let fits = std::fs::metadata(&file).is_ok_and(|m| m.len() <= LARGEST);
        let text = if fits { std::fs::read_to_string(&file).ok() } else { None };
        link.send(Msg::Avvio(text.and_then(|t| Avvio::read(&t, util::now()))));
    });
}

pub fn color(c: &Palette, a: Option<&Avvio>) -> Color {
    match a.map(|a| a.level) {
        None => c.dim,
        Some(Level::Ok) => c.good,
        Some(Level::Sync) => c.accent,
        Some(Level::Warning) => c.warn,
        Some(Level::Error) => c.bad,
    }
}
/// How far the other computers are.
pub fn number(a: Option<&Avvio>) -> String {
    // Not 100% before everything is there.
    a.and_then(Avvio::done).map_or("–".into(), |v| percent(if v < 1.0 { v.min(0.99) } else { v }))
}
/// All of the island in words.
pub fn detail(st: &State) -> String {
    let Some(a) = &st.avvio.now else { return "non in esecuzione".into() };
    match a.open {
        0 => a.says.clone(),
        1 => format!("{} · Claude aperto in 1 progetto", a.says),
        n => format!("{} · Claude aperto in {n} progetti", a.says),
    }
}

pub fn size(st: &State, max: f32) -> (f32, f32) {
    let h = match &st.avvio.now {
        None => 210.0,
        Some(a) => {
            let list = |n: usize| if n > 0 { HEAD + n as f32 * LINE + GAP } else { 0.0 };
            PAD * 2.0 + 30.0 + STATUS + GAP + TRAFFIC + GAP + list(a.computer.len()) + list(a.projects.len()) + FOOT
        }
    };
    (360.0, h.min(max))
}

pub fn panel(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut head = a.cut_top(30.0);
    head.h = 24.0;
    let now = st.avvio.now.as_ref();
    ui.right(now.map_or("", |a| &a.here), head.cut_right(130.0), 12.5, 400, c.dim);
    ui.text(NAME, head, 15.0, 600, c.text);
    let mut foot = a.cut_bottom(FOOT);
    let Some(d) = now else {
        ui.empty(a, g::INFO, "Non è in esecuzione", "I dati arrivano dalla sua icona vicino all'orologio");
        ui.button(foot, None, "Apri Avvio Claude", Kind::Normal, run(String::new()));
        return;
    };
    let left = foot.cut_left((foot.w - GAP) / 2.0);
    foot.cut_left(GAP);
    ui.button(left, None, "Computer", Kind::Normal, run("stato".into()));
    ui.button(foot, None, "Sincronizzazione", Kind::Normal, run("attivita".into()));

    let r = a.cut_top(STATUS);
    a.cut_top(GAP);
    ui.card(r);
    ui.p.circle(r.x + 18.0, r.cy(), 5.0, color(&c, now));
    ui.text(&d.says, rect(r.x + 34.0, r.y, r.w - 46.0, r.h), 13.0, 600, c.text);

    let r = a.cut_top(TRAFFIC);
    a.cut_top(GAP);
    ui.card(r);
    let t = &st.avvio.traffic;
    let peak = t.iter().flat_map(|t| [t.0, t.1]).fold(64.0 * 1024.0, f32::max);
    for (down, col) in [(true, c.accent), (false, c.good)] {
        let rest = std::iter::repeat_n(0.0, CURVE.saturating_sub(t.len()));
        let all: Vec<f32> = rest.chain(t.iter().map(|t| if down { t.0 } else { t.1 } / peak)).collect();
        ui.p.chart(rect(r.x + 12.0, r.y + 30.0, r.w - 24.0, r.h - 40.0), &all, 2.0, col, down);
    }
    let line = rect(r.x + 14.0, r.y + 8.0, r.w - 28.0, 18.0);
    for (half, what, v, col) in [(0.0, tr("Download"), d.down, c.accent), (0.5, tr("Upload"), d.up, c.good)] {
        let q = rect(line.x + line.w * half, line.y, line.w / 2.0, line.h);
        ui.p.circle(q.x + 4.0, q.cy(), 3.5, col);
        ui.text(&format!("{what} {}", speed(&st.cfg.bar, v)), rect(q.x + 14.0, q.y, q.w - 14.0, q.h), 12.0, 400, c.dim);
    }

    if !d.computer.is_empty() {
        ui.text("Computer", a.cut_top(HEAD), 12.5, 600, c.dim);
        for p in &d.computer {
            let mut r = a.cut_top(LINE);
            let (says, col) = match () {
                _ if p.paused => ("in pausa".into(), c.warn),
                _ if !p.on => ("non collegato".into(), c.faint),
                _ if p.pct >= 100.0 => ("allineato".into(), c.good),
                _ => (percent((p.pct / 100.0).min(0.99)), c.accent),
            };
            ui.p.circle(r.x + 6.0, r.cy(), 4.0, col);
            r.cut_left(20.0);
            ui.right(&says, r.cut_right(110.0), 12.5, 400, c.dim);
            ui.text(&p.name, r, 13.0, 400, c.text);
        }
        a.cut_top(GAP);
    }
    if !d.projects.is_empty() {
        ui.text("Progetti", a.cut_top(HEAD), 12.5, 600, c.dim);
        for p in &d.projects {
            // On a low screen there is no room for all.
            if a.h < LINE {
                break;
            }
            let mut r = a.cut_top(LINE);
            let says = match (p.busy, p.open) {
                (true, _) => "al lavoro",
                (_, true) => "aperto",
                _ => "",
            };
            ui.spot(rect(r.x - 8.0, r.y, r.w + 16.0, r.h), &p.name, 11.0, run(format!("progetto \"{}\"", p.name))).detail = says.into();
            ui.p.icon(g::FOLDER, r.cut_left(20.0).center(16.0, 16.0), 14.0, c.dim);
            ui.right(says, r.cut_right(80.0), 12.5, 400, if p.busy { c.accent } else { c.dim });
            ui.text(&p.name, rect(r.x + 2.0, r.y, r.w - 2.0, r.h), 13.0, 400, c.text);
        }
    }
}

/// Something to show in `--render`.
pub fn demo() -> Avvio {
    let json = r#"{"ora":1,"qui":"PC","livello":"sync","testo":"Sincronizzazione in corso: da inviare 12,4 MB","giu":168000,"su":2621440,"aperti":2,
        "computer":[{"nome":"Portatile","on":true,"pct":100},{"nome":"Server","on":true,"pct":96.2}],
        "progetti":[{"nome":"smooth","aperto":true,"occ":true},{"nome":"sito-web","aperto":true},{"nome":"gestionale"},{"nome":"appunti"}]}"#;
    Avvio::read(json, 1).unwrap_or_default()
}
