//! 外積の図の中身（文書 40 の EA5）: 行に書いた 2 本・3 本のベクトル、係数、小行列式、1 枚の平面に戻せるか、つかんだ値の書き戻し先。
//!
//! 数・符号・関係式は、全部 `fieldnum::exterior` が返したもの。描き方は `views/exterior/`（ここは置き方も色も決めない）。
//!
//! 書き戻し先（[`Grip`]）は、行の書き方を見分けずに探す: 行（と、その行が使う行）に書いてある数を 1 つずつ別の数に替えて読み直し、
//! ベクトルの成分が 1 つだけ、その数の 1 次式で動けば、その数がその成分のつまみになる。`u=(3,1)`・`u=3e_1+e_2`・縦のベクトル・行列の成分が、同じ道で決まる

use fieldnum::trees::CollectTree as _;
use fieldnum::canonical::Ring;
use fieldnum::exterior::{self as core, Ext, Plane};

use super::read::{definition, Env, Reader, Sheet};
use super::say::Style;
use super::scalar::C;
use super::value::{Elem, Grade, How, Map, Value};
use super::{grades, prepared, pretty, reach, say, value};
use crate::exact::num::{self, Rat};
use crate::expand::screen_name;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

/// 図に出す数 1 つ
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Num {
    /// スライダーの今の値での、正確な値の字。式のままの塊（$\cos t$）があれば空で、描く所が数値にする
    pub text: String,
    /// スライダーの文字のままの、計算エンジンの文
    pub engine: String,
    pub value: f64,
}

/// 行に書いてある数 1 つと、それで動く成分
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Grip {
    /// 数の書いてある行が決める名前（None なら、図の行そのもの）
    pub row: Option<String>,
    /// 行の中の何番目の数か（[`crate::views::Row::numbers_in`] と同じ数え方）
    pub at: usize,
    /// 今の数（前に付いた − も入れて）
    pub value: f64,
    /// 動く成分と、数が 1 増えたときの動き
    pub axis: usize,
    pub rate: f64,
    /// `at` は数の番号でなく、基本のベクトル $e_k$ の番号（書いていない 1 の係数 $u=3e_1+e_2$ の $e_2$。符号も入れた係数を、その前に書く）
    pub basis: bool,
}

/// ベクトル 1 本
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Arm {
    pub name: String,
    pub parts: Vec<Num>,
    pub grips: Vec<Grip>,
    /// 差で書いてあるか（$\gamma(t+h)-\gamma(t)$。間隔で割った値を出す候補）
    pub difference: bool,
}

/// 外積の元と、（あれば）その因子
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Block {
    /// 空間の次元
    pub n: usize,
    /// 次数
    pub k: usize,
    /// 図に出す座標の番号（6 次元までは全部。それより大きいときは、出てくるものだけ）
    pub axes: Vec<usize>,
    pub arms: Vec<Arm>,
    /// 因子が行に書いてあるか（書いていなければ、係数から戻した 1 組）
    pub written: bool,
    /// 係数（[`Block::axes`] の番号の組の、辞書の順に全部。0 も）
    pub coefs: Vec<(Vec<usize>, Num)>,
    /// 係数の 2 乗の和（計算エンジンの文。正確でなければ空）
    pub square: String,
    /// 1 枚の平面に戻せないときの、関係式とその値
    pub mixed: Option<(String, String)>,
}

/// $\Lambda^kA$ の行: もとの行列と、小行列式
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Minors {
    pub name: String,
    pub k: usize,
    pub entries: Vec<Vec<Num>>,
    pub cells: Vec<Vec<Num>>,
    /// 升の行・列の番号の組
    pub rows: Vec<Vec<usize>>,
    pub cols: Vec<Vec<usize>>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Picture {
    Block(Block),
    Minors(Minors),
}

/// 6 つを超える座標は、出てくるものだけを並べる
const ALL_AXES: usize = 6;
/// 小行列式の図に並べる升の数（これより大きい行列の行は、前から成分も並べていない）
const CELLS: usize = 400;

/// 図の字: 短い小数で書ければ小数（つかんで動かした 2.9 を 29/10 にしない）、書けなければ分数
fn shown(q: &Rat) -> String {
    crate::exact::latex::decimal_text(q).filter(|t| t.chars().count() <= 8).map_or_else(|| Style::Plain.rat(q), |t| t.replace('-', "−"))
}

fn number(r: &Reader, c: &C) -> Option<Num> {
    if r.s.named(&[c]).iter().any(|n| !r.sheet.params.contains_key(n)) {
        return None;
    }
    let engine = Style::Engine.coef(&r.s, c);
    let now = r.s.at_sliders(c, r.sheet.params)?;
    match r.s.rational(&now) {
        Some(q) => Some(Num { text: shown(&q), engine, value: q.to_f64().value() }),
        None if r.s.opaque(&now) => Some(Num { text: String::new(), engine, value: f64::NAN }),
        None => None,
    }
}

/// a..b を ∧ で分けた因子の範囲。和・関係のある所には、張る平行四辺形が無い
fn factors(t: &Scan, a: usize, b: usize) -> Option<Vec<(usize, usize)>> {
    let mut cuts = vec![a];
    for k in a..b {
        if t.around(k).iter().all(|o| *o < a) {
            match t.tok(k) {
                Some(Tok::Sym('∧')) => cuts.extend([k, k + 1]),
                Some(Tok::Plus | Tok::Minus | Tok::Rel(_)) if k > a => return None,
                _ => {}
            }
        }
    }
    cuts.push(b);
    let out: Vec<(usize, usize)> = cuts.chunks(2).map(|c| (c[0], c[1])).collect();
    out.iter().all(|c| c.0 < c.1).then_some(out)
}

/// 字句 a..b（`u∧v`・`T(e_1)∧T(e_2)`・`(Λ²T)(e_1∧e_2)`）の因子の、名前・ベクトル・差で書いてあるか
fn written(r: &Reader, t: &Scan, a: usize, b: usize) -> Option<Vec<(String, Elem, bool)>> {
    let vector = |(a, b): (usize, usize)| match r.range(t, a, b, &Env::new()) {
        Ok(Value::Elem(e)) if e.is_degree(1) && !e.dual => Some(e),
        _ => None,
    };
    let text = |(a, b): (usize, usize)| pretty(&t.chars(t.start(a), t.end(b - 1)));
    let minus = |(a, b): (usize, usize)| {
        let (a, b) = grades::unwrapped(t, a, b);
        let depth = t.around(a).len();
        (a + 1..b).any(|k| t.tok(k) == Some(&Tok::Minus) && t.around(k).len() <= depth)
    };
    let (a, b) = grades::unwrapped(t, a, b);
    let whole = factors(t, a, b)?;
    if whole.len() > 1 {
        return whole.into_iter().map(|x| Some((text(x), vector(x)?, minus(x)))).collect();
    }
    // 写像の値: 最後の括弧の中がベクトルの外積
    let open = (a..b).find(|k| t.tok(*k) == Some(&Tok::LParen) && t.close(*k) == Some(b - 1) && *k > a)?;
    let Ok(Value::Map(m)) = r.range(t, a, open, &Env::new()) else { return None };
    let How::Induced(x) = &m.how else { return None };
    let plain = Map::plain(x.clone());
    let inner = factors(t, open + 1, b - 1).filter(|v| v.len() > 1)?;
    let map = (a..open).rev().find_map(|k| if let Some(Tok::Var(v)) = t.tok(k) { Some(screen_name(v)) } else { None }).unwrap_or("T".into());
    inner.into_iter().map(|x| Some((format!("{map}({})", text(x)), plain.apply(&r.s, &vector(x)?).ok()?, false))).collect()
}

/// 行 `line` の字句 a..b の図
pub(super) fn of(r: &Reader, line: &str, t: &Scan, a: usize, b: usize) -> Option<Picture> {
    if r.field.p().is_some() || a >= b {
        return None;
    }
    if let Some(found) = written(r, t, a, b) {
        return block(r, line, a, b, found).map(Picture::Block);
    }
    match r.range(t, a, b, &Env::new()).ok()? {
        Value::Elem(e) => element(r, &e).map(Picture::Block),
        Value::Map(m) => minors(r, &m, t, a, b).map(Picture::Minors),
        _ => None,
    }
}

/// 図に並べる座標: 6 次元までは全部、それより大きければ、出てくる番号だけ
fn axes(n: usize, used: impl Iterator<Item = usize>) -> Vec<usize> {
    if n <= ALL_AXES {
        return (0..n).collect();
    }
    used.collect::<std::collections::BTreeSet<_>>().into_iter().collect()
}

fn coefficients(r: &Reader, x: &Ext<C>, axes: &[usize], k: usize) -> Option<Vec<(Vec<usize>, Num)>> {
    let keys = core::keys(axes.len(), k, value::MANY)?;
    keys.into_iter().map(|i| i.into_iter().map(|j| axes[j]).collect::<Vec<_>>()).map(|i| Some((i.clone(), number(r, &x.at(&r.s.ring, &i))?))).collect()
}

/// スライダーの今の値での、有理数の元（式のままの塊があれば None）
fn at_now(r: &Reader, x: &Ext<C>) -> Option<Ext<Rat>> {
    let terms: Option<Vec<(Vec<usize>, Rat)>> = x.terms.iter().map(|(i, c)| Some((i.clone(), r.s.rational(&r.s.at_sliders(c, r.sheet.params)?)?))).collect();
    let mut out = Ext::zero();
    terms?.into_iter().for_each(|(i, c)| out.put(&r.s.ring.base, i, c));
    Some(out)
}

/// 係数の 2 乗の和（もとの面積・体積の 2 乗）
fn square(r: &Reader, x: &Ext<C>) -> String {
    let base = &r.s.ring.base;
    at_now(r, x).map_or(String::new(), |x| Style::Engine.rat(&x.terms.values().fold(Rat::ZERO, |s, c| base.add(&s, &base.mul(c, c)))))
}

fn block(r: &Reader, line: &str, a: usize, b: usize, found: Vec<(String, Elem, bool)>) -> Option<Block> {
    let k = found.len();
    let top = found.iter().filter_map(|x| x.1.top()).max().map_or(0, |t| t + 1);
    let n = found.iter().find_map(|x| x.1.dim).unwrap_or(0).max(top).max(k);
    if !(k == 2 || k == 3 && n >= 3) {
        return None;
    }
    let ring = &r.s.ring;
    let parts: Vec<Vec<C>> = found.iter().map(|x| x.1.components(&r.s, n)).collect();
    let product = core::product(ring, &parts)?;
    let axes = axes(n, found.iter().flat_map(|x| x.1.x.terms.keys().flatten().copied()));
    let grips = grips(r, line, a, b, &parts, n);
    let arms: Vec<Arm> = found
        .iter()
        .zip(&parts)
        .zip(grips)
        .map(|(((name, _, difference), v), grips)| Some(Arm { name: name.clone(), parts: v.iter().map(|c| number(r, c)).collect::<Option<_>>()?, grips, difference: *difference }))
        .collect::<Option<_>>()?;
    let coefs = coefficients(r, &product, &axes, k)?;
    Some(Block { n, k, axes, arms, written: true, coefs, square: square(r, &product), mixed: None })
}

/// 因子の書いていない 2 次の元（$e_1\wedge e_2+e_1\wedge e_3$）と、4 次元から上の 3 次の元
fn element(r: &Reader, e: &Elem) -> Option<Block> {
    let n = e.dim.unwrap_or(0).max(e.top().map_or(0, |t| t + 1));
    let k = e.x.degree()??;
    // 平面の元は、向きつきの数 1 つなので、値の文だけ
    if e.dual || !(k == 2 && n >= 3 || k == 3 && n >= 4) {
        return None;
    }
    let axes = axes(n, e.x.terms.keys().flatten().copied());
    let coefs = coefficients(r, &e.x, &axes, k)?;
    let mut out = Block { n, k, axes, arms: Vec::new(), written: false, coefs, square: square(r, &e.x), mixed: None };
    let base = &r.s.ring.base;
    let Some(now) = at_now(r, &e.x).filter(|x| !x.is_zero()) else { return Some(out) };
    match core::factors(base, &now, n).ok()?? {
        Plane::Simple { by, along } => {
            // 掛け直して、もとの元に戻る組だけを見せる
            let along: Vec<Vec<Rat>> = along.into_iter().enumerate().map(|(s, v)| if s == 0 { v.iter().map(|c| base.mul(c, &by)).collect() } else { v }).collect();
            if core::product(base, &along)? != now {
                return Some(out);
            }
            let num = |q: &Rat| Num { text: shown(q), engine: Style::Engine.rat(q), value: q.to_f64().value() };
            out.arms = along.iter().zip(["1 本目", "2 本目", "3 本目"]).map(|(v, name)| Arm { name: name.into(), parts: v.iter().map(num).collect(), grips: Vec::new(), difference: false }).collect();
        }
        Plane::Mixed { at } => {
            let first = now.terms.keys().next()?.clone();
            let whole = Ext { terms: now.terms.iter().map(|(i, c)| (i.clone(), r.s.ring.number(c.clone()))).collect_tree() };
            out.mixed = Some(grades::relation(r, &whole, &first, &at, "ξ").unwrap_or_else(|| (format!("{} の係数の関係式", Style::Plain.basis(&at, false)), "0 以外".into())));
        }
    }
    Some(out)
}

/// $\Lambda^kA$ の、もとの行列と小行列式
fn minors(r: &Reader, m: &Map, t: &Scan, a: usize, b: usize) -> Option<Minors> {
    let (How::Induced(x), Grade::K(k)) = (&m.how, m.grade) else { return None };
    let (rows, cols) = (core::keys(x.rows.len(), k, CELLS)?, core::keys(x.cols, k, CELLS)?);
    if k < 2 || rows.is_empty() || cols.is_empty() || rows.len() * cols.len() > CELLS {
        return None;
    }
    let table = m.table(&r.s).ok()??;
    let numbers = |rows: &[Vec<C>]| -> Option<Vec<Vec<Num>>> { rows.iter().map(|v| v.iter().map(|c| number(r, c)).collect()).collect() };
    // Λ^k の後が名前 1 つなら、その名前
    let name = match (t.tok(b - 1), b - a) {
        (Some(Tok::Var(v)), _) if v != super::read::LAMBDA => screen_name(v),
        (Some(Tok::RParen), n) if n > 3 && t.close(b - 3) == Some(b - 1) => pretty(&t.chars(t.start(b - 2), t.end(b - 2))),
        _ => "もとの行列".into(),
    };
    Some(Minors { name, k, entries: numbers(&x.rows)?, cells: numbers(&table.rows)?, rows, cols })
}

/// 数の字を置き換える 2 つの値（1 次式かを、3 点で確かめる）
const TRIES: [&str; 2] = ["90817263", "1234577"];

/// 数 `j` が、足し算・掛け算の中の数か。べき・添字・階乗・Σ や関数の引数の数は、大きな数に替えると計算が終わらなくなるので、試さない
fn plain_factor(s: &Scan, j: usize) -> bool {
    let special = |k: usize| matches!(s.tok(k), Some(Tok::Caret | Tok::Sub | Tok::Op(_) | Tok::Func(_) | Tok::Recip(..)));
    let after = !matches!(s.tok(j + 1), Some(Tok::Caret | Tok::Bang));
    after && !(j > 0 && special(j - 1)) && s.around(j).into_iter().all(|o| (o == 0 || !special(o - 1)) && !s.close(o).is_some_and(|e| matches!(s.tok(e + 1), Some(Tok::Caret | Tok::Bang))))
}

/// 字句 `k` が、基本のベクトル $e_1$・$\mathbf e_1$ か
fn is_basis(s: &Scan, k: usize) -> bool {
    matches!(s.tok(k), Some(Tok::Var(v)) if super::read::unit(v).is_some() || v == "vec_e" && s.tok(k + 1) == Some(&Tok::Sub))
}

/// 前に係数が書いていない（1 か −1 の）基本のベクトルか
fn uncounted(s: &Scan, k: usize) -> bool {
    k == 0 || matches!(s.tok(k - 1), Some(Tok::Plus | Tok::Minus | Tok::LParen | Tok::Rel(Rel::Eq) | Tok::Sym('∧')))
}

/// 因子ごとの、書き戻せる数
fn grips(r: &Reader, line: &str, a: usize, b: usize, parts: &[Vec<C>], n: usize) -> Vec<Vec<Grip>> {
    let mut out = vec![Vec::new(); parts.len()];
    let Some(own) = r.sheet.lines.iter().position(|l| l == line) else { return out };
    let base = &r.s.ring.base;
    // 成分の今の値: 比べるための文（文字の番号は、読むたびに変わる）と、有理数ならその数
    type Now = Vec<(String, Option<Rat>)>;
    let now = |r: &Reader, v: &[C]| -> Option<Now> {
        v.iter().map(|c| r.s.at_sliders(c, r.sheet.params).map(|c| (Style::Engine.coef(&r.s, &c), r.s.rational(&c)))).collect()
    };
    let before: Vec<Option<Now>> = parts.iter().map(|v| now(r, v)).collect();
    let used = reach(r.sheet, line);
    let named = |k: usize| definition(&r.sheet.lines[k]).map(|x| x.0);
    for (k, text) in r.sheet.originals.iter().enumerate() {
        let name = named(k);
        let row = match &name {
            _ if k == own => None,
            // 1 行だけで決まる名前（T(e_1)=… のように何行かで決める名前は、どの行かを名前で言えない）
            Some(m) if used.contains(m) && (0..r.sheet.lines.len()).filter(|j| named(*j).as_ref() == Some(m)).count() == 1 => Some(m.clone()),
            _ => continue,
        };
        let Some(s) = Scan::new(text) else { continue };
        // 書いてある数と、係数の書いていない基本のベクトル（1 を掛けたもの）
        let numbers = (0..s.len_tokens()).filter(|j| matches!(s.tok(*j), Some(Tok::Num(_)))).enumerate().filter(|x| plain_factor(&s, x.1)).map(|(at, j)| (at, j, false));
        let units: Vec<usize> = (0..s.len_tokens()).filter(|j| is_basis(&s, *j)).collect();
        let bare = units.iter().copied().enumerate().filter(|x| uncounted(&s, x.1)).map(|(at, j)| (at, j, true));
        for (at, j, basis) in numbers.chain(bare).collect::<Vec<_>>() {
            // 数字だけを替えて（書いていなければ足して）、ベクトルを読み直す
            let read = |by: &str| -> Option<Vec<Now>> {
                let changed = format!("{}{by}{}", s.chars(0, s.start(j)), s.chars(if basis { s.start(j) } else { s.end(j) }, s.len()));
                let mut lines = r.sheet.originals.clone();
                lines[k] = changed;
                let sheet = Sheet { originals: lines.clone(), ..Sheet::new(prepared(&lines), r.sheet.params) };
                let r = Reader::new(&sheet, r.field, r.dim);
                let t = Scan::new(&sheet.lines[own])?;
                // 図の行に数を足すと、図にする範囲の終わりが 1 字句ずれる
                let b = b + usize::from(basis && k == own && j < b);
                written(&r, &t, a, b)?.iter().map(|x| now(&r, &x.1.components(&r.s, n))).collect()
            };
            let Some(first) = read(TRIES[0]) else { continue };
            // 前の − が数の符号か（書き戻すときに、− ごと書き直す所。web の rewrite.ts の OPENS と同じ）。基本のベクトルの係数は、いつも符号ごと
            let minus = j > 0 && s.tok(j - 1) == Some(&Tok::Minus) && (basis || j == 1 || matches!(s.tok(j - 2), Some(Tok::LParen | Tok::LMat | Tok::Comma | Tok::Semi | Tok::Rel(_) | Tok::Sym('⦃'))));
            let literal = |t: &str| t.parse().ok().and_then(num::rat_of_literal).map(|q| if minus { -q } else { q });
            let old = if basis { "1".to_string() } else { s.chars(s.start(j), s.end(j)) };
            let (Some(x0), Some(x1), Some(x2)) = (literal(&old), literal(TRIES[0]), literal(TRIES[1])) else { continue };
            for (i, old) in before.iter().enumerate() {
                let (Some(old), Some(new)) = (old, first.get(i)) else { continue };
                let moved: Vec<usize> = (0..n).filter(|c| old[*c].0 != new[*c].0).collect();
                let &[axis] = moved.as_slice() else { continue };
                let (Some(y0), Some(y1)) = (&old[axis].1, &new[axis].1) else { continue };
                let rate = base.mul(&(y1.clone() - y0), &(Rat::ONE / (x1.clone() - &x0)));
                let straight = read(TRIES[1]).and_then(|v| v.get(i).cloned()).is_some_and(|v| v[axis].1 == Some(y0.clone() + base.mul(&rate, &(x2.clone() - &x0))));
                if straight && !out[i].iter().any(|g: &Grip| g.axis == axis) {
                    out[i].push(Grip { row: row.clone(), at, value: x0.to_f64().value(), axis, rate: rate.to_f64().value(), basis });
                }
            }
        }
        // 書いていない係数に数を書くと、後ろの数の番号がずれるので、同じ行の e_k の係数は、どれも e_k の番号で言う
        for v in &mut out {
            if !v.iter().any(|g| g.basis && g.row == row) {
                continue;
            }
            for g in v.iter_mut().filter(|g| !g.basis && g.row == row) {
                let Some(j) = (0..s.len_tokens()).filter(|j| matches!(s.tok(*j), Some(Tok::Num(_)))).nth(g.at) else { continue };
                let Some(at) = units.iter().position(|u| *u == j + 1) else { continue };
                // 符号ごとの係数に
                if j > 0 && s.tok(j - 1) == Some(&Tok::Minus) && g.value > 0.0 {
                    (g.value, g.rate) = (-g.value, -g.rate);
                }
                (g.basis, g.at) = (true, at);
            }
        }
    }
    out
}

/// 等式の行の、図にする左辺の範囲
pub(super) fn left(r: &Reader, line: &str, t: &Scan) -> Option<Picture> {
    let k = t.find_outside(|x| *x == Tok::Rel(Rel::Eq))?;
    // 等式の左辺は、因子の書いてある外積だけ（元どうし・行列どうしの等式は、値の文が答え）
    written(r, t, 0, k).filter(|v| v.len() > 1)?;
    of(r, line, t, 0, k)
}

/// 番号の組の字（1 から）
pub(crate) fn plain_basis(key: &[usize]) -> String {
    Style::Plain.basis(key, false)
}

pub(crate) fn below(n: usize) -> String {
    say::below(n)
}

pub(crate) fn raised(n: usize) -> String {
    say::raised(n)
}
