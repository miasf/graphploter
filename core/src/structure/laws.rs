//! 法則 1 つずつの検査。名前・答え・反例の組（図で光らせる升）を返す

use super::solved::{self, Body, Unit};
use super::text;
use crate::algebra::eval::{judged, Opened, NO_VALUE};
use crate::algebra::{hidden, Role, Shape, Source};
use crate::eval::Params;
use crate::judge::Answer;

/// 法則 1 つの答え
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Outcome {
    /// 全部の組（数）で確かめた
    Holds(u64),
    /// 式の計算で、全部の元について決まった
    Proved,
    /// 反例（と、その計算）
    Fails(String),
    /// 反例を探した組の数。見つからないが、全部ではない
    Sought(u64),
    /// 決まらない理由
    Open(String),
}

impl Outcome {
    pub fn holds(&self) -> bool {
        matches!(self, Outcome::Holds(_) | Outcome::Proved)
    }

    pub fn fails(&self) -> bool {
        matches!(self, Outcome::Fails(_))
    }
}

/// 調べた法則
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Found {
    pub name: String,
    pub out: Outcome,
    /// 分かったもの（単位元の値など）
    pub value: Option<String>,
    /// それの、計算エンジンの文（単位元の値・逆元の式）
    pub exact: Option<String>,
    /// 何番目の演算の表の話か
    pub table: usize,
    /// 反例の升（行・列）
    pub marks: Vec<[u32; 2]>,
}

impl Found {
    pub fn new(name: impl Into<String>, out: Outcome) -> Found {
        Found { name: name.into(), out, value: None, exact: None, table: 0, marks: Vec::new() }
    }

    /// 式の下の 1 行
    pub fn text(&self) -> String {
        let n = |n: &u64| crate::timing::count_text(*n as f64);
        let value = self.value.as_ref().map_or(String::new(), |v| format!(" {v}"));
        match &self.out {
            Outcome::Holds(k) => format!("○ {}{value}（{} 組すべてで確かめた）", self.name, n(k)),
            Outcome::Proved => format!("○ {}{value}（式の計算で確かめた）", self.name),
            // 反例でなく、理由の文
            Outcome::Fails(at) if at.starts_with(['ど', '左', '右', '解']) || at.contains("には無い") => format!("× {}（{at}）", self.name),
            Outcome::Fails(at) => format!("× {}（反例 {at}）", self.name),
            Outcome::Sought(k) => format!("？ {}（反例を探した: {} 組では見つからない。全部の元で成り立つとは言えない）", self.name, n(k)),
            Outcome::Open(why) => format!("？ {}（{why}）", self.name),
        }
    }
}

/// `vars` 個の元の組を全部調べる。`bad` は、反例なら説明、調べられない組なら None
fn sweep(o: &Opened, vars: usize, law: &str, bad: &mut dyn FnMut(&[u32]) -> Option<Result<(), String>>) -> (Outcome, Vec<u32>) {
    let n = o.n as u32;
    let total = (o.n as u64).saturating_pow(vars as u32);
    let key = format!("structure {} {law} {vars}", o.a.stamp);
    let unknown = |skipped: u64| if skipped == 0 { Outcome::Holds(total) } else { Outcome::Open(format!("台の外に出る組が {} 個あって、決まらない", crate::timing::count_text(skipped as f64))) };
    // 途中の状態: 次の組の番号・調べられなかった組の数・見つけた反例
    type State = (u64, u64);
    let (mut at, mut skipped, job) = match crate::timing::resume::<State>(&key) {
        crate::timing::Resumed::Done((_, skipped)) => {
            crate::timing::save(&key, (total, skipped), true);
            return (unknown(skipped), Vec::new());
        }
        crate::timing::Resumed::Paused(s) => {
            crate::timing::save(&key, s, false);
            return (Outcome::Open(format!("調べている途中: {} 組まで", crate::timing::count_text(s.0 as f64))), Vec::new());
        }
        crate::timing::Resumed::Continue(s) => (s.unwrap_or_default().0, s.unwrap_or_default().1, crate::timing::job()),
    };
    let mut v = vec![0u32; vars];
    while at < total {
        let mut rest = at;
        for x in v.iter_mut().rev() {
            *x = (rest % u64::from(n)) as u32;
            rest /= u64::from(n);
        }
        match bad(&v) {
            None => skipped += 1,
            Some(Ok(())) => {}
            Some(Err(why)) => return (Outcome::Fails(why), v),
        }
        at += 1;
        if at % 4096 == 0 && job.out_of_time() {
            crate::timing::note_unfinished(&format!("{law} {} 組まで", crate::timing::count_text(at as f64)));
            crate::timing::save(&key, (at, skipped), false);
            return (Outcome::Open(format!("調べている途中: {} 組まで", crate::timing::count_text(at as f64))), Vec::new());
        }
    }
    if total > 4096 {
        crate::timing::save(&key, (total, skipped), true);
    }
    (unknown(skipped), Vec::new())
}

/// 演算 `t` 番目の表の値（台の中だけ）
fn at(o: &Opened, t: usize, x: u32, y: u32) -> Option<u32> {
    Some(o.tables[t][x as usize * o.n + y as usize]).filter(|v| (*v as usize) < o.n)
}

/// 左右どちらからでも単位元になる元
pub(crate) fn unit(o: &Opened, t: usize) -> Option<u32> {
    let all = 0..o.n as u32;
    all.clone().find(|&e| all.clone().all(|a| at(o, t, e, a) == Some(a) && at(o, t, a, e) == Some(a)))
}

/// 両側の逆元
pub(crate) fn inverse(o: &Opened, t: usize, e: u32, a: u32) -> Option<u32> {
    (0..o.n as u32).find(|&b| at(o, t, a, b) == Some(e) && at(o, t, b, a) == Some(e))
}

/// 表 `t` が群か（法則の全部を調べる。小さい表の見分けに使う）
pub(crate) fn is_group(o: &Opened, t: usize) -> bool {
    let Some(e) = unit(o, t).filter(|_| o.tables[t].iter().all(|v| (*v as usize) < o.n)) else { return false };
    let all = 0..o.n as u32;
    all.clone().all(|a| inverse(o, t, e, a).is_some()) && o.n <= 256 && all.clone().all(|a| all.clone().all(|b| all.clone().all(|c| at(o, t, a, b).and_then(|x| at(o, t, x, c)) == at(o, t, b, c).and_then(|x| at(o, t, a, x)))))
}

/// 表 `t` が結合か（全部の組。小さい表だけに使う）
pub(crate) fn associates(o: &Opened, t: usize) -> bool {
    let all = 0..o.n as u32;
    all.clone().all(|a| all.clone().all(|b| all.clone().all(|c| at(o, t, a, b).and_then(|x| at(o, t, x, c)) == at(o, t, b, c).and_then(|x| at(o, t, a, x)))))
}

fn closed(o: &Opened, t: usize, sign: char, prefix: &str) -> Found {
    let n = o.n as u32;
    let first = |want: &dyn Fn(u32) -> bool| (0..n * n).find(|k| want(o.tables[t][*k as usize])).map(|k| [k / n, k % n]);
    let outside = first(&|v| v != NO_VALUE && v >= n);
    let missing = first(&|v| v == NO_VALUE);
    let out = |[a, b]: [u32; 2], why: String| (Outcome::Fails(format!("{} {sign} {} {why}", text(o, a), text(o, b))), vec![[a, b]]);
    let (out, marks) = match (outside, missing) {
        (Some([a, b]), _) => out([a, b], format!("= {} が台に入りません", text(o, o.tables[t][(a * n + b) as usize]))),
        (_, Some(p)) => out(p, "の値が決まりません".into()),
        _ => (Outcome::Holds(u64::from(n) * u64::from(n)), Vec::new()),
    };
    Found { table: t, marks, ..Found::new(format!("{prefix}閉じている"), out) }
}

fn associative(o: &Opened, t: usize, s: char, prefix: &str) -> Found {
    let name = format!("{prefix}結合");
    let (out, v) = sweep(o, 3, &name, &mut |v| {
        let [a, b, c] = [v[0], v[1], v[2]];
        let (l, r) = (at(o, t, at(o, t, a, b)?, c)?, at(o, t, a, at(o, t, b, c)?)?);
        let [x, y, z] = [a, b, c].map(|k| text(o, k));
        Some(if l == r { Ok(()) } else { Err(format!("a = {x}, b = {y}, c = {z}: ({x} {s} {y}) {s} {z} = {}、{x} {s} ({y} {s} {z}) = {}", text(o, l), text(o, r))) })
    });
    let marks = match v[..] {
        [a, b, c] => at(o, t, a, b).zip(at(o, t, b, c)).map(|(l, r)| vec![[l, c], [a, r]]).unwrap_or_default(),
        _ => Vec::new(),
    };
    Found { table: t, marks, ..Found::new(name, out) }
}

fn commutative(o: &Opened, t: usize, s: char, prefix: &str) -> Found {
    let name = format!("{prefix}交換");
    let (out, v) = sweep(o, 2, &name, &mut |v| {
        let (l, r) = (at(o, t, v[0], v[1])?, at(o, t, v[1], v[0])?);
        let [x, y] = [v[0], v[1]].map(|k| text(o, k));
        Some(if l == r { Ok(()) } else { Err(format!("a = {x}, b = {y}: {x} {s} {y} = {}、{y} {s} {x} = {}", text(o, l), text(o, r))) })
    });
    let marks = if let [a, b] = v[..] { vec![[a, b], [b, a]] } else { Vec::new() };
    Found { table: t, marks, ..Found::new(name, out) }
}

/// 単位元。`given`: 行に書いた元
fn identity(o: &Opened, t: usize, s: char, name: String, given: Option<u32>) -> (Found, Option<u32>) {
    let n = o.n as u32;
    let e = unit(o, t);
    let checked = u64::from(n) * 2;
    let mut f = Found { table: t, ..Found::new(name, Outcome::Holds(checked)) };
    match (given, e) {
        (None, Some(e)) => f.value = Some(text(o, e)),
        (Some(g), Some(e)) if g == e => f.value = Some(text(o, e)),
        (Some(g), _) => {
            let a = (0..n).find(|&a| at(o, t, g, a) != Some(a) || at(o, t, a, g) != Some(a)).unwrap_or(0);
            let (x, y) = (text(o, g), text(o, a));
            let (l, r) = if at(o, t, g, a) != Some(a) { (&x, &y) } else { (&y, &x) };
            let v = if at(o, t, g, a) != Some(a) { o.tables[t][(g * n + a) as usize] } else { o.tables[t][(a * n + g) as usize] };
            f.out = Outcome::Fails(format!("e = {x}, a = {y}: {l} {s} {r} = {}", text(o, v)));
            f.marks = vec![if at(o, t, g, a) != Some(a) { [g, a] } else { [a, g] }];
        }
        (None, None) => {
            // どの元 e にも、e ⋆ a ≠ a か a ⋆ e ≠ a の a がある
            f.out = Outcome::Fails(format!("どの元 e にも、e {s} a か a {s} e が a にならない a がある"));
        }
    }
    let e = f.out.holds().then_some(e).flatten();
    (f, e)
}

fn inverses(o: &Opened, t: usize, s: char, name: &str, e: Option<u32>, skip: Option<u32>) -> Found {
    let Some(e) = e else { return Found { table: t, ..Found::new(name, Outcome::Open("単位元が無いので、逆元も決まらない".into())) } };
    let mut f = Found { table: t, ..Found::new(name, Outcome::Holds(o.n as u64 - u64::from(skip.is_some()))) };
    if let Some(a) = (0..o.n as u32).filter(|a| Some(*a) != skip).find(|&a| inverse(o, t, e, a).is_none()) {
        f.out = Outcome::Fails(format!("a = {}: a {s} b = b {s} a = {} となる b がない", text(o, a), text(o, e)));
        f.marks = (0..o.n as u32).map(|b| [a, b]).collect();
    }
    f
}

/// 演算 1 つの法則: 閉じている・結合・単位元・逆元・交換
pub(crate) fn operation(o: &Opened, t: usize, sign: char, prefix: &str, given: Option<u32>) -> Vec<Found> {
    let (one, e) = identity(o, t, sign, format!("{prefix}単位元"), given);
    vec![closed(o, t, sign, prefix), associative(o, t, sign, prefix), one, inverses(o, t, sign, &format!("{prefix}逆元"), e, None), commutative(o, t, sign, prefix)]
}

/// 環（1 のある環）になるための法則の名前
pub(crate) const RING: &[&str] = &["和が閉じている", "和の結合", "和の交換", "和の単位元", "和の逆元", "積が閉じている", "積の結合", "積の単位元", "分配"];

/// 和と積の法則
pub(crate) fn ring(o: &Opened, [p, m]: [char; 2], zero: Option<u32>, one: Option<u32>) -> Vec<Found> {
    let (null, z) = identity(o, 0, p, "和の単位元".into(), zero);
    let (unit, e) = identity(o, 1, m, "積の単位元".into(), one);
    let (out, v) = sweep(o, 3, "分配", &mut |v| {
        let [a, b, c] = [v[0], v[1], v[2]];
        let (l, r) = (at(o, 1, a, at(o, 0, b, c)?)?, at(o, 0, at(o, 1, a, b)?, at(o, 1, a, c)?)?);
        let (l2, r2) = (at(o, 1, at(o, 0, b, c)?, a)?, at(o, 0, at(o, 1, b, a)?, at(o, 1, c, a)?)?);
        let [x, y, z] = [a, b, c].map(|k| text(o, k));
        Some(if l != r {
            Err(format!("a = {x}, b = {y}, c = {z}: {x} {m} ({y} {p} {z}) = {}、{x} {m} {y} {p} {x} {m} {z} = {}", text(o, l), text(o, r)))
        } else if l2 != r2 {
            Err(format!("a = {x}, b = {y}, c = {z}: ({y} {p} {z}) {m} {x} = {}、{y} {m} {x} {p} {z} {m} {x} = {}", text(o, l2), text(o, r2)))
        } else {
            Ok(())
        })
    });
    let marks = if let [a, b, c] = v[..] { at(o, 0, b, c).map(|s| vec![[a, s], [a, b], [a, c]]).unwrap_or_default() } else { Vec::new() };
    let mut fields = inverses(o, 1, m, "0 以外の逆元", e, z);
    if o.n < 2 {
        fields.out = Outcome::Open("0 以外の元が無い".into());
    }
    vec![
        closed(o, 0, p, "和が"),
        associative(o, 0, p, "和の"),
        commutative(o, 0, p, "和の"),
        null,
        inverses(o, 0, p, "和の逆元", z, None),
        closed(o, 1, m, "積が"),
        associative(o, 1, m, "積の"),
        unit,
        Found { table: 1, marks, ..Found::new("分配", out) },
        commutative(o, 1, m, "積の"),
        fields,
    ]
}

/// 文書 31 の判定の答え（反例は、元の名前と値）
pub(crate) fn asked(text: &str, params: &Params) -> Outcome {
    // 台の全部を動く文だけを渡す。答えは式の計算によるもの
    match crate::expand::isolated(|| judged(text, params)) {
        Some(Answer::Known(true, _)) => Outcome::Proved,
        Some(Answer::Known(false, w)) => Outcome::Fails(w.iter().map(|(n, v)| format!("{} {v}", crate::expand::screen_name(n))).collect::<Vec<_>>().join(", ")),
        Some(Answer::Open { tried }) if tried > 0 => Outcome::Sought(tried as u64),
        _ => Outcome::Open("この方法では決められません".into()),
    }
}

/// 台が無限の演算の構造の法則（隠れた関数で書いた定義の文を、文書 31 の判定に渡す）と、分かったことの知らせ
pub(crate) fn endless(k: &str, s: &Source, params: &Params) -> (Vec<Found>, Vec<String>) {
    if let Some(found) = super::matrices::laws(s, params) {
        return found;
    }
    let world = crate::algebra::world();
    let Ok(set) = world.set_name(k) else { return (Vec::new(), Vec::new()) };
    let written = s.carrier.as_ref().map_or(set.clone(), |c| c.text.clone());
    let sign = crate::algebra::eval::single_sign(s);
    let sign = crate::operations::shown(&sign.to_string());
    let body = |tail: &str| Body::read(k, tail, &written, params);
    // 成分が 2 つ以上の台は、成分ごとの式で
    if s.shape != Shape::Two {
        if let Some(b) = body(Role::And.tail()).filter(|b| b.size() > 1) {
            return (several(&b, &sign, params), Vec::new());
        }
    }
    let all = |v: &str| v.chars().map(|c| format!("@forall({c}∈{set}) ")).collect::<String>();
    let one = |t: usize, prefix: &str, unit_name: String, inverse_name: String, skip: Option<&str>| {
        let tail = if t == 0 { Role::And.tail() } else { Role::Or.tail() };
        let f = |a: &str, b: &str| format!("{}({a},{b})", hidden(k, tail));
        let read = body(tail);
        // 台の全部が数直線か整数の全部なら、閉じているかは式の計算で
        let shut = asked(&format!("{}{}∈{set}", all("ab"), f("a", "b")), params);
        let map = read.as_ref().and_then(|b| super::transfer::carried(b, params));
        // x^{ln y} は e^{ln x ln y} の形なら、値の範囲が分かる
        let shut = match map.as_ref().and_then(|c| c.written.as_ref()).filter(|_| !shut.holds() && !shut.fails()) {
            Some(t) => asked(&format!("@forall(a∈{set}) @forall(p∈{set}) ({})∈{set}", solved::engine(std::slice::from_ref(t))), params),
            None => shut,
        };
        // φ で足し算・掛け算から移る演算（閉じているときだけ。途中の値が台に残る）
        let moved = shut.holds() && map.is_some();
        let surely = |many: usize| moved || read.as_ref().is_some_and(|b| b.identity(many));
        let given = if t == 0 { &s.zero } else { &s.one };
        // φ が 1 対 1 で、0（か 1）に移る元が台にあれば、それが単位元
        let carried_unit = map.as_ref().filter(|_| moved && given.is_none()).and_then(|c| c.unit()).filter(|u| read.as_ref().is_some_and(|b| b.has(std::slice::from_ref(u), params)));
        let solved = match (&carried_unit, &read) {
            (Some(u), _) => Unit::Found(vec![u.clone()]),
            (None, Some(b)) if given.is_none() => b.unit(params),
            _ => Unit::Unknown,
        };
        let mut candidates: Vec<(String, String)> = given.iter().map(|g| (g.clone(), g.clone())).collect();
        match &solved {
            Unit::Found(u) => candidates.push((solved::engine(u), solved::told(u))),
            Unit::Unknown if given.is_none() => candidates.extend(["0", "1", "-1"].map(|v| (v.to_string(), v.replace('-', "−")))),
            _ => {}
        }
        let neutral = |e: &str| asked(&format!("{}({}=a∧{}=a)", all("a"), f(e, "a"), f("a", e)), params);
        let unit = candidates.iter().find(|e| carried_unit.is_some() || neutral(&e.0).holds()).cloned();
        let unit_text = match (&unit, &solved) {
            (Some((e, name)), _) => match crate::algebra::settled_truth(&format!("({e})∈{set}"), params) {
                Some(false) => Outcome::Fails(format!("{name} が台に入りません")),
                _ => Outcome::Proved,
            },
            (_, Unit::None(why)) => Outcome::Fails(why.replace('⋆', &sign)),
            _ if given.is_some() => neutral(&candidates[0].0),
            _ => match asked(&format!("@exists(u∈{set}) {}({}=a∧{}=a)", all("a"), f("u", "a"), f("a", "u")), params) {
                Outcome::Fails(_) => Outcome::Fails("どの元も単位元にならない".into()),
                o => o,
            },
        };
        let mut unit_found = Found { value: unit.clone().map(|u| u.1).filter(|_| unit_text.holds()), exact: unit.clone().map(|u| u.0).filter(|_| unit_text.holds()), ..Found::new(unit_name, unit_text) };
        unit_found.table = t;
        let mut formula = None;
        let mut gone = Vec::new();
        let inverse = match unit.filter(|_| unit_found.out.holds()) {
            Some((e, _)) => {
                let found = match (&read, &solved) {
                    (Some(b), Unit::Found(u)) => solved::inverse_outcome(b, u, skip, params),
                    _ => None,
                };
                // −φ(a) に移る元が、いつも台にあれば、それが逆元
                let found = found.filter(|(o, _, _)| o.holds() || o.fails()).or_else(|| {
                    let g = map.as_ref().filter(|_| moved && skip.is_none())?.inverse()?;
                    let text = solved::engine(std::slice::from_ref(&g));
                    asked(&format!("{}({text})∈{set}", all("a")), params).holds().then(|| (Outcome::Proved, Some([format!("a⁻¹ = {}", solved::told(std::slice::from_ref(&g))), text]), Vec::new()))
                });
                match found {
                    Some((o, name, without)) => {
                        formula = name;
                        gone = without;
                        o
                    }
                    None => {
                        let skip = skip.map_or(String::new(), |z| format!("a≠{z}⇒"));
                        asked(&format!("{}({skip}@exists(b∈{set}) ({}={e}∧{}={e}))", all("a"), f("a", "b"), f("b", "a")), params)
                    }
                }
            }
            None if !unit_found.out.fails() => Outcome::Open("単位元が決まらないので、逆元も決まらない".into()),
            None => Outcome::Open("単位元が無いので、逆元も決まらない".into()),
        };
        let odd = |many: usize| read.as_ref().filter(|b| super::transfer::unusual(b)).and_then(|b| super::transfer::counterexample(b, many, &sign, params)).map(Outcome::Fails);
        let found = vec![
            Found::new(format!("{}閉じている", prefix.replace('の', "が")), shut),
            Found::new(format!("{prefix}結合"), if surely(3) { Outcome::Proved } else if let Some(o) = odd(3) { o } else { asked(&format!("{}{}={}", all("abc"), f(&f("a", "b"), "c"), f("a", &f("b", "c"))), params) }),
            unit_found,
            Found { value: formula.as_ref().map(|f: &[String; 2]| f[0].clone()), exact: formula.map(|f| f[1].clone()), ..Found::new(inverse_name, inverse) },
            Found::new(format!("{prefix}交換"), if surely(2) { Outcome::Proved } else if let Some(o) = odd(2) { o } else { asked(&format!("{}{}={}", all("ab"), f("a", "b"), f("b", "a")), params) }),
        ];
        // 逆元の無い元を除くと群になるか
        let mut notes = Vec::new();
        if !gone.is_empty() && found[..3].iter().all(|f| f.out.holds()) {
            let list = gone.iter().map(|t| solved::engine(std::slice::from_ref(t))).collect::<Vec<_>>().join(",");
            let small = format!("({written}∖⦃{list}⦄)");
            if asked(&format!("@forall(a∈{small}) @forall(b∈{small}) {}∈{small}", f("a", "b")), params).holds() {
                let shown = gone.iter().map(|t| solved::told(std::slice::from_ref(t))).collect::<Vec<_>>().join(", ");
                notes.push(format!("台から {shown} を除いた {} ∖ {{{shown}}} なら、この演算で{}になります", solved::set_shown(&written), if found[4].out.holds() { "可換群" } else { "群" }));
            }
        }
        if let Some(b) = read.as_ref().filter(|_| found[1].out.holds()) {
            let map = match &solved {
                Unit::Found(u) if found[2].out.holds() => solved::matching(b, u, params),
                _ => super::transfer::carried(b, params),
            };
            notes.extend(map.map(|c| c.note().replace('⋆', &sign)));
        }
        (found, notes)
    };
    if s.shape != Shape::Two {
        return one(0, "", "単位元".into(), "逆元".into(), None);
    }
    let (mut out, _) = one(0, "和の", "和の単位元".into(), "和の逆元".into(), None);
    let zero = out[2].exact.clone();
    out.extend(one(1, "積の", "積の単位元".into(), "0 以外の逆元".into(), Some(zero.as_deref().unwrap_or("0"))).0);
    let (p, m) = (hidden(k, "and"), hidden(k, "or"));
    out.insert(8, Found::new("分配", asked(&format!("{}{m}(a,{p}(b,c))={p}({m}(a,b),{m}(a,c))", all("abc")), params)));
    (out, Vec::new())
}

/// 成分が 2 つ以上の元の演算の法則
pub(super) fn several(b: &Body, sign: &str, params: &Params) -> Vec<Found> {
    let [x, y, z] = [0, 1, 2].map(|s| b.letters(s));
    let law = |many: usize, text: Option<String>| text.map_or(Outcome::Open("式の計算ができません".into()), |t| asked(&format!("{}({t})", b.all(many)), params));
    let both = |l: Option<Vec<_>>, r: Option<Vec<_>>| l.zip(r).map(|(l, r)| b.same(&l, &r));
    let shut = law(2, b.at(&x, &y).map(|v| b.inside(&v)));
    let left = b.at(&x, &y).and_then(|v| b.at(&v, &z));
    let right = b.at(&y, &z).and_then(|v| b.at(&x, &v));
    let associative = law(3, both(left, right));
    let commutative = law(2, both(b.at(&x, &y), b.at(&y, &x)));
    let (unit, value, inverse) = match b.unit(params) {
        Unit::Found(u) => {
            let holds = law(1, both(b.at(&u, &x), Some(x.clone())).zip(both(b.at(&x, &u), Some(x.clone()))).map(|(l, r)| format!("{l}∧{r}")));
            let inverse = if holds.holds() { solved::inverse_outcome(b, &u, None, params).map(|r| (r.0, r.1)) } else { None };
            (holds, Some([b.show(&u), solved::engine(&u)]), inverse.unwrap_or((Outcome::Open("この方法では決められません".into()), None)))
        }
        Unit::None(why) => (Outcome::Fails(why.replace('⋆', sign)), None, (Outcome::Open("単位元が無いので、逆元も決まらない".into()), None)),
        Unit::Unknown => (Outcome::Open("この方法では決められません".into()), None, (Outcome::Open("単位元が決まらないので、逆元も決まらない".into()), None)),
    };
    let with = |f: Found, v: Option<[String; 2]>| {
        let [value, exact] = v.filter(|_| f.out.holds()).map_or([None, None], |v| v.map(Some));
        Found { value, exact, ..f }
    };
    vec![
        Found::new("閉じている", shut),
        Found::new("結合", associative),
        with(Found::new("単位元", unit), value),
        with(Found::new("逆元", inverse.0), inverse.1),
        Found::new("交換", commutative),
    ]
}
