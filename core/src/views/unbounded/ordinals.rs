//! 順序数の行 $1+\omega=\omega$・$\omega\cdot2$（文書 42 の ST9）。計算は `ordinals.rs`。
//!
//! **$\omega$ は角速度の文字としてよく使う**ので、順序数と読むのは次が全部そろう行だけ（[`ours`]）:
//! $\omega$ のスライダーも、$\omega$ を決める行も無い・行にあるのが 0 以上の整数と $\omega$ の和・積・べき・比較・$\in$・$\sup$・
//! $\{0,1,2,\dots\}$ だけ・$\omega$ だけの行や $\omega=3$（値を決める行）でない。どう読んだかを行に出し、「ω のスライダーを追加」のボタンも残す
//!
//! 図は、小さい方から順に棒を並べたもの。$\omega$ 個の棒は、終わりへ近づくほど詰めて描く

use super::truth;
use crate::ordinals::Ordinal;
use crate::scene::{Act, Action, Frames, Label, Layer, Part, Role, Scene, Target, Track, BREAK, P3};
use crate::textbook::padic::relations;
use crate::views::set_of_sets::{bare, braced, matching, outside, split};
use crate::views::{Row, Shaped};

const OMEGA: &str = "{omega}";
const READ: &str = "ω は、最小の無限順序数（0, 1, 2, … のすべてより大きい）と読みました";

/// 順序数の行と読んでよいか
pub(crate) fn ours(text: &str, params: &crate::eval::Params, lines: &[&str]) -> bool {
    // ω̄=-ω・|ω|=1 の行のある ω は、複素数の文字（letter_kinds.rs）
    if !text.contains(OMEGA) || params.contains_key("omega") || text.trim() == OMEGA || crate::letter_kinds::is_complex("omega") {
        return false;
    }
    let mut rest = text.replace(OMEGA, "ω");
    for word in ["@supof", "@choicesup(n∈ℕ)", "@choicesup(k∈ℕ)", "@choicesup(m∈ℕ)", "@choicesup(j∈ℕ)", "@choicesup(i∈ℕ)"] {
        if rest.contains(word) {
            // 番号の文字は、sup の中だけ
            let letter = word.strip_prefix("@choicesup(").and_then(|w| w.chars().next());
            rest = rest.replace(word, "");
            if let Some(l) = letter {
                rest = rest.replace(l, "1");
            }
        }
    }
    if let Some(r) = up_to(&rest) {
        rest = r;
    }
    if !rest.chars().all(|c| c.is_ascii_digit() || c.is_whitespace() || "ω+*^()=≠<>≤≥∈∉,…⦃⦄".contains(c)) || rest.contains("ω_") {
        return false;
    }
    let assigned = |l: &str| l.split_once('=').is_some_and(|(h, r)| h.trim() == OMEGA && !r.contains(OMEGA) && !r.contains('…'));
    if lines.iter().any(|l| assigned(l)) {
        return false;
    }
    // ω=3・3=ω は、値を決める行
    let alone = |s: &str| s.trim() == OMEGA;
    // ω≠1 は、ω の範囲（a≠1 と同じ）
    if text.split_once('≠').is_some_and(|(l, r)| [(l, r), (r, l)].iter().any(|(a, b)| alone(a) && b.trim().bytes().all(|c| c.is_ascii_digit()))) {
        return false;
    }
    match text.split_once('=').filter(|(l, _)| !l.ends_with(['<', '>'])) {
        // 1 の 3 乗根 ω^3=1・ω^2+ω+1=0 は、ω の方程式（有限の順序数とは等しくならない）
        Some((l, r)) if [l, r].iter().any(|s| !s.trim().is_empty() && s.trim().bytes().all(|b| b.is_ascii_digit())) => false,
        // {1,2,3,…} などは、ω という名前の集合の定義
        Some((l, r)) if alone(l) => r.contains(OMEGA) || r.contains('…') && bare(r).starts_with("⦃0,1"),
        Some((l, r)) if alone(r) => l.contains(OMEGA) || l.contains('+') || l.contains('*') || l.contains('^') || l.contains('…'),
        _ => true,
    }
}

/// `⦃j∣(j∈ℤ)∧(0<=j<=α)⦄`（`latex.ts` が `\{0,1,…,α\}` から作る）を、条件の文字の無い文 `(α)` に。中の α の位置だけが要る
fn up_to(text: &str) -> Option<String> {
    let at = text.find('⦃')?;
    let end = at + matching(&text[at..])?;
    let inner = &text[at + '⦃'.len_utf8()..end];
    let (v, cond) = inner.split_once('∣')?;
    let top = cond.strip_prefix(&format!("({v}∈ℤ)∧(0<={v}<="))?.strip_suffix(')')?;
    Some(format!("{}({top}){}", &text[..at], &text[end + '⦄'.len_utf8()..]))
}

/// 並べた集合のある順序数の行を、ほかの段（終わりの無い列挙・区間）が読まない文に。[`unwrapped`] で戻す
pub(crate) fn wrapped(text: &str) -> String {
    format!("@ordinal({})", text.trim().replace('⦃', "⟮").replace('⦄', "⟯").replace('…', "‥"))
}

fn unwrapped(text: &str) -> Option<String> {
    let inner = text.trim().strip_prefix("@ordinal(")?.strip_suffix(')')?;
    Some(inner.replace('⟮', "⦃").replace('⟯', "⦄").replace('‥', "…"))
}

fn number(text: &str) -> Option<Ordinal> {
    text.trim().parse::<u64>().ok().map(Ordinal::whole)
}

/// 式の値。`letter` は番号の文字とその値
fn value(text: &str, letter: Option<(&str, u64)>) -> Result<Ordinal, String> {
    let t = bare(text);
    let bad = || format!("順序数の式「{}」を読めません（使えるのは、0 以上の整数と ω の和・積・べきです）", crate::views::set_of_sets::quoted(t));
    if t.is_empty() {
        return Err(bad());
    }
    if let Some(inner) = t.strip_prefix("@supof").map(bare) {
        return supremum(inner);
    }
    if let Some(rest) = t.strip_prefix("@choicesup(") {
        let (head, body) = rest.split_once(')').ok_or_else(bad)?;
        let n = head.split_once('∈').filter(|h| h.1.trim() == "ℕ").ok_or_else(bad)?.0.trim();
        let v: Vec<Ordinal> = (1..=6).map(|k| value(body, Some((n, k)))).collect::<Result<_, _>>()?;
        if v.windows(2).all(|w| w[0] == w[1]) {
            return Ok(v[0].clone());
        }
        return Ordinal::sup(&v).ok_or_else(|| "上限の規則を読めません".to_string());
    }
    if t.starts_with('⦃') {
        return listed(t);
    }
    // 和 → 積 → べき の順に、いちばん外で分ける
    let sums = split(t, |c| c == '+');
    if sums.len() > 1 {
        return sums.iter().try_fold(Ordinal::default(), |a, b| a.add(&value(b, letter)?));
    }
    let mut factors = Vec::new();
    for part in split(t, |c| c == '*') {
        let mut rest = part.trim();
        while !rest.is_empty() {
            // 因数 1 つと、その肩
            let end = if rest.starts_with('(') {
                matching(rest).ok_or_else(bad)? + 1
            } else if rest.starts_with(OMEGA) {
                OMEGA.len()
            } else {
                let digits = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
                if digits > 0 { digits } else { letter.filter(|l| rest.starts_with(l.0)).map(|l| l.0.len()).ok_or_else(bad)? }
            };
            let base = match &rest[..end] {
                OMEGA => Ordinal::omega(),
                // 組 (3,4) は、括弧を外しても同じ文のまま
                b if b.starts_with('(') && bare(b) != b => value(b, letter)?,
                b => match letter.filter(|l| l.0 == b) {
                    Some((_, k)) => Ordinal::whole(k),
                    None => number(b).ok_or_else(bad)?,
                },
            };
            rest = rest[end..].trim_start();
            let power = match rest.strip_prefix('^') {
                Some(r) => {
                    let r = r.trim_start();
                    let e = if r.starts_with('(') { matching(r).ok_or_else(bad)? + 1 } else { r.chars().next().map_or(0, char::len_utf8) };
                    let p = value(&r[..e], letter)?;
                    rest = r[e..].trim_start();
                    base.pow(&p)?
                }
                None => base,
            };
            factors.push(power);
        }
    }
    let mut factors = factors.into_iter();
    let first = factors.next().ok_or_else(bad)?;
    factors.try_fold(first, |a, b| a.mul(&b))
}

/// 集合 `⦃0,1,2,…⦄`・`⦃0,1,2,…,ω,ω+1,…⦄` が、順序数（自分より小さい順序数の全部）なら、その順序数
fn listed(text: &str) -> Result<Ordinal, String> {
    let why = || "順序数は、自分より小さい順序数全体の集合です。{0, 1, 2, …} のように、0 から順に並べてください".to_string();
    let inner = braced(text).ok_or_else(why)?;
    if let Some((v, cond)) = inner.split_once('∣') {
        let top = cond.strip_prefix(&format!("({v}∈ℤ)∧(0<={v}<=")).and_then(|c| c.strip_suffix(')')).ok_or_else(why)?;
        return value(top, None)?.add(&Ordinal::whole(1));
    }
    let items = split(inner, |c| c == ',');
    let mut next = Ordinal::default();
    // 続けて書いた数
    let mut run = 0;
    for (k, item) in items.iter().enumerate() {
        if *item == "…" {
            if run < 2 {
                return Err(why());
            }
            next = next.add(&Ordinal::omega())?;
            run = 0;
            continue;
        }
        let v = value(item, None)?;
        // … の先が有限の数（{0,1,2,…,9}）なら、有限集合
        if k > 0 && items[k - 1] == "…" && v < next {
            return Err(why());
        }
        if v != next {
            return Err(why());
        }
        next = next.add(&Ordinal::whole(1))?;
        run += 1;
    }
    Ok(next)
}

/// $\sup\{\dots\}$
fn supremum(text: &str) -> Result<Ordinal, String> {
    let inner = braced(text).ok_or("sup の中は、{ω, ω+1, ω+2, …} のように並べてください")?;
    let items = split(inner, |c| c == ',');
    if let [head @ .., "…"] = items.as_slice() {
        let v: Vec<Ordinal> = head.iter().map(|i| value(i, None)).collect::<Result<_, _>>()?;
        return Ordinal::sup(&v).ok_or_else(|| "… の規則が読めません。大きくなる順に、3 つ以上並べてください".to_string());
    }
    items.iter().map(|i| value(i, None)).try_fold(Ordinal::default(), |a, b| b.map(|b| a.max(b)))
}

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let own = unwrapped(row.source);
    if own.is_none() && !ours(row.source, row.params, &crate::expand::current_defs().views.lines()) {
        return Ok(Shaped::No);
    }
    let text = own.as_deref().unwrap_or(row.source);
    let (sides, signs): (Vec<String>, Vec<char>) = match outside(text, |c| "∈∉".contains(c))[..] {
        [] => match relations(text) {
            Some((s, r)) => (s, r.iter().map(|r| match *r {
                "<=" => '≤',
                ">=" => '≥',
                r => r.chars().next().unwrap_or('='),
            }).collect()),
            None => (vec![text.to_string()], Vec::new()),
        },
        [(k, c)] => (vec![text[..k].into(), text[k + c.len_utf8()..].into()], vec![c]),
        _ => return Ok(Shaped::No),
    };
    let values: Vec<Ordinal> = sides.iter().map(|s| value(s, None)).collect::<Result<_, _>>()?;
    let mut s = if signs.is_empty() {
        let v = &values[0];
        let kind = if v.is_zero() { "0" } else if v.is_limit() { "極限順序数" } else { "後続順序数" };
        let mut s = Scene::new(format!("順序数 {}（{kind}）", v.text()));
        s.note(format!("整列した点の並びとして、{} の形です", v.text()));
        s
    } else {
        let holds = signs.iter().enumerate().all(|(k, c)| {
            let (a, b) = (&values[k], &values[k + 1]);
            match c {
                '=' => a == b,
                '≠' => a != b,
                // 順序数 a ∈ b は a < b
                '<' | '∈' => a < b,
                '∉' | '≥' => a >= b,
                '>' => a > b,
                _ => a <= b,
            }
        });
        let list: Vec<String> = values.iter().enumerate().map(|(k, v)| if values.len() == 2 { format!("{}は {}", ["左", "右"][k], v.text()) } else { v.text() }).collect();
        let mut s = truth(holds, &format!("標準形: {}", list.join("、")));
        if values[0] == values[values.len() - 1] && sides[0].contains('+') && values[0].is_limit() {
            s.note("左から有限個を足しても、番号を付け直せば同じ並び。右に足すと、最後に点が増えます");
        }
        s
    };
    s.note(READ);
    s.actions.push(Action { label: "ω のスライダーを追加（数の文字として使う）".into(), what: Act::AddRows(vec!["\\omega=1".into()]) });
    if row.draw {
        picture(row, &mut s, &sides, &values);
    }
    Ok(Shaped::Scene(s))
}

/// 棒 1 本: 横の位置・高さ・色の番号
struct Stick {
    x: f64,
    h: f64,
    tone: u8,
}

/// `a` を、横 `[x0, x1]` に並べた棒（`most` 本くらいまで）
fn sticks(a: &Ordinal, x0: f64, x1: f64, h: f64, tone: u8, most: usize, out: &mut Vec<Stick>) -> bool {
    // 項ごとのかたまり: 有限個は 1 本ずつ、ω^e は e 段の入れ子
    let mut blocks: Vec<Option<Ordinal>> = Vec::new();
    for (e, c) in a.terms() {
        for _ in 0..(*c).min(40) {
            blocks.push((!e.is_zero()).then(|| e.clone()));
        }
    }
    let weight = |b: &Option<Ordinal>| if b.is_some() { 6.0 } else { 1.0 };
    let total: f64 = blocks.iter().map(weight).sum();
    let mut x = x0;
    let mut whole = true;
    for b in &blocks {
        let w = (x1 - x0) * weight(b) / total;
        match b {
            None => out.push(Stick { x, h, tone }),
            Some(e) => whole &= tower(e, x, x + w, h, tone, most, out),
        }
        x += w;
    }
    whole
}

/// $\omega^e$ の棒: $\omega^{e-1}$ を、だんだん狭く並べる
fn tower(e: &Ordinal, x0: f64, x1: f64, h: f64, tone: u8, most: usize, out: &mut Vec<Stick>) -> bool {
    let Some(k) = e.finite().filter(|k| *k <= 3) else {
        return false;
    };
    let ratio: f64 = if k == 1 { 0.84 } else { 0.72 };
    let mut x = x0;
    let mut whole = true;
    for j in 0..(if k == 1 { 26 } else { 9 }) {
        let next = x1 - (x1 - x0) * ratio.powi(j + 1);
        let tall = h * (0.35 + 0.65 * ratio.powi(j));
        if k == 1 {
            out.push(Stick { x, h: tall, tone });
        } else if out.len() < most {
            whole &= tower(&Ordinal::whole(k - 1), x, next, tall, tone, most, out);
        }
        x = next;
    }
    whole
}

fn picture(row: &Row, s: &mut Scene, sides: &[String], values: &[Ordinal]) {
    const WIDE: f64 = 9.0;
    let put = |x: f64, y: f64| -> P3 { if row.flat { row.place(&[x, y, 0.0]) } else { row.place(&[x, 0.0, y]) } };
    let px = crate::views::numbers::pixel(row);
    let gap = 2.4;
    let mut all: Vec<Vec<Stick>> = Vec::new();
    for (k, side) in sides.iter().enumerate() {
        let mut v = Vec::new();
        let t = bare(side);
        // 和は、足す順に色を変えて並べる（1 + ω の 1 を見せる）
        let parts: Vec<Ordinal> = if t.starts_with(['@', '⦃']) { Vec::new() } else { split(t, |c| c == '+').iter().filter_map(|p| value(p, None).ok()).filter(|p| !p.is_zero()).collect() };
        let whole = if parts.len() > 1 {
            let weight = |a: &Ordinal| a.finite().map_or(6.0, |n| n.min(12) as f64);
            let total: f64 = parts.iter().map(weight).sum();
            let mut x = -WIDE / 2.0;
            let mut whole = true;
            for (j, p) in parts.iter().enumerate() {
                let w = WIDE * weight(p) / total;
                whole &= sticks(p, x, x + w, 1.0, j as u8 % 5 + 1, 700, &mut v);
                x += w;
            }
            whole
        } else {
            sticks(&values[k], -WIDE / 2.0, WIDE / 2.0, 1.0, 1, 700, &mut v)
        };
        if !whole {
            s.note("図に描けるのは ω⁴ より小さい順序数までです");
            return;
        }
        all.push(v);
    }
    let rows = all.len() as f64;
    let mut tracks = Vec::new();
    let longest = all.iter().map(Vec::len).max().unwrap_or(0).min(60);
    for (k, v) in all.iter().enumerate() {
        let y = ((rows - 1.0) / 2.0 - k as f64) * gap;
        for tone in 1..=5u8 {
            let walk: Vec<P3> = v.iter().filter(|s| s.tone == tone).flat_map(|s| [put(s.x, y - 0.5 * s.h), put(s.x, y + 0.5 * s.h), BREAK]).collect();
            if walk.is_empty() {
                continue;
            }
            let layer = s.line(Layer::new(Role::Main, &walk).tone(tone));
            // 前の色の棒の数だけ遅れて出る
            let before = v.iter().take_while(|s| s.tone != tone).count();
            let own = walk.len() / 3;
            let data = (0..=longest).flat_map(|n| [0.0, if n == longest { walk.len() as f64 } else { 3.0 * n.saturating_sub(before).min(own) as f64 }]).collect();
            tracks.push(Track { target: Target::Lines(layer), part: Part::Shown, data });
        }
        // 0・1・2 の番号を、初めの棒の下に
        for (n, stick) in v.iter().take(4).enumerate() {
            let near = v.get(n + 1).is_some_and(|b| b.x - stick.x < 16.0 * px);
            if !near {
                s.labels.push(Label { at: put(stick.x - 4.0 * px, y - 0.5 * stick.h - 20.0 * px), text: n.to_string(), role: Role::Aux });
            }
        }
        let name = crate::views::set_of_sets::quoted(sides[k].trim()).replace("omega", "ω").replace(['{', '}'], "").replace('*', "·");
        let name = if sides[k].contains(['@', '⦃', '^']) { values[k].text() } else { name.split_whitespace().collect::<String>().replace('+', " + ") };
        s.labels.push(Label { at: put(WIDE / 2.0 + 14.0 * px, y - 6.0 * px), text: name, role: Role::Main });
    }
    if longest > 1 {
        let texts = (0..=longest).map(|n| if n == longest { "全部（… の先も）".into() } else { format!("小さい方から {n} 個") }).collect();
        s.frames = Some(Frames { name: "個数".into(), times: (0..=longest).map(|n| n as f64).collect(), at: longest, tracks, texts });
    }
    s.note("棒 1 本が順序数 1 つ。ω 個の棒は、終わりへ詰めて途中まで描いています（本当は限りなく続きます）");
}
