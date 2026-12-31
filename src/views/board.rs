//! Which panels are on which widgets page, and where. Panels that are switched off leave no gap:
//! the next ones move up, and the last ones grow.

use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Panel {
    Clock,
    Todo,
    Weather,
    Battery,
    Stats,
    Timer,
    Reminders,
}
use Panel::*;

/// In the usual order, with what the settings show for them.
pub const PANELS: [(Panel, &str, &str); 7] = [
    (Clock, icons::GLOBE, "Clock"),
    (Todo, icons::CHECK, "To do"),
    (Weather, icons::SUN, "Weather"),
    (Battery, icons::BATTERY, "Battery"),
    (Stats, icons::CPU, "PC stats"),
    (Timer, icons::TIMER, "Timer"),
    (Reminders, icons::BELL, "Reminders"),
];

impl Panel {
    /// How many of a page's four spaces it takes.
    fn size(self) -> usize {
        match self {
            Stats | Timer => 2,
            Reminders => 4,
            _ => 1,
        }
    }
}

/// Every panel in the person's order, and whether it is shown.
pub fn panels(c: &Config) -> Vec<(Panel, &'static str, &'static str, bool)> {
    let mut l: Vec<_> = PANELS.iter().enumerate().map(|(i, (p, icon, name))| {
        let k = format!("{p:?}");
        let at = c.panel_order.iter().position(|o| *o == k).unwrap_or(100 + i);
        (at, (*p, *icon, *name, !c.panel_hidden.contains(&k)))
    }).collect();
    l.sort_by_key(|e| e.0);
    l.into_iter().map(|e| e.1).collect()
}

/// The panels page by page: each goes to the first page with room for it. `also` is shown even when switched off.
pub fn pages(c: &Config, also: Option<Panel>) -> Vec<Vec<Panel>> {
    let mut out: Vec<Vec<Panel>> = vec![];
    for (p, ..) in panels(c).into_iter().filter(|p| p.3 || Some(p.0) == also) {
        let free = |l: &Vec<Panel>| 4 - l.iter().map(|p| p.size()).sum::<usize>();
        match out.iter().position(|l| free(l) >= p.size()) {
            Some(i) => out[i].push(p),
            None => out.push(vec![p]),
        }
    }
    out
}

/// The panels on show now.
pub fn page(c: &Config, v: &View) -> Vec<Panel> {
    let mut l = pages(c, v.also);
    if l.is_empty() {
        return vec![];
    }
    l.swap_remove(v.page.min(l.len() - 1))
}
/// Turns to the page with this panel, also when it is switched off.
pub fn show(c: &Config, v: &mut View, p: Panel) {
    v.also = Some(p);
    v.tab = Tab::Widgets;
    v.page = pages(c, v.also).iter().position(|l| l.contains(&p)).unwrap_or(0);
}

/// Which side of a panel the round button in the middle covers a bit of.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Side {
    None,
    Left,
    Right,
}

const X: f32 = 30.0;
const Y: f32 = 52.0;
const WIDE: f32 = 690.0;
const TALL: f32 = 283.0;
const COL: f32 = 337.0;
const ROW: f32 = 134.0;
/// Middle of the right column and the lower row.
const X2: f32 = 383.0;
const Y2: f32 = 201.0;

/// Where each panel of a page goes, and the round button if there are more pages.
pub fn place(l: &[Panel], more: bool) -> (Vec<(Panel, R, Side)>, Option<(f32, f32)>) {
    let mid = more.then_some((375.0, 193.5));
    let side = |s| if more { s } else { Side::None };
    let col = |right: bool| r(if right { X2 } else { X }, Y, COL, TALL);
    let cell = |right: bool, low: bool| r(if right { X2 } else { X }, if low { Y2 } else { Y }, COL, ROW);
    let at = |right: bool| side(if right { Side::Left } else { Side::Right });
    if let [p] = l {
        // One alone fills the page. The button then stands beside it.
        let b = r(X, Y, if more && *p != Reminders { WIDE - 80.0 } else { WIDE }, TALL);
        return (vec![(*p, b, Side::None)], if *p == Reminders { mid } else { more.then_some((X + WIDE - 35.0, 193.5)) });
    }
    let small: Vec<Panel> = l.iter().copied().filter(|p| p.size() == 1).collect();
    let big: Vec<Panel> = l.iter().copied().filter(|p| p.size() == 2).collect();
    let mut out = vec![];
    match (small.as_slice(), big.as_slice()) {
        (s, [b]) => {
            // The small ones share the other column.
            let right = l[0].size() == 1;
            out.push((*b, col(right), at(right)));
            for (i, p) in s.iter().enumerate() {
                out.push((*p, if s.len() == 1 { col(!right) } else { cell(!right, i == 1) }, at(!right)));
            }
        }
        (_, [a, b, ..]) => out.extend([(*a, col(false), at(false)), (*b, col(true), at(true))]),
        ([a, b], _) => out.extend([(*a, col(false), at(false)), (*b, col(true), at(true))]),
        (s, _) => {
            for (i, p) in s.iter().enumerate() {
                let lone = i == 2 && s.len() == 3;
                let b = if lone { r(X, Y2, WIDE, ROW) } else { cell(i % 2 == 1, i > 1) };
                out.push((*p, b, if lone { Side::None } else { at(i % 2 == 1) }));
            }
        }
    }
    (out, mid)
}

/// The button's sign: what the next page holds.
pub fn sign(next: &[Panel]) -> &'static str {
    match next {
        l if l.contains(&Reminders) => icons::BELL,
        l if l.contains(&Timer) => icons::TIMER,
        l if l.contains(&Stats) => icons::CPU,
        _ => icons::GRID,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn without(l: &[Panel]) -> Config {
        Config { panel_hidden: l.iter().map(|p| format!("{p:?}")).collect(), ..Default::default() }
    }

    #[test]
    fn nothing_changes_until_asked() {
        assert_eq!(pages(&Config::default(), None), [vec![Clock, Todo, Weather, Battery], vec![Stats, Timer], vec![Reminders]]);
        let (l, b) = place(&[Clock, Todo, Weather, Battery], true);
        assert_eq!(l.iter().map(|p| (p.1.x, p.1.y, p.1.w, p.1.h)).collect::<Vec<_>>(), [(30.0, 52.0, 337.0, 134.0), (383.0, 52.0, 337.0, 134.0), (30.0, 201.0, 337.0, 134.0), (383.0, 201.0, 337.0, 134.0)]);
        assert_eq!(b, Some((375.0, 193.5)));
    }

    #[test]
    fn the_rest_moves_up() {
        assert_eq!(pages(&without(&[Todo, Battery]), None), [vec![Clock, Weather, Stats], vec![Timer], vec![Reminders]], "the person's own example");
        assert_eq!(pages(&without(&[Todo]), None)[0], [Clock, Weather, Battery], "PC stats needs two spaces");
        assert_eq!(pages(&without(&[Stats, Timer]), None).len(), 2);
        assert_eq!(pages(&without(&[Todo, Battery, Stats, Reminders]), None), [[Clock, Weather, Timer]]);
        let mut c = without(&PANELS.map(|p| p.0));
        assert!(pages(&c, None).is_empty());
        assert_eq!(pages(&c, Some(Timer)), [[Timer]], "a timer that rings is still seen");
        c = Config { panel_order: vec!["Timer".into(), "Gone".into()], ..Default::default() };
        assert_eq!(pages(&c, None)[..2], [vec![Timer, Clock, Todo], vec![Weather, Battery, Stats]]);
    }

    #[test]
    fn every_page_is_filled_without_overlaps() {
        for bits in 1..128u32 {
            let c = without(&PANELS.iter().enumerate().filter(|(i, _)| bits & (1 << i) == 0).map(|p| p.1 .0).collect::<Vec<_>>());
            let all = pages(&c, None);
            assert_eq!(all.iter().flatten().count(), bits.count_ones() as usize);
            for l in &all {
                let (p, _) = place(l, all.len() > 1);
                assert_eq!(p.len(), l.len());
                let area: f32 = p.iter().map(|p| p.1.w * p.1.h).sum();
                assert!(area > 0.85 * WIDE * TALL, "{l:?} leaves a hole");
                for (i, a) in p.iter().enumerate() {
                    assert!(a.1.x >= X && a.1.x + a.1.w <= X + WIDE && a.1.y >= Y && a.1.y + a.1.h <= Y + TALL);
                    assert!(p[..i].iter().all(|b| a.1.x + a.1.w <= b.1.x || b.1.x + b.1.w <= a.1.x || a.1.y + a.1.h <= b.1.y || b.1.y + b.1.h <= a.1.y), "{l:?} overlap");
                }
            }
        }
    }
}
