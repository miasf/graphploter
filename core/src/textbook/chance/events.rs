//! どの事象でも成り立つ確率の公式。
//!
//! 事象 $A_1,\dots,A_k$ で、全体を $2^k$ 個の互いに重ならない部分に分ける。どの $P(\cdot)$ も、部分の確率 $p_0,\dots$（$\sum p_i=1$、$p_i\ge0$）の
//! 1 次式か、その比。等式は $p_{\text{終わり}}=1-\sum p_i$ を入れた多項式として同じか（どちら向きにも正確）、不等式は、次数をそろえた差の係数が
//! どれも 0 以上かで示す。どちらでもなければ、細かい部分の確率を実際に動かして反例を探す

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use super::poly::{Frac, Poly};
use super::{lifted, relation, shown, value, Sign, Told, UNSURE};
use crate::exact::num::Rat;
use crate::textbook::Sheet;
use crate::views::set_of_sets::{bare, matching, name_of, outside, split};

const HEADS: [&str; 3] = ["@prob", "{Pr}", "P"];
/// 事象の数の上限
const EVENTS: usize = 4;
/// 反例を探す回数の上限
const TRIES: usize = 6_561;

/// 事象の名前（大文字 1 つと番号）
fn event(text: &str) -> Option<String> {
    let n = name_of(text)?;
    let mut c = n.chars();
    (c.next().is_some_and(|c| c.is_ascii_uppercase()) && c.all(|c| c.is_ascii_digit() || c == '_')).then_some(n)
}

/// 事象の式の部分（ビット i は、i 番目の部分を含むか）
pub(in crate::textbook) struct Space<'a> {
    pub names: &'a [String],
}

impl Space<'_> {
    pub fn all(&self) -> u32 {
        ((1u64 << (1u32 << self.names.len())) - 1) as u32
    }

    /// 事象の式。$\cap$ は $\cup$ より先。差と対称差は、ほかの記号と混ぜるなら括弧が要る
    pub fn set(&self, text: &str) -> Option<u32> {
        let t = bare(text);
        if let [a, b, ..] = split(t, |c| c == '∪' || c == '∩' || c == '∖' || c == '△' || c == ',').as_slice() {
            let _ = (a, b);
            let used: Vec<char> = outside(t, |c| "∪∩∖△,".contains(c)).into_iter().map(|p| p.1).collect();
            let only = |s: &str| used.iter().all(|c| s.contains(*c));
            let parts = |c: char| -> Option<Vec<u32>> { split(t, |x| x == c).into_iter().map(|p| self.set(p)).collect() };
            return if only("∪∩") && used.contains(&'∪') {
                Some(parts('∪')?.into_iter().fold(0, |x, y| x | y))
            } else if only("∩") {
                Some(parts('∩')?.into_iter().fold(self.all(), |x, y| x & y))
            } else if only(",") {
                Some(parts(',')?.into_iter().fold(self.all(), |x, y| x & y))
            } else if only("∖") && used.len() == 1 {
                let p = parts('∖')?;
                Some(p[0] & !p[1])
            } else if only("△") {
                Some(parts('△')?.into_iter().fold(0, |x, y| x ^ y))
            } else {
                None
            };
        }
        for tail in ["^(c)", "^c", "ᶜ", "^(C)"] {
            if let Some(inner) = t.strip_suffix(tail) {
                return Some(self.all() & !self.set(inner)?);
            }
        }
        for head in ["conj", "@complement", "@cl"] {
            if let Some(inner) = t.strip_prefix(head).map(str::trim).filter(|r| r.starts_with('(') && matching(r) == Some(r.len() - 1)) {
                return Some(self.all() & !self.set(&inner[1..inner.len() - 1])?);
            }
        }
        match t.replace(' ', "").as_str() {
            "∅" | "@fracpart(0)" => return Some(0),
            "{Omega}" | "Ω" => return Some(self.all()),
            _ => {}
        }
        let k = self.names.iter().position(|n| Some(n) == event(t).as_ref())?;
        Some((0..1u32 << self.names.len()).filter(|a| a >> k & 1 == 1).fold(0, |s, a| s | 1 << a))
    }

    pub fn sum(&self, set: u32, weight: &[Poly]) -> Poly {
        weight.iter().enumerate().filter(|(a, _)| set >> a & 1 == 1).fold(Poly::num(Rat::ZERO), |s, (_, p)| s.add(p))
    }

    /// $P(\cdot)$・$P(\cdot\mid\cdot)$
    fn chance(&self, text: &str, weight: &[Poly]) -> Option<Frac> {
        match split(text, |c| c == '∣').as_slice() {
            [a] => Some(Frac::of(self.sum(self.set(a)?, weight))),
            [a, b] => {
                let given = self.set(b)?;
                Frac::of(self.sum(self.set(a)? & given, weight)).div(&Frac::of(self.sum(given, weight)))
            }
            _ => None,
        }
    }
}

/// 事象の名前を集める
pub(in crate::textbook) fn names(text: &str, out: &mut Vec<String>) {
    let mut word = String::new();
    for c in text.chars().chain([' ']) {
        if c.is_ascii_alphanumeric() || c == '_' {
            word.push(c);
            continue;
        }
        if let Some(n) = event(&word).filter(|n| !out.contains(n) && n != "C" || word == "C" && !text.contains("^(C)") && !out.contains(&"C".to_string())) {
            out.push(n);
        }
        word.clear();
    }
}

/// 条件: 重ならない $A\cap B=\emptyset$・含む $A\subset B$（部分が 0 になる）と、独立 $P(A\cap B)=P(A)P(B)$（3 つ以上の $P(A\cap B\cap C)=P(A)P(B)P(C)$ も）
enum Given {
    Empty(String, String),
    Independent(Vec<String>),
}

fn given(text: &str) -> Option<Given> {
    let t = bare(text);
    let squeezed = t.replace(' ', "");
    // 全体を覆う $\Omega=A_1\cup A_2\cup A_3$
    if let Some(r) = ["{Omega}=", "Ω="].iter().find_map(|h| squeezed.strip_prefix(h)).or_else(|| squeezed.strip_suffix("={Omega}").or_else(|| squeezed.strip_suffix("=Ω"))) {
        return r.contains('∪').then(|| Given::Empty(format!("({r})^(c)"), t.to_string()));
    }
    if let Some((l, r)) = t.split_once(['⊆', '⊂']) {
        return (event(bare(l)).is_some() && event(bare(r)).is_some()).then(|| Given::Empty(format!("({l})∖({r})"), t.to_string()));
    }
    if let Some((l, _)) = t.split_once('=').filter(|_| squeezed.ends_with("=∅")) {
        return (l.contains('∩') && !l.contains('P')).then(|| Given::Empty(l.trim().to_string(), t.to_string()));
    }
    if let Some((a, b)) = t.split_once(['⟂', '⊥']) {
        return Some(Given::Independent(vec![event(bare(a))?, event(bare(b))?]));
    }
    let (l, r) = squeezed.split_once('=')?;
    let whole = l.strip_prefix("P(")?.strip_suffix(')')?;
    // $P(A\mid B)=P(A)$
    if let Some((a, b)) = whole.split_once('∣') {
        return (r == format!("P({a})")).then_some(Given::Independent(vec![event(a)?, event(b)?]));
    }
    let list: Vec<String> = whole.split('∩').map(event).collect::<Option<_>>()?;
    let mut right: Vec<String> = r.strip_prefix("P(")?.strip_suffix(')')?.split(")P(").map(event).collect::<Option<_>>()?;
    let mut left = list.clone();
    left.sort();
    right.sort();
    (list.len() >= 2 && left == right).then_some(Given::Independent(list))
}

/// 番号の文字の付いた事象 `A_(k)` を、番号 9 の事象に。返すのは替えた文・替えた名前・画面の名前
pub(super) fn lettered(line: &str) -> Option<(String, String, String)> {
    if line.contains('@') || !line.contains("P(") || line.contains("_9") {
        return None;
    }
    let at = line.find("_(")?;
    let name = line[..at].chars().next_back().filter(char::is_ascii_uppercase)?;
    let end = matching(&line[at + 1..])? + at + 1;
    let k = line[at + 2..end].trim();
    (k.len() == 1 && k.starts_with(|c: char| c.is_ascii_lowercase())).then_some(())?;
    let new = line.replace(&format!("{name}_({k})"), &format!("{name}_9"));
    (!new.contains("_(")).then(|| (new, format!("{name}9"), format!("{name}_{k}")))
}

pub(super) fn read(line: &str, whole: &str, sheet: &Sheet) -> Told {
    if !HEADS.iter().any(|h| line.contains(&format!("{h}(")) || line.contains(&format!("{h} ("))) {
        return None;
    }
    let (before, claim) = match split(line, |c| c == '⇒').as_slice() {
        [c] => (Vec::new(), c.trim().to_string()),
        [p, c] => (split(p, |c| c == '∧' || c == ',').into_iter().map(String::from).collect(), c.trim().to_string()),
        _ => return None,
    };
    let (left, sign, right, swapped) = relation(bare(&claim))?;
    let both = format!("{left}={right}");
    let (_, found) = lifted(&both, &HEADS)?;
    if found.is_empty() || found.iter().any(|f| !outside(&f.1, |c| "=<>≤≥≠∈⇒∧∨".contains(c)).is_empty()) {
        return None;
    }
    let mut list = Vec::new();
    for (_, inner) in &found {
        names(inner, &mut list);
    }
    // 中身を決めた事象・確率を決めた行のある一覧は、値の道で
    let rows = |n: &str| sheet.others.iter().any(|l| l.split_once(['=', '∼']).is_some_and(|(h, _)| name_of(h).as_deref() == Some(n)));
    list.sort();
    if list.len() > EVENTS || list.iter().any(|n| rows(n) || sheet.params.contains_key(n)) || rows("P") || sheet.others.iter().any(|l| l.trim() != line && l.trim() != whole && l.contains("P(") && l.contains('=') && crate::parser::definition_head(l).is_some_and(|h| h.0 == "P" && h.1.iter().any(|a| !list.contains(a)))) {
        return None;
    }
    let mut facts = Vec::new();
    for p in &before {
        facts.push(given(p)?);
    }
    let mut used = Vec::new();
    let mut valued = false;
    // ほかの事象についての条件
    let strange = |g: &Given| match g {
        Given::Empty(s, _) => {
            let mut own = Vec::new();
            names(s, &mut own);
            own.iter().any(|n| !list.contains(n))
        }
        Given::Independent(v) => v.iter().any(|n| !list.contains(n)),
    };
    for l in sheet.others.iter().filter(|l| l.trim() != line && l.trim() != whole) {
        match given(l) {
            Some(g) if strange(&g) => valued |= matches!(g, Given::Empty(..)),
            Some(g) => {
                used.extend(list.iter().cloned());
                facts.push(g);
            }
            None => valued |= HEADS.iter().any(|h| l.contains(&format!("{h}("))),
        }
    }
    let space = Space { names: &list };
    let count = 1usize << list.len();
    // 部分の確率（条件で 0 になる部分を除く）
    let mut empty = 0u32;
    let mut groups: Vec<&Vec<String>> = Vec::new();
    for f in &facts {
        match f {
            Given::Empty(s, _) => empty |= space.set(s)?,
            Given::Independent(v) => groups.push(v),
        }
    }
    // 2 つの事象だけなら積で書ける。3 つ以上は、確率の等式として
    let independent = list.len() == 2 && !groups.is_empty() && empty == 0;
    let alive: Vec<usize> = (0..count).filter(|a| empty >> a & 1 == 0).collect();
    let letter = |a: usize| Poly::var(&format!("p{a}"));
    let raw: Vec<Poly> = (0..count).map(|a| if alive.contains(&a) { letter(a) } else { Poly::num(Rat::ZERO) }).collect();
    let made = |weight: &[Poly]| -> Option<(Frac, Frac)> {
        let side = |t: &str| {
            let (text, found) = lifted(t, &HEADS)?;
            let found: Option<Vec<Frac>> = found.iter().map(|f| space.chance(&f.1, weight)).collect();
            value(&text, &found?, &|_| None)
        };
        Some((side(&left)?, side(&right)?))
    };
    let weights: Vec<Poly> = if independent {
        // 独立な 2 つの事象は、P(A)=p1・P(B)=p2 の積で
        (0..count)
            .map(|a| {
                let part = |k: usize| if a >> k & 1 == 1 { letter(k) } else { Poly::num(Rat::ONE).sub(&letter(k)) };
                part(0).mul(&part(1))
            })
            .collect::<Option<_>>()?
    } else {
        raw.clone()
    };
    let (l, r) = made(&weights)?;
    let relations: Vec<Poly> = if independent {
        Vec::new()
    } else {
        groups
            .iter()
            .map(|g| {
                let all = g.iter().try_fold(space.all(), |s, n| Some(s & space.set(n)?))?;
                let product = g.iter().try_fold(Poly::num(Rat::ONE), |p, n| p.mul(&space.sum(space.set(n)?, &weights)))?;
                Some(space.sum(all, &weights).sub(&product))
            })
            .collect::<Option<_>>()?
    };
    let whose = if list.is_empty() { "どの確率でも".to_string() } else if list.len() == 1 { format!("どの事象 {} でも", list[0]) } else { format!("どの事象 {} でも", list.join("、")) };
    let mut under: Vec<String> = facts.iter().filter_map(|f| if let Given::Empty(_, t) = f { Some(t.replace('⊆', "⊂")) } else { None }).collect();
    under.extend(groups.iter().map(|g| if let [a, b] = g.as_slice() { format!("{a} と {b} は独立") } else { let v = g.join("∩"); format!("P({v}) = {}", g.iter().map(|n| format!("P({n})")).collect::<String>()) }));
    under.dedup();
    let under = if under.is_empty() { String::new() } else { format!("（条件 {} のもとで）", under.join("、")) };
    let ratio = found.iter().any(|f| f.1.contains('∣')) || !l.1.letters().is_empty() || !r.1.letters().is_empty();
    let ratio = if ratio { "。割る確率が 0 でないとき" } else { "" };
    let last = *alive.last()?;
    let rest = |p: &Poly| {
        let one = alive.iter().filter(|a| **a != last).fold(Poly::num(Rat::ONE), |s, a| s.sub(&letter(*a)));
        if independent { Some(p.clone()) } else { p.put(&|n| (n == format!("p{last}")).then(|| one.clone())) }
    };
    let gap = r.sub(&l)?;
    let zero = rest(&gap.0)?.is_zero();
    let proved = match sign {
        Sign::Eq => zero || !relations.is_empty() && follows(&rest(&gap.0)?, &relations.iter().map(&rest).collect::<Option<Vec<_>>>()?),
        Sign::Le => zero || !independent && positive(&gap, &alive),
        Sign::Lt => false,
    };
    if proved {
        return Some((format!("成り立つ（真）。{whose}{under}（互いに重ならない部分に分けて比べた{ratio}）"), used));
    }
    // $P(A)=\frac12$・$P(A\mid B)=0.3$ だけの行は、値を与えた行
    let given = |p: &str, v: &str| {
        let alone = lifted(p, &HEADS).is_some_and(|f| f.1.len() == 1 && f.0.trim() == super::placeholder(0));
        let share = crate::parser::parse(v).ok().and_then(|e| super::poly::read(&e, &|_| None)).and_then(|f| f.eval(&|_| None)).is_some_and(|v| v >= Rat::ZERO && v <= Rat::ONE);
        alone && share
    };
    if sign == Sign::Eq && facts.is_empty() && !list.is_empty() && (given(&left, &right) || given(&right, &left)) {
        return Some((format!("条件: 事象 {} の確率の値（確率の公式の行が使います）", list.join("、")), used));
    }
    // 反例: 部分の確率を、小さい整数の比で動かす
    let top = if alive.len() > 8 { 2u32 } else { 3 };
    let free = if independent { 2 } else { alive.len() };
    let mut order: Vec<Vec<u32>> = vec![vec![1; free]];
    let mut w = vec![0u32; free];
    'all: while order.len() < TRIES {
        order.push(w.clone());
        for d in &mut w {
            *d += 1;
            if *d < top {
                continue 'all;
            }
            *d = 0;
        }
        break;
    }
    // 積の確率と、どの 2 つも独立だが 3 つまとめては独立でない確率
    if !relations.is_empty() && list.len() == 3 {
        let mark = |f: &dyn Fn(usize) -> u32| alive.iter().map(|a| f(*a)).collect::<Vec<u32>>();
        order.push(mark(&|a| u32::from((a & 1) ^ (a >> 1 & 1) == a >> 2 & 1)));
        order.push(mark(&|a| u32::from((a & 1) ^ (a >> 1 & 1) != a >> 2 & 1)));
        order.push(mark(&|a| (0..3).map(|k| if a >> k & 1 == 1 { 1 } else { k + 1 }).product()));
    }
    for w in &order {
        let total: u32 = w.iter().sum();
        if total == 0 && !independent {
            continue;
        }
        let at: BTreeMap<String, Rat> = if independent {
            (0..2).map(|k| (format!("p{k}"), Rat::from(w[k]) / Rat::from(2))).collect_tree()
        } else {
            alive.iter().zip(w).map(|(a, x)| (format!("p{a}"), Rat::from(*x) / Rat::from(total))).collect_tree()
        };
        let look = |n: &str| at.get(n).cloned();
        if relations.iter().any(|p| p.eval(&look) != Some(Rat::ZERO)) {
            continue;
        }
        let (Some(x), Some(y)) = (l.eval(&look), r.eval(&look)) else { continue };
        let bad = match sign {
            Sign::Eq => x != y,
            Sign::Le => x > y,
            Sign::Lt => x >= y,
        };
        if !bad {
            continue;
        }
        if valued {
            return None;
        }
        let of = |set: u32| space.sum(set, &weights).eval(&look);
        let mut told: Vec<String> = Vec::new();
        for n in &list {
            told.push(format!("P({n}) = {}", shown(&of(space.set(n)?)?)));
        }
        for (i, a) in list.iter().enumerate() {
            for b in &list[i + 1..] {
                told.push(format!("P({a}∩{b}) = {}", shown(&of(space.set(a)? & space.set(b)?)?)));
            }
        }
        let (x, y) = if swapped { (y, x) } else { (x, y) };
        let hint = if facts.is_empty() && list.len() == 2 && sign == Sign::Eq { hint(&made, &rest, &space, &list, count) } else { String::new() };
        return Some((format!("成り立たない（偽）。どの事象でも成り立つわけではありません{under}。反例: {}左辺 {}・右辺 {}{hint}", if told.is_empty() { String::new() } else { format!("{} のとき、", told.join("、")) }, shown(&x), shown(&y)), used));
    }
    (!valued).then(|| (UNSURE.to_string(), used))
}

/// 確率の等式の条件から出るか（イデアルで）
fn follows(gap: &Poly, relations: &[Poly]) -> bool {
    let Some(last) = gap.mul(&Poly::var("#t")) else { return false };
    let mut ps = relations.to_vec();
    ps.push(last.sub(&Poly::num(Rat::ONE)));
    let mut names: Vec<String> = ps.iter().flat_map(Poly::letters).collect();
    names.sort();
    names.dedup();
    names.len() <= 12 && super::super::given_equations::apart::<12>(&ps, &names) == Some(true)
}

/// 差 $\frac nd$（$d$ は確率の積）が 0 以上か: 次数をそろえた $n\cdot d$ の係数がどれも 0 以上
fn positive(gap: &Frac, alive: &[usize]) -> bool {
    let whole = alive.iter().fold(Poly::num(Rat::ZERO), |s, a| s.add(&Poly::var(&format!("p{a}"))));
    let even = |p: &Poly| -> Option<Poly> {
        let size = |k: &super::poly::Key| k.values().sum::<u32>();
        let top = p.0.keys().map(size).max().unwrap_or(0);
        let mut out = Poly::num(Rat::ZERO);
        for (k, c) in &p.0 {
            let mut t = Poly(BTreeMap::from([(k.clone(), c.clone())]));
            for _ in size(k)..top {
                t = t.mul(&whole)?;
            }
            out = out.add(&t);
        }
        Some(out)
    };
    let least = |p: &Poly| even(p).is_some_and(|p| p.0.values().all(|c| *c >= Rat::ZERO));
    least(&gap.1) && least(&gap.0)
}

/// 重ならないとき・独立のときだけ成り立つ式なら、そのことを添える
fn hint(made: &dyn Fn(&[Poly]) -> Option<(Frac, Frac)>, rest: &dyn Fn(&Poly) -> Option<Poly>, space: &Space, list: &[String], count: usize) -> String {
    let holds = |w: &[Poly], one: bool| made(w).and_then(|(l, r)| r.sub(&l)).and_then(|g| if one { rest(&g.0) } else { Some(g.0) }).is_some_and(|p| p.is_zero());
    let letter = |a: usize| Poly::var(&format!("p{a}"));
    let both = space.set(&format!("{}∩{}", list[0], list[1])).unwrap_or(0);
    let apart: Vec<Poly> = (0..count).map(|a| if both >> a & 1 == 1 { Poly::num(Rat::ZERO) } else { letter(a) }).collect();
    // 終わりの部分（両方に入る部分）が 0 なので、残りの和が 1
    let sum = |g: Poly| g.put(&|n| (n == "p0").then(|| Poly::num(Rat::ONE).sub(&letter(1)).sub(&letter(2))));
    let ratio = made(&apart).is_some_and(|(l, r)| !l.1.letters().is_empty() || !r.1.letters().is_empty());
    if !ratio && made(&apart).and_then(|(l, r)| r.sub(&l)).and_then(|g| sum(g.0)).is_some_and(|p| p.is_zero()) {
        return format!("。{} と {} が重ならない（{}∩{} = ∅）なら成り立ちます", list[0], list[1], list[0], list[1]);
    }
    let product: Option<Vec<Poly>> = (0..count).map(|a| (0..2).map(|k| if a >> k & 1 == 1 { letter(k) } else { Poly::num(Rat::ONE).sub(&letter(k)) }).try_fold(Poly::num(Rat::ONE), |s, p| s.mul(&p))).collect();
    if product.is_some_and(|w| holds(&w, false)) {
        return format!("。{} と {} が独立なら成り立ちます", list[0], list[1]);
    }
    String::new()
}
