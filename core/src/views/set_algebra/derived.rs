//! 代数から作る代数: 商 $K/I$・直積 $K\times L$・文字の自由な代数 $\operatorname{free}(x,y)$。行 `L=K/I` の右辺か、それだけの行。
//!
//! - 読む所は [`read`]、番号の表を作る所は [`build`]（`algebra/eval.rs` の `table` から呼ばれるので、`L⊨φ`・`ideals(L)`・`L/J` も今の道で動く）
//! - 商の元は類 $[x]$（$x\oplus y\in I$ の仲間）。書くときも `[⦃1⦄]_I`。直積の元は組。自由な代数の元は、文字の式（いちばん短い書き方）
//! - イデアルでない集まり・合同にならない組では作らず、理由と元を言う

use std::rc::Rc;

use fieldnum::congruence::{self, NotIdeal};
use fieldnum::cube::bit;
use fieldnum::finite_algebra::Finite;

use super::figure::{Panel, HIDDEN};
use super::maps::{travel, Look};
use super::set_of_sets::{self, Place};
use super::{family, shown_name, Row};
use crate::algebra::eval::{from_tables, Algebra, Elem};
use crate::eval::Params;
use crate::scene::Scene;

/// 作り方
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Derived {
    /// 割られる代数の名前と、イデアルの文
    Quotient(String, String),
    /// 因子の名前
    Product(Vec<String>),
    /// 文字
    Free(Vec<String>),
}

/// 作った代数の元の、もとの代数での意味
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Made {
    /// もとの代数と、元ごとの類の番号
    Class(Rc<Algebra>, Vec<u32>),
    Pair(Rc<Algebra>, Rc<Algebra>),
    /// 文字と、元ごとの真理値の表（番号 `code` のビット）
    Formula(Vec<String>, Vec<u64>),
}

/// 番号の表を作る自由な代数の、文字の数の上限（元は $2^{2^n}$ 個）
const LETTERS: usize = 3;
/// 直積・商の表を作る元の数の上限
const LARGE: usize = 2048;

/// 右辺の文が、代数から作る代数か（`known` は代数の名前か）
pub(crate) fn read(text: &str, known: &dyn Fn(&str) -> bool) -> Option<Derived> {
    let t = set_of_sets::bare(text);
    if let Some(rest) = t.strip_prefix("{free}") {
        let rest = rest.trim();
        let inner = rest.strip_prefix('(')?.strip_suffix(')')?;
        let letters: Vec<String> = set_of_sets::split(inner, |c| c == ',').into_iter().map(set_of_sets::name_of).collect::<Option<_>>()?;
        let twice = letters.iter().enumerate().any(|(k, l)| letters[..k].contains(l));
        return (!twice).then_some(Derived::Free(letters));
    }
    if let Some((k, i)) = crate::algebra::quotient_sides(t) {
        return known(&k).then_some(Derived::Quotient(k, i));
    }
    let parts = set_of_sets::split(t, |c| c == '×');
    let names: Vec<String> = parts.iter().map(|p| set_of_sets::name_of(p)).collect::<Option<_>>()?;
    (names.len() > 1 && names.iter().all(|n| known(n))).then_some(Derived::Product(names))
}

impl Derived {
    /// 使った名前（変わったら計算し直す）
    pub fn uses(&self) -> Vec<String> {
        match self {
            Derived::Quotient(k, i) => [k.clone()].into_iter().chain(set_of_sets::name_of(i)).collect(),
            Derived::Product(v) => v.clone(),
            Derived::Free(_) => Vec::new(),
        }
    }

    /// 書いた形の文
    pub fn text(&self) -> String {
        match self {
            Derived::Quotient(k, i) => format!("{}/{}", shown_name(k), set_of_sets::quoted(i)),
            Derived::Product(v) => v.iter().map(|k| shown_name(k)).collect::<Vec<_>>().join(" × "),
            Derived::Free(l) => format!("free({})", l.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join(", ")),
        }
    }
}

/// 番号の表を作る
pub(crate) fn build(name: &str, d: &Derived, params: &Params) -> Result<Algebra, String> {
    let (elems, f, made) = match d {
        Derived::Quotient(k, i) => quotient(k, i, params)?,
        Derived::Product(v) => {
            let mut out = family::finite(&v[0], params)?;
            let mut last = None;
            for n in &v[1..] {
                let b = family::finite(n, params)?;
                let one = product(&out, &b)?;
                last = Some(one.clone());
                out = Rc::new(finished("", one));
            }
            last.ok_or("直積の因子がありません")?
        }
        Derived::Free(l) => free(l)?,
    };
    Ok(finished(name, (elems, f, made)))
}

type Parts = (Vec<Elem>, Finite, Made);

fn finished(name: &str, (elems, f, made): Parts) -> Algebra {
    let a = from_tables(name, elems, f);
    // 群どうしの直積は、群
    let (single, sign) = match &made {
        Made::Pair(p, q) if p.single => (true, if p.sign == q.sign { p.sign } else { '∘' }),
        _ => (false, a.sign),
    };
    Algebra { made: Some(made), single, sign, ..a }
}

/// イデアルでない理由の文
pub(super) fn not_ideal(a: &Algebra, set: &str, why: NotIdeal) -> String {
    let t = |k: u32| a.text(k);
    let why = match why {
        NotIdeal::NoZero => format!("0（{}）が入っていません", a.finite.as_ref().and_then(|f| f.zero).map_or(String::new(), t)),
        NotIdeal::Join(x, y) => format!("{} と {} は入るのに、{} ∨ {} が入っていません", t(x), t(y), t(x), t(y)),
        NotIdeal::Down(x, y) => format!("{} は入るのに、その下の {} が入っていません", t(x), t(y)),
    };
    format!("{set} は代数 {} のイデアルではないので、割れません（{why}）", shown_name(&a.name))
}

fn quotient(k: &str, i: &str, params: &Params) -> Result<Parts, String> {
    let a = family::finite(k, params)?;
    family::lattice(&a)?;
    let Some(f) = &a.finite else { return Err(String::new()) };
    let set = set_of_sets::value_of(i)?;
    set_of_sets::name_of(i).iter().for_each(|n| crate::expand::note_used(n));
    let ideal = family::indices(&a, &set)?;
    let shown = set_of_sets::quoted(i);
    let zero = f.zero.ok_or_else(|| format!("代数 {} の 0 が決まっていません", shown_name(k)))?;
    if let Some(why) = congruence::not_ideal(f, &ideal, zero) {
        return Err(not_ideal(&a, &shown, why));
    }
    let of = match congruence::cosets(f, &ideal) {
        None => return Err(format!("代数 {} の ¬ が決まっていないので、x ⊕ y ∈ {shown} の類に分けられません", shown_name(k))),
        Some(Err(_)) => return Err(format!("x ⊕ y ∈ {shown} が同値関係にならないので、割れません（代数 {} がブール代数でないため）", shown_name(k))),
        Some(Ok(of)) => of,
    };
    let q = congruence::quotient(f, &of).map_err(|c| {
        let (x, y) = (a.text(c.a), a.text(c.b));
        let what = if c.sign == '¬' { format!("¬{x} と ¬{y}") } else { format!("{x} {0} {1} と {y} {0} {1}", c.sign, a.text(c.c)) };
        format!("{x} と {y} は同じ類なのに、{what} が違う類になるので、商の演算が決まりません")
    })?;
    // 類は、いちばん先の元で書く
    let elems = (0..q.n as u32).map(|c| Elem::Tag(format!("[{}]", a.text(of.iter().position(|x| *x == c).unwrap_or(0) as u32)))).collect();
    Ok((elems, q, Made::Class(a.clone(), of)))
}

fn product(a: &Rc<Algebra>, b: &Rc<Algebra>) -> Result<Parts, String> {
    let (Some(f), Some(g)) = (&a.finite, &b.finite) else { return Err(String::new()) };
    if a.single != b.single {
        return Err("∧・∨ のある代数と、演算 1 つの構造の直積は作れません".into());
    }
    let n = f.n * g.n;
    if n > LARGE {
        return Err(format!("直積の元が {} × {} = {n} 個あるので、演算の表を作れません（{LARGE} 個まで）", f.n, g.n));
    }
    // 数どうし・数の組どうしなら、数の組
    let numbers = |e: &Elem| match e {
        Elem::Num(v) => Some(vec![v.clone()]),
        Elem::Tuple(v) => Some(v.clone()),
        _ => None,
    };
    let bare = |t: String| t.strip_prefix('(').and_then(|t| t.strip_suffix(')')).map(String::from).unwrap_or(t);
    let join = |(j, x): (usize, &Elem), (k, y): (usize, &Elem)| match (numbers(x), numbers(y)) {
        (Some(p), Some(q)) => Elem::Tuple(p.into_iter().chain(q).collect()),
        _ => {
            // 3 つの因子でも、括弧は 1 重に
            let left = if matches!(a.made, Some(Made::Pair(..))) { bare(a.text(j as u32)) } else { a.text(j as u32) };
            Elem::Tag(format!("({left}, {})", b.text(k as u32)))
        }
    };
    let elems = a.elems.iter().enumerate().flat_map(|x| b.elems.iter().enumerate().map(move |y| (x, y))).map(|(x, y)| join(x, y)).collect();
    Ok((elems, congruence::product(f, g), Made::Pair(a.clone(), b.clone())))
}

/// $n$ 個の文字の自由な代数: 真理値の表の全部 $2^{2^n}$ 個。∧・∨・¬ は頂点ごと
fn free(letters: &[String]) -> Result<Parts, String> {
    let n = letters.len();
    if n > LETTERS {
        return Err(format!("文字が {n} 個の自由な代数の元は 2^{} 個あるので、演算の表は作れません（{LETTERS} 文字まで）", 1u64 << n.min(60)));
    }
    let corners = 1usize << n;
    let size = 1usize << corners;
    let whole = size as u64 - 1;
    // 1 になる頂点の少ない順
    let mut tables: Vec<u64> = (0..size as u64).collect();
    tables.sort_by_key(|t| (t.count_ones(), t.reverse_bits() ^ u64::MAX));
    let mut at = vec![0u32; size];
    tables.iter().enumerate().for_each(|(k, t)| at[*t as usize] = k as u32);
    let binary = |op: &dyn Fn(u64, u64) -> u64| tables.iter().flat_map(|a| tables.iter().map(|b| at[op(*a, *b) as usize]).collect::<Vec<_>>()).collect::<Vec<u32>>();
    let (zero, one) = (at[0], at[whole as usize]);
    let f = Finite {
        n: size,
        meet: binary(&|a, b| a & b),
        join: binary(&|a, b| a | b),
        not: Some(tables.iter().map(|a| at[(whole & !a) as usize]).collect()),
        imp: Some(binary(&|a, b| (whole & !a) | b)),
        zero: Some(zero),
        one: Some(one),
        designated: (0..size as u32).map(|k| k == one).collect(),
    };
    let names: Vec<String> = letters.iter().map(|l| crate::expand::screen_name(l)).collect();
    let texts = shortest(&names);
    // 文字 1 つの元は、書いたままの名前で引ける
    let elems = tables
        .iter()
        .map(|t| match (0..n).find(|&k| generator(n, k) == *t) {
            Some(k) => Elem::Tag(letters[k].clone()),
            None => Elem::Tag(texts[*t as usize].clone()),
        })
        .collect();
    Ok((elems, f, Made::Formula(letters.to_vec(), tables)))
}

/// 文字 `k` の真理値の表（番号のビットは頂点の番号。先頭の文字が頂点の番号の最上位）
fn generator(n: usize, k: usize) -> u64 {
    (0..1usize << n).filter(|v| v & bit(n, k) != 0).fold(0, |m, v| m | 1 << v)
}

/// 真理値の表ごとの、いちばん短い式（∧・∨・⊕・¬。表の番号の順）
fn shortest(names: &[String]) -> Vec<String> {
    let n = names.len();
    let size = 1usize << (1usize << n);
    let whole = size as u64 - 1;
    // (長さ, 式, 全体が 1 つのまとまりか)
    let mut best: Vec<Option<(usize, String, bool)>> = vec![None; size];
    best[0] = Some((1, "0".into(), true));
    best[whole as usize] = Some((1, "1".into(), true));
    for (k, name) in names.iter().enumerate() {
        best[generator(n, k) as usize] = Some((1, name.clone(), true));
    }
    let part = |b: &(usize, String, bool)| if b.2 { b.1.clone() } else { format!("({})", b.1) };
    let mut changed = true;
    while changed {
        changed = false;
        let known: Vec<(u64, (usize, String, bool))> = best.iter().enumerate().filter_map(|(k, b)| Some((k as u64, b.clone()?))).collect();
        let mut put = |t: u64, len: usize, text: &dyn Fn() -> String, unit: bool| {
            let old = &mut best[t as usize];
            if old.as_ref().is_none_or(|o| len < o.0) {
                *old = Some((len, text(), unit));
                changed = true;
            }
        };
        for (a, x) in &known {
            let brackets = |b: &(usize, String, bool)| b.0 + if b.2 { 0 } else { 2 };
            put(whole & !a, brackets(x) + 1, &|| format!("¬{}", part(x)), true);
            for (b, y) in known.iter().filter(|(b, _)| b > a) {
                let len = brackets(x) + brackets(y) + 1;
                // 並べる順は、文字の順
                let (x, y) = if part(y) < part(x) { (y, x) } else { (x, y) };
                for (t, sign) in [(a & b, '∧'), (a | b, '∨'), (a ^ b, '⊕')] {
                    put(t, len, &|| format!("{}{sign}{}", part(x), part(y)), false);
                }
            }
        }
    }
    best.into_iter().map(|b| b.map_or(String::new(), |b| b.1)).collect()
}

/// 書いた元 `[⦃1⦄]_I`・`(⦃1⦄,2)`・式 の番号
pub(crate) fn element(made: &Made, text: &str, params: &Params) -> Option<u32> {
    let t = text.trim();
    match made {
        Made::Class(base, of) => {
            let inner = ["@class(", "@gauss(", "["].iter().find_map(|h| t.strip_prefix(h))?;
            let inner = inner.strip_suffix(')').or_else(|| inner.strip_suffix(']'))?;
            let first = set_of_sets::split(inner, |c| c == ',');
            // @class([x],I)・@class(x,I)
            let x = first.first()?.trim();
            let x = x.strip_prefix('[').and_then(|x| x.strip_suffix(']')).unwrap_or(x);
            base.element(x, params).map(|k| of[k as usize])
        }
        Made::Pair(a, b) => {
            let inner = t.strip_prefix('(')?.strip_suffix(')')?;
            let parts = set_of_sets::split(inner, |c| c == ',');
            let (last, first) = parts.split_last()?;
            let left = if first.len() == 1 { first[0].to_string() } else { format!("({})", first.join(",")) };
            Some(a.element(&left, params)? * b.elems.len() as u32 + b.element(last, params)?)
        }
        Made::Formula(..) => None,
    }
}

// ---------------------------------------------------------------------------
// 絵
// ---------------------------------------------------------------------------

/// 自由な代数の、表を作らない大きさの行（個数と、段ごとの帯の図）
pub(super) fn large_free(row: &Row, letters: &[String]) -> Result<Option<Scene>, String> {
    let n = letters.len();
    if n <= 2 {
        return Ok(None);
    }
    // {0,1}ⁿ の部分集合の全部と同じ形
    if n > 6 {
        return Err(format!("文字が {n} 個の自由な代数は、大きすぎて描けません（6 文字まで）"));
    }
    let corners = (0..1usize << n).map(|c| set_of_sets::Item::Point((0..n).map(|k| crate::views::setmath::Num::whole(i32::from(c & bit(n, k) != 0))).collect())).collect();
    let set = set_of_sets::Set::Power(Rc::new(set_of_sets::Set::of(corners)));
    let mut s = set_of_sets::picture(row, &set)?;
    s.kind = format!("自由な代数 {}（元 2^{} 個）", Derived::Free(letters.to_vec()).text(), 1u64 << n);
    s.notes.clear();
    s.note(format!("下から k 段目は、2^{n} = {} 通りの真理値のうち、値が 1 になるのが k 通りの式の全部", 1u64 << n));
    if n > LETTERS {
        s.note(format!("元が多いので、演算の表は作りません（{LETTERS} 文字までなら、free の代数で ⊨ を調べられます）"));
    }
    Ok(Some(s))
}

/// 商の行: 左にもとの代数（類ごとの色）、右に類を 1 点にした代数。▶ で、元が自分の類へ動く
fn quotient_picture(row: &Row, q: &Algebra, base: &Algebra, of: &[u32]) -> Result<Scene, String> {
    let class = |c: u32| format!("{{{}}}", (0..of.len()).filter(|k| of[*k] == c).map(|k| base.text(k as u32)).collect::<Vec<_>>().join(", "));
    // たたいた元の類（はじめは 0 の類）
    let picked = row.settings.text("picked").and_then(|t| t.trim().parse::<usize>().ok()).filter(|k| *k < of.len()).unwrap_or(0);
    let left = (0..of.len() as u32).filter(|k| of[*k as usize] == of[picked]).collect();
    let mut s = Scene::default();
    s.note(format!("● は、{} と同じ類 {} = {}。元をたたくと、その類になる。▶ で、類が 1 点にまとまる", base.text(picked as u32), q.text(of[picked]), class(of[picked])));
    travel(row, &mut s, base, q, of, &Look { left, right: vec![of[picked]], pick: "picked", titles: [shown_name(&base.name), shown_name(&q.name)] })?;
    Ok(s)
}

/// 代数の行 `L=K/I`・`K×L`・`free(x,y)` の、種類の文に足す字と、絵（None なら演算表）
pub(super) fn picture(row: &Row, a: &Algebra) -> Result<Option<Scene>, String> {
    if row.settings.text("draw").is_some_and(|d| d != "hasse") {
        return Ok(None);
    }
    let Some(f) = &a.finite else { return Ok(None) };
    let mut s = match &a.made {
        None => return Ok(None),
        Some(_) if a.single => return Ok(None),
        Some(Made::Class(base, of)) => quotient_picture(row, a, base, of)?,
        Some(Made::Formula(letters, _)) if letters.len() > 2 => return large_free(row, letters),
        Some(made) => {
            if congruence::not_lattice(f).is_some() || f.n > super::figure::MOST {
                return Ok(None);
            }
            let mut s = Scene::default();
            let place = Place::new(row, &mut s);
            let texts: Vec<String> = (0..f.n as u32).map(|k| a.text(k)).collect();
            let panel = Panel::new(&place, f, texts.clone(), place.frame)?;
            panel.lines(&mut s);
            let letter = |k: usize| matches!(made, Made::Formula(l, _) if matches!(&a.elems[k], Elem::Tag(t) if l.contains(t)));
            panel.marks(&mut s, &|k| (letter(k), 0), &texts, "");
            if panel.labels(&place, &mut s, &|_| false) {
                s.note(HIDDEN);
            }
            if matches!(made, Made::Formula(..)) {
                s.note("● が文字。線の下の式が成り立てば、いつも上の式も成り立つ");
            }
            s
        }
    };
    match &a.made {
        Some(Made::Class(base, of)) => {
            let size = of.iter().filter(|c| **c == of[0]).count();
            let same = (0..f.n as u32).all(|c| of.iter().filter(|x| **x == c).count() == size);
            if same {
                s.notes.insert(0, format!("代数 {} の {} 個の元が、{} 個の類に分かれる（どれも {size} 元）", shown_name(&base.name), of.len(), f.n));
            }
        }
        Some(Made::Formula(..)) => s.note("文字のあいだに決まりごとが無いので、ここで成り立つ等式は、どのブール代数でも成り立つ"),
        _ => {}
    }
    Ok(Some(s))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_formulas() {
        let t = shortest(&["x".into(), "y".into()]);
        // 頂点の番号は xy = 00, 01, 10, 11 の順のビット
        assert_eq!((t[0].as_str(), t[15].as_str(), t[0b1100].as_str(), t[0b1010].as_str()), ("0", "1", "x", "y"));
        assert_eq!((t[0b1000].as_str(), t[0b0110].as_str(), t[0b0011].as_str()), ("x∧y", "x⊕y", "¬x"));
        assert!(t.iter().all(|s| !s.is_empty()));
        // 3 文字の 256 個も全部
        assert!(shortest(&["p".into(), "q".into(), "r".into()]).iter().all(|s| !s.is_empty()));
    }

    #[test]
    fn free_algebras() {
        for (n, size) in [(0usize, 2usize), (1, 4), (2, 16), (3, 256)] {
            let letters: Vec<String> = ["x", "y", "z"][..n].iter().map(|s| s.to_string()).collect();
            let (elems, f, _) = free(&letters).unwrap();
            assert_eq!((elems.len(), f.n), (size, size));
            assert_eq!(congruence::not_lattice(&f), None);
            assert_eq!(congruence::atoms(&f).len(), 1 << n);
        }
        assert!(free(&["a", "b", "c", "d"].map(String::from)).is_err());
    }
}
