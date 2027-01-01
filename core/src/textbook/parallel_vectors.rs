//! 決めていない 2 つのベクトルの平行・垂直の文: $\vec a\parallel\vec b\Leftrightarrow\exists k\ \vec b=k\vec a$。
//!
//! $\vec a$ と $\vec b$ の平行・垂直・$\vec b=k\vec a$ となる k の有無は、大きさの比 $r=|\vec b|/|\vec a|$ と、なす角 $\varphi$ が
//! $0^\circ$・鋭角・$90^\circ$・鈍角・$180^\circ$ のどれかだけで決まる。文に出てくる形が下の表のものだけなら、その場合の全部を調べた答えは証明になる。
//! $\vec b=2\vec a+\vec c$ のような、表に無い形のある文は読まない。
//!
//! | 形 | 成り立つとき |
//! |---|---|
//! | $\vec a\parallel\vec b$・$\vec a\times\vec b=\vec0$・$\lvert\vec a\cdot\vec b\rvert=\lvert\vec a\rvert\lvert\vec b\rvert$・$\exists k\ \vec b=k\vec a$ | $0^\circ$・$180^\circ$ |
//! | $\exists k>0\ \vec b=k\vec a$・$\vec a\cdot\vec b=\lvert\vec a\rvert\lvert\vec b\rvert$ | $0^\circ$ |
//! | $\exists k<0\ \vec b=k\vec a$・$\vec a\cdot\vec b=-\lvert\vec a\rvert\lvert\vec b\rvert$ | $180^\circ$ |
//! | $\vec a\cdot\vec b=0$・$>0$・$<0$ | $90^\circ$・$0^\circ$ か鋭角・鈍角か $180^\circ$ |
//! | $\vec b=c\vec a$（c は数）・$\exists k\in\mathbb Z\ \vec b=k\vec a$ | 向きと、比 r |
//!
//! 平行は、$\vec0$ でないベクトルどうしの関係と読む（$\vec a=\vec0$ のある文は読まない）

use super::chance::poly::{read as fraction, Frac, Poly};
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::views::set_of_sets::{bare, matching, outside, split};

/// 2 つのベクトルの位置: なす角の種類（0〜4 = 0°・鋭角・90°・鈍角・180°）と、大きさの比
#[derive(Clone, Copy, Debug)]
struct Place {
    way: u8,
    ratio: f64,
}

const WAYS: [&str; 5] = ["0°", "60°", "90°", "120°", "180°"];

/// 文の中の形。`swap` は a・b を入れ替えて書いたもの
#[derive(Clone, Debug)]
enum Atom {
    /// なす角の種類の集まり
    Ways([bool; 5]),
    /// $\vec b=c\vec a$
    Times(f64),
    /// $\exists k\in\mathbb Z$ のときの $\vec b=k\vec a$（`swap` なら $\vec a=k\vec b$）
    Whole { swap: bool },
}

#[derive(Clone, Debug)]
enum Said {
    Atom(Atom),
    Not(Box<Said>),
    And(Vec<Said>),
    Or(Vec<Said>),
    Implies(Box<Said>, Box<Said>),
    Iff(Box<Said>, Box<Said>),
}

fn tight(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

struct Names {
    a: String,
    b: String,
}

impl Names {
    fn which(&self, t: &str) -> Option<bool> {
        let t = tight(bare(t));
        if t == self.a { Some(false) } else if t == self.b { Some(true) } else { None }
    }

    /// 2 つのベクトルの、どちらの順の組か
    fn both(&self, x: &str, y: &str) -> Option<bool> {
        match (self.which(x)?, self.which(y)?) {
            (false, true) => Some(false),
            (true, false) => Some(true),
            _ => None,
        }
    }

    /// `c{vec_a}` の c とベクトル
    fn scaled(&self, t: &str) -> Option<(String, bool)> {
        let t = tight(bare(t));
        let (v, c) = [(&self.a, false), (&self.b, true)].into_iter().find_map(|(n, which)| t.strip_suffix(n.as_str()).map(|c| (which, c.trim_end_matches('*').to_string())))?;
        Some((c, v))
    }

    fn exists(&self, t: &str) -> Option<Atom> {
        let rest = t.trim().strip_prefix("@exists")?;
        let end = matching(rest)?;
        let (head, body) = (tight(&rest[1..end]), bare(&rest[end + 1..]));
        let (k, range) = head.split_once('∈').map_or((head.as_str(), ""), |(k, r)| (k, r));
        let k = k.trim_matches(['{', '}']);
        let sides = split(body, |c| c == '=');
        let [x, y] = sides.as_slice() else { return None };
        // y = k x
        let (from, to) = [(x, y), (y, x)].into_iter().find_map(|(v, m)| {
            let (c, of) = self.scaled(m)?;
            let v = self.which(v)?;
            (bare(&c).trim_matches(['{', '}']) == k && of != v).then_some((of, v))
        })?;
        let _ = to;
        Some(match range {
            "" | "ℝ" | "ℝ∖⦃0⦄" => Atom::Ways([true, false, false, false, true]),
            "(0,∞)" => Atom::Ways([true, false, false, false, false]),
            "(-∞,0)" => Atom::Ways([false, false, false, false, true]),
            "ℤ" => Atom::Whole { swap: from },
            _ => return None,
        })
    }

    fn atom(&self, t: &str) -> Option<Atom> {
        let t = bare(t);
        if t.starts_with("@exists") {
            return self.exists(t);
        }
        for (sign, ways) in [('∥', [true, false, false, false, true]), ('∦', [false, true, true, true, false]), ('⟂', [false, false, true, false, false])] {
            if let Some((x, y)) = t.split_once(sign) {
                self.both(x, y)?;
                return Some(Atom::Ways(ways));
            }
        }
        let signs = outside(t, |c| matches!(c, '=' | '≠' | '<' | '>' | '≤' | '≥'));
        let [(at, sign)] = signs.as_slice() else { return None };
        let (l, r) = (t[..*at].trim(), t[at + sign.len_utf8()..].trim());
        if r.starts_with('=') {
            return None;
        }
        let dot = |t: &str| bare(t).split_once('*').is_some_and(|(x, y)| self.both(x, y).is_some());
        let cross = |t: &str| bare(t).split_once('×').is_some_and(|(x, y)| self.both(x, y).is_some());
        let zero = |t: &str| matches!(tight(bare(t)).as_str(), "0" | "{vec_0}");
        // |a||b| か、その −1 倍
        let sizes = |t: &str| -> Option<f64> {
            let t = tight(bare(t)).replace("@norm(", "abs(").replace('*', "");
            let (t, c) = t.strip_prefix('-').map_or((t.as_str(), 1.0), |t| (t, -1.0));
            [format!("abs({0})abs({1})", self.a, self.b), format!("abs({1})abs({0})", self.a, self.b)].iter().any(|s| s == t).then_some(c)
        };
        let size_of_dot = |t: &str| bare(t).trim().strip_prefix("abs(").and_then(|t| t.strip_suffix(')')).is_some_and(dot);
        let straight = [true, false, false, false, true];
        match sign {
            '=' => {
                for (x, y) in [(l, r), (r, l)] {
                    if cross(x) && zero(y) || size_of_dot(x) && sizes(y) == Some(1.0) {
                        return Some(Atom::Ways(straight));
                    }
                    if dot(x) && zero(y) {
                        return Some(Atom::Ways([false, false, true, false, false]));
                    }
                    if let (true, Some(c)) = (dot(x), sizes(y)) {
                        return Some(Atom::Ways(if c > 0.0 { [true, false, false, false, false] } else { [false, false, false, false, true] }));
                    }
                }
                // b = c a
                let (v, m) = [(l, r), (r, l)].into_iter().find(|(v, _)| self.which(v).is_some())?;
                let (c, of) = self.scaled(m)?;
                if Some(of) == self.which(v) {
                    return None;
                }
                let c = match c.as_str() {
                    "" => 1.0,
                    "-" => -1.0,
                    c => fraction(&crate::parser::parse(c).ok()?, &|_| None::<Frac>)?.eval(&|_| None)?.to_f64().value(),
                };
                // a = c b は b = a/c
                let c = if of { 1.0 / c } else { c };
                c.is_finite().then_some(Atom::Times(c)).filter(|_| c != 0.0)
            }
            '>' | '<' if dot(l) && zero(r) || dot(r) && zero(l) => {
                let positive = (*sign == '>') == dot(l);
                Some(Atom::Ways(if positive { [true, true, false, false, false] } else { [false, false, false, true, true] }))
            }
            _ => None,
        }
    }

    fn said(&self, t: &str) -> Option<Said> {
        let t = bare(t);
        let pair = |k: usize, c: char| Some((Box::new(self.said(&t[..k])?), Box::new(self.said(&t[k + c.len_utf8()..])?)));
        // ∃ は、行の終わりまで掛かる
        let open = |sign: char| {
            outside(t, |c| c == sign).into_iter().filter(|x| {
                // $\exists k\ \vec b=k\vec a\Rightarrow\dots$ の右に k が無ければ、左だけの ∃
                let Some(at) = t[..x.0].find("@exists") else { return true };
                let k: String = t[at + 8..].chars().take_while(|c| !matches!(c, ')' | '∈')).filter(|c| !matches!(c, '{' | '}' | ' ')).collect();
                !t[x.0..].contains("@exists") && !crate::generic::uses(&t[x.0 + x.1.len_utf8()..].replace(['∥', '⟂', '∦'], "*"), &k)
            }).collect::<Vec<_>>()
        };
        for sign in ['⇔', '⇒'] {
            match open(sign).as_slice() {
                [] => {}
                [(k, c)] => {
                    let (a, b) = pair(*k, *c)?;
                    return Some(if sign == '⇔' { Said::Iff(a, b) } else { Said::Implies(a, b) });
                }
                _ => return None,
            }
        }
        for sign in ['∨', '∧'] {
            if let Some((k, c)) = open(sign).first().copied() {
                let v = vec![self.said(&t[..k])?, self.said(&t[k + c.len_utf8()..])?];
                return Some(if sign == '∨' { Said::Or(v) } else { Said::And(v) });
            }
        }
        if let Some(rest) = t.strip_prefix('¬') {
            return Some(Said::Not(Box::new(self.said(rest)?)));
        }
        // 式の ≠ は否定
        if let ([(k, _)], false) = (outside(t, |c| c == '≠').as_slice(), t.starts_with("@exists")) {
            return Some(Said::Not(Box::new(Said::Atom(self.atom(&format!("{}={}", &t[..*k], &t[k + '≠'.len_utf8()..]))?))));
        }
        self.atom(t).map(Said::Atom)
    }
}

fn truth(s: &Said, p: Place) -> bool {
    match s {
        Said::Atom(Atom::Ways(w)) => w[usize::from(p.way)],
        Said::Atom(Atom::Times(c)) => p.way == if *c > 0.0 { 0 } else { 4 } && (p.ratio - c.abs()).abs() < 1e-12,
        Said::Atom(Atom::Whole { swap }) => {
            let r = if *swap { 1.0 / p.ratio } else { p.ratio };
            matches!(p.way, 0 | 4) && (r - r.round()).abs() < 1e-12
        }
        Said::Not(a) => !truth(a, p),
        Said::And(v) => v.iter().all(|s| truth(s, p)),
        Said::Or(v) => v.iter().any(|s| truth(s, p)),
        Said::Implies(a, b) => !truth(a, p) || truth(b, p),
        Said::Iff(a, b) => truth(a, p) == truth(b, p),
    }
}

/// 文に出てくる数の倍率
fn ratios(s: &Said, out: &mut Vec<f64>) {
    match s {
        Said::Atom(Atom::Times(c)) => out.push(c.abs()),
        Said::Atom(_) => {}
        Said::Not(a) => ratios(a, out),
        Said::And(v) | Said::Or(v) => v.iter().for_each(|s| ratios(s, out)),
        Said::Implies(a, b) | Said::Iff(a, b) => {
            ratios(a, out);
            ratios(b, out);
        }
    }
}

/// 行の中のベクトルの名前（出てくる順）
fn vectors(t: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (k, _) in t.match_indices("{vec_") {
        let Some(end) = t[k..].find('}') else { continue };
        let name = t[k..k + end + 1].to_string();
        if name != "{vec_0}" && !out.contains(&name) {
            out.push(name);
        }
    }
    out
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let own = line.trim();
    if !own.contains("{vec_") || !(own.contains(['∥', '∦', '⟂']) || own.contains("@exists") || sheet.lines.iter().any(|l| l.contains('∥'))) {
        return Ok(None);
    }
    Ok(told(own, sheet, notes).or_else(|| chained(own, sheet, notes)))
}

/// 成分が文字の組のベクトルの文（[`lettered`]）を、答えに替える。$a_1$ を「ベクトル a の成分」と書き直す段より先に呼ぶ
pub(crate) fn open(src: &str, rows: &mut [String], params: &crate::eval::Params) {
    if crate::implicit_maps::fragment() || !rows.iter().any(|r| r.contains("{vec_") && r.contains(['∥', '⟂', '*']) && r.contains(['⇔', '⇒'])) {
        return;
    }
    let lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
    for row in rows.iter_mut() {
        let own = row.trim().to_string();
        let sheet = Sheet::new(params, &lines, std::slice::from_ref(&own));
        let mut notes = Vec::new();
        if let Some(answer) = lettered(&own, &sheet, &mut notes) {
            crate::derivatives::told_with(&answer, notes, Vec::new());
            *row = answer;
        }
    }
}

/// 成分が文字の $\vec a=(a_1,a_2),\ \vec b=(b_1,b_2)$ の下の $\vec a\parallel\vec b\Leftrightarrow a_1b_2-a_2b_1=0$（垂直は内積 0）。
/// 両側の式が 0 でない定数倍なら真。違えば、片方だけが 0 になる整数の成分を探す
fn lettered(own: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let (l, r) = own.split_once('⇔').or_else(|| own.split_once('⇒'))?;
    let both = own.contains('⇔');
    let parts = |n: &str| -> Option<Vec<String>> {
        let line = sheet.lines.iter().find(|l| l.split_once('=').is_some_and(|(x, _)| x.trim() == n))?;
        let t = line.split_once('=')?.1.trim();
        (t.starts_with('(') && matching(t) == Some(t.len() - 1)).then(|| split(&t[1..t.len() - 1], |c| c == ',').iter().map(|c| c.trim().to_string()).collect())
    };
    // 番号の付いた文字 a_1 は、使っていない 1 文字に
    let whole = format!("{own} {}", sheet.lines.join(" "));
    let pool: Vec<char> = ('a'..='z').filter(|c| !matches!(c, 'e' | 'i') && !whole.contains(*c)).collect();
    let mut numbered: Vec<String> = Vec::new();
    let b: Vec<char> = whole.chars().collect();
    for w in b.windows(3).filter(|w| w[0].is_ascii_lowercase() && w[1] == '_' && w[2].is_ascii_digit()) {
        let n: String = w.iter().collect();
        if !numbered.contains(&n) {
            numbered.push(n);
        }
    }
    if numbered.len() > pool.len() {
        return None;
    }
    let plain = |t: &str| numbered.iter().zip(&pool).fold(t.to_string(), |t, (n, c)| t.replace(n.as_str(), &format!(" {c} ")));
    let poly = |t: &str| -> Option<Poly> {
        let t = plain(t);
        let t = t.as_str();
        let f = fraction(&crate::parser::parse(t).ok()?, &|n| Some(Frac::of(Poly::var(n))))?;
        f.1.letters().is_empty().then_some(f.0)
    };
    // 0 と比べる式
    let side = |t: &str| -> Option<Poly> {
        let t = bare(t);
        // 垂直は、画面から a*b=0 で届く
        let dot = t.strip_suffix("=0").map(str::trim).filter(|t| t.matches("{vec_").count() == 2 && t.contains('*')).map(|t| t.replace('*', "⟂"));
        let t = dot.as_deref().unwrap_or(t);
        for sign in ['∥', '⟂'] {
            if let Some((a, b)) = t.split_once(sign) {
                let (a, b) = (parts(&tight(a))?, parts(&tight(b))?);
                let text = match (sign, a.len(), b.len()) {
                    ('∥', 2, 2) => format!("({})*({})-({})*({})", a[0], b[1], a[1], b[0]),
                    ('⟂', n, m) if n == m => a.iter().zip(&b).map(|(x, y)| format!("({x})*({y})")).collect::<Vec<_>>().join("+"),
                    _ => return None,
                };
                return poly(&text);
            }
        }
        let (a, b) = t.split_once('=').filter(|(a, b)| !a.contains("{vec_") && !b.contains("{vec_"))?;
        poly(&format!("({a})-({b})"))
    };
    let (p, q) = (side(l)?, side(r)?);
    let mut letters = p.letters();
    letters.extend(q.letters());
    letters.sort();
    letters.dedup();
    if letters.is_empty() || letters.len() > 6 || letters.iter().any(|n| sheet.params.contains_key(n)) || p.0.is_empty() || q.0.is_empty() {
        return None;
    }
    let (c, d) = (p.0.values().next()?.clone(), q.0.values().next()?.clone());
    notes.push("上の行の成分で計算しました（平行は a₁b₂ − a₂b₁ = 0、垂直は内積 0）".into());
    let kind = if p.scale(&(d / c)).sub(&q).0.is_empty() {
        "成り立つ（真）。成分の文字がどの値でも（両側の式は、0 でない数の倍です）".to_string()
    } else {
        // 1 つのベクトルも 0 にならないように、0 でない成分から
        const TRIED: [i64; 5] = [1, 2, -1, 3, -2];
        let at = (0..TRIED.len().pow(letters.len() as u32)).find_map(|k| {
            let at = |n: &str| letters.iter().position(|m| m == n).map(|j| TRIED[k / TRIED.len().pow(j as u32) % TRIED.len()]);
            let zero = |p: &Poly| p.eval(&|n| at(n).map(crate::exact::num::Rat::from)).map(|v| v == crate::exact::num::Rat::ZERO);
            let (x, y) = (zero(&p)?, zero(&q)?);
            (x && !y || both && y && !x).then(|| letters.iter().map(|n| format!("{} = {}", numbered.iter().zip(&pool).find(|(_, c)| c.to_string() == *n).map_or_else(|| crate::views::choice::greek(n).to_string(), |(m, _)| m.clone()), at(n).unwrap_or(0))).collect::<Vec<_>>().join("、"))
        })?;
        format!("成り立たない（偽）。反例: {at}")
    };
    Some(answer(Answer { kind, latex: String::new() }))
}

/// 3 つ以上のベクトルの、平行・垂直だけの文: $\vec a\parallel\vec b,\ \vec b\parallel\vec c$ の下の $\vec a\parallel\vec c$。
/// 平行は同値関係で、垂直は平行なもので取り替えてよい。そこから出なければ、空間の向きを入れて反例を探す
fn chained(own: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    type Link = (String, String, bool);
    let link = |t: &str| -> Option<Link> {
        let t = tight(bare(t)).replace("*", "⟂");
        let t = t.strip_suffix("=0").map_or_else(|| if t.contains('⟂') && !own.contains('⟂') { String::new() } else { t.clone() }, String::from);
        let (a, b, straight) = ['∥', '⟂'].into_iter().find_map(|s| t.split_once(s).map(|(a, b)| (a.to_string(), b.to_string(), s == '∥')))?;
        let one = |t: &String| vectors(t).len() == 1 && vectors(t)[0] == *t;
        (one(&a) && one(&b) && a != b).then_some((a, b, straight))
    };
    let end = sheet.lines.iter().position(|l| l.trim() == own).unwrap_or(sheet.lines.len());
    let (before, goal) = own.split_once('⇒').map_or((None, own), |(a, b)| (Some(a), b));
    let goal = link(goal)?;
    let mut given: Vec<Link> = Vec::new();
    for l in sheet.lines[..end].iter().map(|l| l.trim()).chain(before).filter(|l| l.contains("{vec_")) {
        for part in split(l, |c| matches!(c, ',' | '∧')) {
            if !tight(part).ends_with("≠0") {
                given.push(link(part)?);
            }
        }
    }
    let mut all: Vec<String> = given.iter().chain([&goal]).flat_map(|l| [l.0.clone(), l.1.clone()]).collect();
    all.sort();
    all.dedup();
    if given.is_empty() || all.len() < 3 || all.len() > 5 {
        return None;
    }
    let at = |n: &String| all.iter().position(|x| x == n).unwrap_or(0);
    // 平行な組
    let mut class: Vec<usize> = (0..all.len()).collect();
    for (a, b, _) in given.iter().filter(|l| l.2) {
        let (x, y) = (class[at(a)], class[at(b)]);
        class.iter_mut().filter(|c| **c == x).for_each(|c| *c = y);
    }
    let (x, y) = (class[at(&goal.0)], class[at(&goal.1)]);
    let holds = if goal.2 { x == y } else { given.iter().any(|(a, b, s)| !s && [(a, b), (b, a)].iter().any(|(a, b)| class[at(a)] == x && class[at(b)] == y)) };
    let show = |n: &String| n.trim_start_matches("{vec_").trim_end_matches('}').to_string();
    let names: Vec<String> = all.iter().map(show).collect();
    let kind = if holds {
        format!("成り立つ（真）。零ベクトルでないどの {} でも（平行なベクトルを同じ向きにまとめて確かめました）", names.join("、"))
    } else {
        const TRIED: [[i32; 3]; 5] = [[1, 0, 0], [0, 1, 0], [0, 0, 1], [1, 1, 0], [1, 1, 1]];
        let fits = |l: &Link, v: &[[i32; 3]]| {
            let (a, b) = (v[at(&l.0)], v[at(&l.1)]);
            if l.2 { (0..3).all(|k| a[k] * b[(k + 1) % 3] == a[(k + 1) % 3] * b[k]) } else { (0..3).map(|k| a[k] * b[k]).sum::<i32>() == 0 }
        };
        let hit = |flat: bool| (0..TRIED.len().pow(all.len() as u32)).map(|k| (0..all.len()).map(|j| TRIED[k / TRIED.len().pow(j as u32) % TRIED.len()]).collect::<Vec<_>>()).find(|v| (!flat || v.iter().all(|a| a[2] == 0)) && given.iter().all(|l| fits(l, v)) && !fits(&goal, v));
        let found = hit(false)?;
        // 平面では、同じベクトルに垂直な 2 つは平行
        if hit(true).is_none() {
            format!("空間のベクトルでは成り立ちません（反例: {}）。平面のベクトルだけなら、この反例はありません", names.iter().zip(&found).map(|(n, v)| format!("{n} = ({}, {}, {})", v[0], v[1], v[2])).collect::<Vec<_>>().join("、"))
        } else {
            format!("成り立たない（偽）。反例: {}", names.iter().zip(&hit(true)?).map(|(n, v)| format!("{n} = ({}, {})", v[0], v[1])).collect::<Vec<_>>().join("、"))
        }
    };
    notes.push("平行・垂直は、零ベクトルでないベクトルどうしの関係と読みました".into());
    Some(answer(Answer { kind, latex: String::new() }))
}

fn told(own: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let all = vectors(own);
    let [a, b] = all.as_slice() else { return None };
    let defined = |n: &String| sheet.lines.iter().any(|l| l.trim() != own && l.split_once('=').is_some_and(|(x, _)| x.trim() == n.as_str()));
    if [a, b].into_iter().any(defined) {
        return None;
    }
    let names = Names { a: a.clone(), b: b.clone() };
    let goal = names.said(own)?;
    // 上の行の条件。a ≠ 0 はいつも（平行の意味）なので、数えない
    let end = sheet.lines.iter().position(|l| l.trim() == own).unwrap_or(sheet.lines.len());
    let mut given = Vec::new();
    for l in sheet.lines[..end].iter().map(|l| l.trim()).filter(|l| vectors(l).iter().any(|v| v == a || v == b)) {
        for part in split(l, |c| matches!(c, ',' | '∧')) {
            let t = tight(bare(part));
            if t.split_once('≠').is_some_and(|(v, z)| names.which(v).is_some() && matches!(z, "0" | "{vec_0}")) {
                continue;
            }
            given.push(names.said(part)?);
        }
    }
    // 1 つの関係だけの行は、2 つのベクトルを決める条件
    if given.is_empty() && matches!(goal, Said::Atom(_)) {
        return None;
    }
    let mut sizes = vec![1.0, 2.0, 0.5, std::f64::consts::SQRT_2];
    ratios(&goal, &mut sizes);
    given.iter().for_each(|g| ratios(g, &mut sizes));
    let places: Vec<Place> = (0..5u8).flat_map(|way| sizes.iter().map(move |r| Place { way, ratio: *r })).collect();
    let open: Vec<&Place> = places.iter().filter(|p| given.iter().all(|g| truth(g, **p))).collect();
    if open.is_empty() {
        return None;
    }
    let show = |n: &str| n.trim_start_matches("{vec_").trim_end_matches('}').to_string();
    let (x, y) = (show(a), show(b));
    notes.push("平行・垂直は、零ベクトルでないベクトルどうしの関係と読みました".into());
    if !given.is_empty() {
        notes.push("上の行を条件にしました".into());
    }
    let kind = match open.iter().find(|p| !truth(&goal, ***p)) {
        None => format!("成り立つ（真）。零ベクトルでないどの {x}、{y} でも（なす角が 0°・鋭角・90°・鈍角・180° の場合に分けて確かめました）"),
        Some(p) => {
            let ratio = if p.ratio == std::f64::consts::SQRT_2 { "√2".to_string() } else { crate::critical::num_text(p.ratio) };
            format!("成り立たない（偽）。反例: {x} と {y} のなす角が {}、|{y}| = {}|{x}| のとき", WAYS[usize::from(p.way)], if p.ratio == 1.0 { String::new() } else { format!("{ratio} ") })
        }
    };
    Some(answer(Answer { kind, latex: String::new() }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(t: &str) -> Option<bool> {
        let lines = [t.to_string()];
        let params = crate::eval::Params::new();
        let sheet = Sheet::new(&params, &lines, &lines);
        let kind = crate::derivatives::answered(&told(t, &sheet, &mut Vec::new())?)?.kind;
        Some(kind.contains("（真）"))
    }

    #[test]
    fn parallel_means_a_multiple() {
        assert_eq!(ask("{vec_a} ∥ {vec_b} ⇔ @exists(k) {vec_b} =k {vec_a}"), Some(true));
        assert_eq!(ask("{vec_a} ∥ {vec_b} ⇔ @exists(k∈(0,∞)) {vec_b} =k {vec_a}"), Some(false));
        assert_eq!(ask("{vec_a} ∥ {vec_b} ⇔ @exists(k∈ℤ) {vec_b} =k {vec_a}"), Some(false));
        assert_eq!(ask("{vec_p} =2 {vec_q} ⇒ {vec_p} ∥ {vec_q}"), Some(true));
        assert_eq!(ask("{vec_a} ∥ {vec_b} ⇒ {vec_a} = {vec_b}"), Some(false));
        assert_eq!(ask("{vec_a} ∥ {vec_b} ⇔ @exists(k) {vec_b} = {vec_a} +k"), None);
    }
}
