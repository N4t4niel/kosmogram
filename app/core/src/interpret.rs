//! Builds the reading sections from the hand-written texts in `data/vyklady`.
//! Every combination the app can show has its own text (tests/pokryti.rs checks it), so nothing is composed here.
use crate::aspects::Aspect;
use crate::chart::{Body, Chart};
use crate::data::*;
use crate::model::Settings;
use crate::names::{self, Name};
use crate::search::Hit;
use crate::texts;
use serde::Serialize;

/// What a reading item points at in the wheel, so the UI can highlight it.
/// `outer` bodies are in the outer ring of a double wheel; `line` is an aspect (a, b) as drawn.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Mark {
    pub inner: Vec<usize>,
    pub outer: Vec<usize>,
    pub house: Option<usize>,
    pub line: Option<(usize, usize)>,
}

impl Mark {
    pub fn body(i: usize, house: Option<usize>) -> Self {
        Mark { inner: vec![i], house, ..Default::default() }
    }
    pub fn aspect(a: usize, b: usize, a_outer: bool, b_outer: bool) -> Self {
        let mut m = Mark { line: Some((a, b)), ..Default::default() };
        if a_outer { m.outer.push(a) } else { m.inner.push(a) }
        if b_outer { m.outer.push(b) } else { m.inner.push(b) }
        m
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Item {
    pub title: String,
    pub text: String,
    pub mark: Mark,
}

#[derive(Clone, Debug, Serialize)]
pub struct Section {
    pub title: String,
    pub items: Vec<Item>,
}

/// "ve 3. domě" but "v 5. domě": the numeral is read as an ordinal (druhém, třetím, čtvrtém, dvanáctém).
fn in_house(h: usize) -> String {
    let pre = if matches!(h, 2 | 3 | 4 | 12) { "ve" } else { "v" };
    format!("{pre} {h}. domě")
}

fn has_house(b: &Body) -> bool {
    !matches!(OBJECTS[b.index].kind, ObjKind::Asc | ObjKind::Mc)
}

fn placement_title(b: &Body) -> String {
    let house = match (b.house, has_house(b)) {
        (Some(h), true) => format!(", {h}. dům"),
        _ => String::new(),
    };
    let r = if b.retro { " (zpětný pohyb)" } else { "" };
    format!("{} {}{house}{r}", b.name, SIGNS_LOC[b.sign])
}

/// Which family of hand-written texts a chart uses. Radix texts speak about a birth,
/// so solar returns, lunar returns and composites have their own.
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Radix,
    Solar,
    Lunar,
    Composite,
}

impl Kind {
    fn prefix(self) -> &'static str {
        match self {
            Kind::Radix => "",
            Kind::Solar => "Solární | ",
            Kind::Lunar => "Lunární | ",
            Kind::Composite => "Složený | ",
        }
    }
}

pub fn placements(c: &Chart) -> Section {
    placement_section(c, Kind::Radix)
}

pub fn placements_of(c: &Chart, kind: Kind) -> Section {
    placement_section(c, kind)
}

fn placement_section(c: &Chart, kind: Kind) -> Section {
    let p = kind.prefix();
    let items = c
        .bodies
        .iter()
        .filter_map(|b| {
            // Returns read the sign only for the angles (and the Moon of a solar return); a body
            // without a house then has nothing of its own to say and is left out.
            let mut parts: Vec<&str> = texts::sign(&format!("{p}{}", b.name), b.sign_name).into_iter().collect();
            if let (Some(h), true) = (b.house, has_house(b)) {
                parts.extend(texts::house(&format!("{p}{}", b.name), h));
            }
            if let (true, Kind::Radix, Some(t)) = (b.retro, kind, texts::get(&format!("{} | Zpětný pohyb", b.name))) {
                parts.push(t);
            }
            (!parts.is_empty()).then(|| Item { title: placement_title(b), text: parts.join(" "), mark: Mark::body(b.index, b.house.filter(|_| has_house(b))) })
        })
        .collect();
    Section { title: "Planety ve znameních a domech".into(), items }
}

/// Relative to the aspect's own orb, because minor aspects allow only a few degrees.
fn exactness(a: &Aspect) -> &'static str {
    match a.orb / a.max_orb {
        r if r < 1.0 / 3.0 => " Aspekt je těsný, téma působí velmi výrazně.",
        r if r > 2.0 / 3.0 => " Aspekt je volný, téma působí spíše v pozadí.",
        _ => "",
    }
}

fn aspect_title(a: &Aspect) -> String {
    format!("{} – {} – {} (orb {:.1}°)", a.a_name, a.aspect_name.to_lowercase(), a.b_name, a.orb)
}

pub fn natal_aspects(list: &[Aspect]) -> Section {
    aspect_section(list, Kind::Radix)
}

pub fn aspects_of(list: &[Aspect], kind: Kind) -> Section {
    aspect_section(list, kind)
}

fn aspect_section(list: &[Aspect], kind: Kind) -> Section {
    let items = list
        .iter()
        .filter_map(|a| {
            let t = texts::aspect(&format!("{}{}", kind.prefix(), a.a_name), a.b_name, a.aspect_name)?;
            Some(Item { title: aspect_title(a), mark: Mark::aspect(a.a, a.b, false, false), text: format!("{t}{}", exactness(a)) })
        })
        .collect();
    Section { title: "Aspekty".into(), items }
}

/// One line about a moving body touching a natal point; shared by transits and progressions.
fn moving_text(family: &str, mover: usize, asp: usize, natal: usize) -> Option<&'static str> {
    let axis = matches!(OBJECTS[mover].kind, ObjKind::Asc | ObjKind::Mc);
    let family = if family == PROGRESSION_FAST_AXES && !axis { PROGRESSION } else { family };
    texts::aspect(&format!("{family} | {}", OBJECTS[mover].name), OBJECTS[natal].name, ASPECTS[asp].name)
}

pub const TRANSIT: &str = "Tranzit";
pub const PROGRESSION: &str = "Progrese";
/// Daily-progressed axes circle the chart once a year, so their contacts last days and have their own texts.
/// Planets move the same under both methods and read the plain progression texts.
const PROGRESSION_FAST_AXES: &str = "Progrese denní";

pub fn progression_family(s: &Settings) -> &'static str {
    if s.solar_arc_angles { PROGRESSION } else { PROGRESSION_FAST_AXES }
}

pub fn transit_text(h: &Hit, family: &str) -> String {
    moving_text(family, h.mover, h.aspect, h.natal).unwrap_or_default().to_string()
}

pub fn active_moving(list: &[Aspect], title: &str, family: &str) -> Section {
    let items = list
        .iter()
        .filter_map(|a| Some(Item { title: aspect_title(a), text: moving_text(family, a.a, a.aspect_index, a.b)?.to_string(), mark: Mark::aspect(a.a, a.b, true, false) }))
        .collect();
    Section { title: title.into(), items }
}

/// The progressed Moon spends about two and a half years in each sign and natal house, which sets the mood of that stretch.
/// The house needs the natal cusps, so without a birth time only the sign is read.
pub fn progressed_moon(progressed: &Chart, natal: &Chart) -> Section {
    let mut items = Vec::new();
    if let Some(m) = progressed.bodies.iter().find(|b| b.index == MOON) {
        items.extend(marked(format!("Progresivní Měsíc {}", SIGNS_LOC[m.sign]), &format!("{PROGRESSION} | {} | {}", m.name, m.sign_name), Mark { outer: vec![m.index], ..Default::default() }));
        if let Some(cusps) = natal.cusps.as_ref() {
            let h = crate::chart::house_of(m.lon, cusps);
            items.extend(marked(format!("Progresivní Měsíc {} radixu", in_house(h)), &format!("{PROGRESSION} | {} | {h}. dům", m.name), Mark { outer: vec![m.index], house: Some(h), ..Default::default() }));
        }
    }
    Section { title: "Progresivní Měsíc".into(), items }
}

/// Mars to Pluto stay in one sign or natal house for weeks to years, long enough to colour that stretch of life.
/// The faster bodies pass through in days and are left out.
const TRANSIT_PLACE_BODIES: [usize; 6] = [4, 5, 6, 7, 8, 9];

/// Where the transiting Mars to Pluto stand: sign always, natal house only with a known birth time.
pub fn transit_places(transit: &Chart, natal: &Chart) -> Section {
    let mut items = Vec::new();
    for b in transit.bodies.iter().filter(|b| TRANSIT_PLACE_BODIES.contains(&b.index)) {
        items.extend(marked(format!("{} {}", b.name, SIGNS_LOC[b.sign]), &format!("{TRANSIT} | {} | {}", b.name, b.sign_name), Mark { outer: vec![b.index], ..Default::default() }));
        if let Some(cusps) = natal.cusps.as_ref() {
            let h = crate::chart::house_of(b.lon, cusps);
            items.extend(marked(format!("{} {} radixu", b.name, in_house(h)), &format!("{TRANSIT} | {} | {h}. dům", b.name), Mark { outer: vec![b.index], house: Some(h), ..Default::default() }));
        }
    }
    Section { title: "Planety ve znameních a domech".into(), items }
}

/// The Moon of the day for one person: its phase and sign as in the sky reading (the same for everyone)
/// and the natal house it passes through, which needs a known birth time.
pub fn today_moon(transit: &Chart, natal: &Chart) -> Section {
    let mut items = Vec::new();
    let body = |i: usize| transit.bodies.iter().find(|b| b.index == i);
    if let (Some(m), Some(s)) = (body(MOON), body(0)) {
        let angle = crate::chart::norm360(m.lon - s.lon);
        let n = (angle / 45.0) as usize % 8;
        let speed = m.speed - s.speed;
        let speed = if speed > 9.0 { speed } else { MEAN_ELONGATION_SPEED };
        let outer = Mark { outer: vec![m.index], ..Default::default() };
        items.extend(marked(format!("Fáze Měsíce: {} ({})", PHASE_TITLES[n], moon_state(angle, speed)), &format!("Obloha | Fáze | {}", PHASES[n]), Mark { outer: vec![s.index, m.index], ..Default::default() }));
        items.extend(marked(format!("Měsíc {}", SIGNS_LOC[m.sign]), &format!("Obloha | Měsíc | {}", m.sign_name), outer.clone()));
        if let Some(cusps) = natal.cusps.as_ref() {
            let h = crate::chart::house_of(m.lon, cusps);
            items.extend(marked(format!("Měsíc {} radixu", in_house(h)), &format!("{TRANSIT} | {} | {h}. dům", m.name), Mark { house: Some(h), ..outer }));
        }
    }
    Section { title: "Měsíc dnes".into(), items }
}

/// Exact transits of one day, each with its local time already in `title`.
pub fn day_hits(hits: &[(String, Hit)], title: &str) -> Section {
    let items = hits
        .iter()
        .filter_map(|(t, h)| Some(Item { title: t.clone(), text: moving_text(TRANSIT, h.mover, h.aspect, h.natal)?.to_string(), mark: Mark::aspect(h.mover, h.natal, true, false) }))
        .collect();
    Section { title: title.into(), items }
}

/// How the planets of `who` fall into the houses of `host`.
/// `drawn` says the guest is the outer ring of the wheel and the host's houses are the ones drawn.
pub fn overlay(guest: &Chart, host: &Chart, owner: &Name, host_person: &Name, drawn: bool) -> Section {
    let (who, host_name) = (owner.nom(), host_person.nom());
    let items = guest
        .bodies
        .iter()
        .filter(|b| has_house(b))
        .filter_map(|b| {
            let h = crate::chart::house_of(b.lon, host.cusps.as_ref()?);
            let mark = if drawn { Mark { outer: vec![b.index], house: Some(h), ..Default::default() } } else { Mark::body(b.index, None) };
            let t = texts::house(&format!("Synastrie dům | {}", b.name), h)?;
            Some(Item { title: format!("{} ({who}) {}, {h}. dům ({host_name})", b.name, SIGNS_LOC[b.sign]), text: names::fill(t, owner, host_person), mark })
        })
        .collect();
    Section { title: format!("Planety {} v domech {}", owner.gen(), host_person.gen()), items }
}

/// A synastry pair reads the same both ways, so its key keeps the bodies in table order.
fn relation_text(x: &Aspect, a: &Name, b: &Name) -> Option<String> {
    let (first, second, one, other) = if x.a <= x.b { (x.a_name, x.b_name, a, b) } else { (x.b_name, x.a_name, b, a) };
    let t = texts::aspect(&format!("Synastrie | {first}"), second, x.aspect_name)?;
    Some(format!("{}{}", names::fill(t, one, other), exactness(x)))
}

pub fn relation_aspects(list: &[Aspect], a: &Name, b: &Name) -> Section {
    let items = list
        .iter()
        .filter_map(|x| {
            Some(Item {
                title: format!("{} ({}) – {} – {} ({}), orb {:.1}°", x.a_name, a.nom(), x.aspect_name.to_lowercase(), x.b_name, b.nom(), x.orb),
                text: relation_text(x, a, b)?,
                mark: Mark::aspect(x.a, x.b, false, true),
            })
        })
        .collect();
    Section { title: "Aspekty mezi horoskopy".into(), items }
}

const PHASES: [&str; 8] = ["Novoluní", "Dorůstající srpek", "První čtvrť", "Dorůstající Měsíc", "Úplněk", "Couvající Měsíc", "Poslední čtvrť", "Couvající srpek"];
const ELEMENTS: [&str; 4] = ["Oheň", "Země", "Vzduch", "Voda"];
const QUALITIES: [&str; 3] = ["Kardinální", "Pevná", "Proměnlivá"];
/// Modern ruler of each sign, indices into `OBJECTS`.
const SIGN_RULER: [usize; 12] = [4, 3, 2, 1, 0, 2, 3, 9, 5, 6, 7, 8];
const PLANETS: std::ops::Range<usize> = 0..10;
const STRONG: usize = 5;
const WEAK: usize = 1;
const HEMISPHERE_MIN: usize = 7;
const PATTERN_ORB: f64 = 6.0;
const FINE_ORB: f64 = 3.0;

fn item(title: String, key: &str) -> Option<Item> {
    marked(title, key, Mark::default())
}

fn marked(title: String, key: &str, mark: Mark) -> Option<Item> {
    texts::get(key).map(|t| Item { title, text: t.to_string(), mark })
}

fn planets(c: &Chart) -> Vec<&Body> {
    c.bodies.iter().filter(|b| PLANETS.contains(&b.index)).collect()
}

fn balance(c: &Chart, out: &mut Vec<Item>) {
    let list = planets(c);
    let count = |f: &dyn Fn(usize) -> bool| list.iter().filter(|b| f(b.sign)).count();
    for (i, e) in ELEMENTS.iter().enumerate() {
        let n = count(&|s| s % 4 == i);
        if n >= STRONG {
            out.extend(item(format!("Převaha živlu: {e}"), &format!("Živel | {e} | převaha")));
        } else if n <= WEAK {
            out.extend(item(format!("Slabý živel: {e}"), &format!("Živel | {e} | nedostatek")));
        }
    }
    for (i, q) in QUALITIES.iter().enumerate() {
        if count(&|s| s % 3 == i) >= STRONG {
            out.extend(item(format!("Převaha kvality: {q}"), &format!("Kvalita | {q} | převaha")));
        }
    }
}

fn hemispheres(c: &Chart, out: &mut Vec<Item>) {
    let houses: Vec<usize> = planets(c).iter().filter_map(|b| b.house).collect();
    let sides: [(&str, &dyn Fn(usize) -> bool); 4] = [
        ("Východ", &|h| h >= 10 || h <= 3),
        ("Západ", &|h| (4..=9).contains(&h)),
        ("Sever", &|h| h <= 6),
        ("Jih", &|h| h >= 7),
    ];
    for (name, inside) in sides {
        if houses.iter().filter(|&&h| inside(h)).count() >= HEMISPHERE_MIN {
            out.extend(item(format!("Převaha polokoule: {name}"), &format!("Polokoule | {name} | převaha")));
        }
    }
}

fn at(a: &Body, b: &Body, angle: f64, orb: f64) -> bool {
    (crate::chart::min_diff(a.lon, b.lon).abs() - angle).abs() <= orb
}

fn names(list: &[&Body]) -> String {
    list.iter().map(|b| b.name).collect::<Vec<_>>().join(", ")
}

fn triples<'a>(l: &[&'a Body], mut found: impl FnMut(&'a Body, &'a Body, &'a Body)) {
    for (i, a) in l.iter().enumerate() {
        for (j, b) in l.iter().enumerate().skip(i + 1) {
            for c in &l[j + 1..] {
                found(a, b, c);
            }
        }
    }
}

fn patterns(c: &Chart, out: &mut Vec<Item>) {
    let l = planets(c);
    let mut add = |name: &str, members: &[&Body]| {
        let mark = Mark { inner: members.iter().map(|b| b.index).collect(), ..Default::default() };
        out.extend(marked(format!("{name}: {}", names(members)), &format!("Obrazec | {name}"), mark))
    };
    let mut trines = Vec::new();
    triples(&l, |a, b, d| {
        if at(a, b, 120.0, PATTERN_ORB) && at(b, d, 120.0, PATTERN_ORB) && at(a, d, 120.0, PATTERN_ORB) {
            trines.push([a, b, d]);
        }
    });
    for t in &trines {
        add("Velký trigon", t);
    }
    let mut oppositions = Vec::new();
    for (i, a) in l.iter().enumerate() {
        for b in &l[i + 1..] {
            if at(a, b, 180.0, PATTERN_ORB) {
                oppositions.push((*a, *b));
            }
        }
    }
    let mut crossed = false;
    for (i, (a, b)) in oppositions.iter().enumerate() {
        for (d, e) in &oppositions[i + 1..] {
            if at(a, d, 90.0, PATTERN_ORB) && at(b, d, 90.0, PATTERN_ORB) && at(a, e, 90.0, PATTERN_ORB) {
                add("Velký kříž", &[*a, *b, *d, *e]);
                crossed = true;
            }
        }
    }
    if !crossed {
        for (a, b) in &oppositions {
            for d in &l {
                if at(a, d, 90.0, PATTERN_ORB) && at(b, d, 90.0, PATTERN_ORB) {
                    add("T-kvadrát", &[*a, *b, *d]);
                }
            }
        }
    }
    for (i, a) in l.iter().enumerate() {
        for b in &l[i + 1..] {
            if !at(a, b, 60.0, PATTERN_ORB) {
                continue;
            }
            for d in &l {
                if at(a, d, 150.0, FINE_ORB) && at(b, d, 150.0, FINE_ORB) {
                    add("Jod", &[*a, *b, *d]);
                }
            }
        }
    }
    for t in &trines {
        for (a, b) in &oppositions {
            let base = t.iter().any(|x| x.index == a.index) as u8 + t.iter().any(|x| x.index == b.index) as u8;
            if base == 1 {
                add("Drak", &[t[0], t[1], t[2], if t.iter().any(|x| x.index == a.index) { *b } else { *a }]);
            }
        }
    }
    for s in 0..12 {
        let group: Vec<&Body> = l.iter().copied().filter(|b| b.sign == s).collect();
        if group.len() >= 3 {
            add("Seskupení planet", &group);
        }
    }
}

/// The eight astrological phases of 45° in the title. Each starts at its exact point and lasts 45°,
/// so "fáze úplňku" runs from the full moon to about 3,7 days after it.
const PHASE_TITLES: [&str; 8] = [
    "fáze novoluní",
    "fáze dorůstajícího srpku",
    "fáze první čtvrti",
    "fáze dorůstajícího Měsíce",
    "fáze úplňku",
    "fáze couvajícího Měsíce",
    "fáze poslední čtvrti",
    "fáze couvajícího srpku",
];
/// The four points a calendar names, in the genitive after "po" and the instrumental after "před".
const MAIN_PHASES: [(&str, &str); 4] = [("novu", "novem"), ("první čtvrti", "první čtvrtí"), ("úplňku", "úplňkem"), ("poslední čtvrti", "poslední čtvrtí")];
/// Mean daily motion of the Moon away from the Sun, used when the speeds are missing.
const MEAN_ELONGATION_SPEED: f64 = 360.0 / 29.530589;

fn days_text(days: f64) -> String {
    let rounded = (days * 10.0).round() / 10.0;
    if rounded == 1.0 {
        "1 den".into()
    } else if rounded.fract() == 0.0 && (2.0..=4.0).contains(&rounded) {
        format!("{rounded:.0} dny")
    } else if rounded.fract() == 0.0 {
        format!("{rounded:.0} dní")
    } else {
        format!("{} dne", format!("{rounded:.1}").replace('.', ","))
    }
}

/// How the Moon actually looked, as a calendar would say it.
fn moon_state(angle: f64, speed: f64) -> String {
    let lit = ((1.0 - angle.to_radians().cos()) / 2.0 * 100.0).round();
    let quarter = ((angle / 90.0).round() as usize) % 4;
    let off = crate::chart::min_diff(angle, quarter as f64 * 90.0);
    let days = off.abs() / speed;
    let (after, before) = MAIN_PHASES[quarter];
    let when = if days < 0.05 {
        format!("přesně v {after}")
    } else if off > 0.0 {
        format!("{} po {after}", days_text(days))
    } else {
        format!("{} před {before}", days_text(days))
    };
    let trend = if lit >= 100.0 || lit <= 0.0 {
        String::new()
    } else if angle < 180.0 {
        ", dorůstá".into()
    } else {
        ", ubývá".into()
    };
    format!("Měsíc {when}, osvětlený na {lit:.0} %{trend}, {angle:.0}° od Slunce")
}

fn moon_phase(c: &Chart) -> Option<Item> {
    let body = |id: &str| c.bodies.iter().find(|b| b.id == id);
    let (moon, sun) = (body("moon")?, body("sun")?);
    let angle = crate::chart::norm360(moon.lon - sun.lon);
    let n = (angle / 45.0) as usize % 8;
    let speed = moon.speed - sun.speed;
    let speed = if speed > 9.0 { speed } else { MEAN_ELONGATION_SPEED };
    let mark = Mark { inner: vec![sun.index, moon.index], ..Default::default() };
    marked(format!("Fáze Měsíce: {} ({})", PHASE_TITLES[n], moon_state(angle, speed)), &format!("Fáze Měsíce | {}", PHASES[n]), mark)
}

/// The chart as a whole: moon phase, balance of elements, hemispheres and aspect patterns.
pub fn overview(c: &Chart) -> Section {
    let mut items: Vec<Item> = moon_phase(c).into_iter().collect();
    balance(c, &mut items);
    hemispheres(c, &mut items);
    patterns(c, &mut items);
    Section { title: "Celkový obraz".into(), items }
}

/// Where the ruler of each house stands, and which sign opens the house.
pub fn houses(c: &Chart) -> Section {
    let mut items = Vec::new();
    if let Some(cusps) = &c.cusps {
        for h in 1..=12 {
            let sign = (cusps[h - 1] / 30.0) as usize % 12;
            if h != 1 && h != 10 {
                items.extend(marked(format!("{h}. dům ve znamení {}", SIGNS[sign]), &format!("Hrot | {h}. dům | {}", SIGNS[sign]), Mark { house: Some(h), ..Default::default() }));
            }
            if let Some(ruler) = c.bodies.iter().find(|b| b.index == SIGN_RULER[sign]) {
                if let Some(in_house) = ruler.house {
                    items.extend(marked(format!("Vládce {h}. domu ({}) {}", ruler.name, self::in_house(in_house)), &format!("Vládce | {h}. dům | {in_house}. dům"), Mark::body(ruler.index, Some(h))));
                }
            }
        }
    }
    Section { title: "Domy a jejich vládci".into(), items }
}

/// Aspects in the sky reading: only close ones, they are what the days actually feel like.
pub const SKY_ORB: f64 = 3.0;

/// The sky of a moment for everyone: the Moon, the planets in their signs, retrograde planets
/// and the close aspects between them. Texts are the `Obloha` keys; a missing one is left out.
pub fn sky(c: &Chart, asp: &[Aspect]) -> Vec<Section> {
    let body = |i: usize| c.bodies.iter().find(|b| b.index == i);
    let mut moon = Vec::new();
    if let (Some(m), Some(s)) = (body(MOON), body(0)) {
        let angle = crate::chart::norm360(m.lon - s.lon);
        let n = (angle / 45.0) as usize % 8;
        let speed = m.speed - s.speed;
        let speed = if speed > 9.0 { speed } else { MEAN_ELONGATION_SPEED };
        let mark = Mark { inner: vec![s.index, m.index], ..Default::default() };
        moon.extend(marked(format!("Fáze Měsíce: {} ({})", PHASE_TITLES[n], moon_state(angle, speed)), &format!("Obloha | Fáze | {}", PHASES[n]), mark));
        moon.extend(marked(format!("Měsíc {}", SIGNS_LOC[m.sign]), &format!("Obloha | Měsíc | {}", m.sign_name), Mark::body(m.index, None)));
    }
    let planets: Vec<&Body> = c.bodies.iter().filter(|b| PLANETS.contains(&b.index) && b.index != MOON).collect();
    let signs = planets.iter().filter_map(|b| marked(format!("{} {}", b.name, SIGNS_LOC[b.sign]), &format!("Obloha | {} | {}", b.name, b.sign_name), Mark::body(b.index, None))).collect();
    let retro = planets
        .iter()
        .filter(|b| b.retro)
        .filter_map(|b| marked(format!("{} se pohybuje zpětně", b.name), &format!("Obloha | {} | Zpětný pohyb", b.name), Mark::body(b.index, None)))
        .collect();
    let aspects = asp
        .iter()
        .filter(|a| PLANETS.contains(&a.a) && PLANETS.contains(&a.b) && a.aspect_index < MAJOR_ASPECTS && a.orb <= SKY_ORB)
        .filter_map(|a| {
            let (first, second) = if a.a < a.b { (a.a_name, a.b_name) } else { (a.b_name, a.a_name) };
            marked(aspect_title(a), &format!("Obloha | {first} | {second} | {}", a.aspect_name), Mark::aspect(a.a, a.b, false, false))
        })
        .collect();
    [("Měsíc", moon), ("Planety ve znameních", signs), ("Zpětné planety", retro), ("Aspekty na obloze", aspects)]
        .into_iter()
        .filter(|(_, items): &(&str, Vec<Item>)| !items.is_empty())
        .map(|(title, items)| Section { title: title.into(), items })
        .collect()
}
