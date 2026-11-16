//! Every combination the app can show has its own text: there are no composed sentences to fall back on.
//! The rules for what can occur are the same as in data/vyklady/PRAVIDLA.md ("Co nesmí vzniknout").
use astro_core::data::{ASPECTS, OBJECTS, SIGNS};
use astro_core::texts;

const SLOW: [&str; 7] = ["Jupiter", "Saturn", "Uran", "Neptun", "Pluto", "Chiron", "Severní uzel"];

fn names() -> Vec<&'static str> {
    OBJECTS.iter().map(|o| o.name).collect()
}

fn aspects() -> Vec<&'static str> {
    ASPECTS.iter().map(|a| a.name).collect()
}

/// Angles two bodies of one chart can form (Mercury and Venus stay near the Sun, the angles keep near a square).
fn possible(x: &str, y: &str, a: &str) -> bool {
    let pair = |p: &str, q: &str| (x == p && y == q) || (x == q && y == p);
    if pair("Slunce", "Merkur") {
        return matches!(a, "Konjunkce" | "Polosextil");
    }
    if pair("Slunce", "Venuše") {
        return matches!(a, "Konjunkce" | "Polosextil" | "Polokvadrát");
    }
    if pair("Merkur", "Venuše") {
        return matches!(a, "Konjunkce" | "Polosextil" | "Polokvadrát" | "Sextil");
    }
    if pair("Ascendent", "Medium coeli") {
        return matches!(a, "Kvadratura" | "Trigon" | "Sextil");
    }
    true
}

/// How far a progressed body gets from its own birth place in about a hundred years.
fn self_progression(body: &str, a: &str) -> bool {
    match body {
        "Měsíc" => true,
        "Slunce" | "Venuše" | "Ascendent" | "Medium coeli" => matches!(a, "Konjunkce" | "Polosextil" | "Polokvadrát" | "Sextil" | "Kvadratura"),
        "Merkur" => !matches!(a, "Opozice" | "Kvinkunx"),
        "Mars" => matches!(a, "Konjunkce" | "Polosextil" | "Polokvadrát" | "Sextil"),
        b if SLOW.contains(&b) => a == "Konjunkce",
        _ => true,
    }
}

fn required() -> Vec<String> {
    let o = names();
    let asp = aspects();
    let with_house: Vec<&str> = o.iter().copied().filter(|n| *n != "Ascendent" && *n != "Medium coeli").collect();
    let mut k = Vec::new();
    for (pref, signs) in [("", o.clone()), ("Složený | ", o.clone()), ("Solární | ", vec!["Měsíc", "Ascendent", "Medium coeli"]), ("Lunární | ", vec!["Ascendent", "Medium coeli"])] {
        for b in &signs {
            for s in SIGNS {
                k.push(format!("{pref}{b} | {s}"));
            }
        }
        for b in &with_house {
            for h in 1..=12 {
                k.push(format!("{pref}{b} | {h}. dům"));
            }
        }
        for (i, x) in o.iter().enumerate() {
            for y in &o[i + 1..] {
                for a in &asp {
                    if possible(x, y, a) {
                        k.push(format!("{pref}{x} | {y} | {a}"));
                    }
                }
            }
        }
    }
    for (i, x) in o.iter().enumerate() {
        for y in &o[i..] {
            for a in &asp {
                k.push(format!("Synastrie | {x} | {y} | {a}"));
            }
        }
    }
    for b in &with_house {
        for h in 1..=12 {
            k.push(format!("Synastrie dům | {b} | {h}. dům"));
        }
    }
    let transit: Vec<&str> = o.iter().copied().filter(|n| !matches!(*n, "Měsíc" | "Ascendent" | "Medium coeli")).collect();
    let axes = ["Ascendent", "Medium coeli"];
    for (family, movers) in [("Tranzit", transit), ("Progrese", o.clone()), ("Progrese denní", axes.to_vec())] {
        for m in &movers {
            for n in &o {
                for a in &asp {
                    if family == "Progrese" && m == n && !self_progression(m, a) {
                        continue;
                    }
                    k.push(format!("{family} | {m} | {n} | {a}"));
                }
            }
        }
    }
    for s in SIGNS {
        k.push(format!("Progrese | Měsíc | {s}"));
    }
    for h in 1..=12 {
        k.push(format!("Progrese | Měsíc | {h}. dům"));
    }
    for b in ["Mars", "Jupiter", "Saturn", "Uran", "Neptun", "Pluto"] {
        for s in SIGNS {
            k.push(format!("Tranzit | {b} | {s}"));
        }
        for h in 1..=12 {
            k.push(format!("Tranzit | {b} | {h}. dům"));
        }
    }
    // Panel Dnes: the transiting Moon in a natal house and its major aspects to every natal point.
    for h in 1..=12 {
        k.push(format!("Tranzit | Měsíc | {h}. dům"));
    }
    for n in &o {
        for a in &asp[..5] {
            k.push(format!("Tranzit | Měsíc | {n} | {a}"));
        }
    }
    for b in ["Merkur", "Venuše", "Mars", "Jupiter", "Saturn", "Uran", "Neptun", "Pluto", "Chiron"] {
        k.push(format!("{b} | Zpětný pohyb"));
    }
    for e in ["Oheň", "Země", "Vzduch", "Voda"] {
        k.push(format!("Živel | {e} | převaha"));
        k.push(format!("Živel | {e} | nedostatek"));
    }
    for q in ["Kardinální", "Pevná", "Proměnlivá"] {
        k.push(format!("Kvalita | {q} | převaha"));
    }
    for p in ["Východ", "Západ", "Sever", "Jih"] {
        k.push(format!("Polokoule | {p} | převaha"));
    }
    for p in ["Velký trigon", "Velký kříž", "T-kvadrát", "Jod", "Drak", "Seskupení planet"] {
        k.push(format!("Obrazec | {p}"));
    }
    for p in ["Novoluní", "Dorůstající srpek", "První čtvrť", "Dorůstající Měsíc", "Úplněk", "Couvající Měsíc", "Poslední čtvrť", "Couvající srpek"] {
        k.push(format!("Fáze Měsíce | {p}"));
        k.push(format!("Obloha | Fáze | {p}"));
    }
    for h in [2, 3, 4, 5, 6, 7, 8, 9, 11, 12] {
        for s in SIGNS {
            k.push(format!("Hrot | {h}. dům | {s}"));
        }
    }
    for h in 1..=12 {
        for g in 1..=12 {
            k.push(format!("Vládce | {h}. dům | {g}. dům"));
        }
    }
    for s in SIGNS {
        k.push(format!("Obloha | Měsíc | {s}"));
    }
    let sky = &o[..10];
    for b in sky.iter().filter(|b| **b != "Měsíc") {
        for s in SIGNS {
            k.push(format!("Obloha | {b} | {s}"));
        }
        if *b != "Slunce" {
            k.push(format!("Obloha | {b} | Zpětný pohyb"));
        }
    }
    for (i, x) in sky.iter().enumerate() {
        for y in &sky[i + 1..] {
            for a in &asp[..5] {
                if possible(x, y, a) {
                    k.push(format!("Obloha | {x} | {y} | {a}"));
                }
            }
        }
    }
    k
}

#[test]
fn every_shown_combination_has_text() {
    let missing: Vec<String> = required().into_iter().filter(|k| texts::get(k).is_none()).collect();
    assert!(missing.is_empty(), "chybí {} textů, např.:\n{}", missing.len(), missing.iter().take(30).cloned().collect::<Vec<_>>().join("\n"));
}
