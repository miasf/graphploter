//! キュムラント $\kappa_k(X)$・$\kappa(X,Y,Z)$: $\ln E[e^{tX}]$ の係数。命令 `@cumulant(次数,量)`・`@cumulantof(量,…)`
//!
//! | 書き方（届く文） | 命令 |
//! |---|---|
//! | `{kappa}_3(X)`・`{kappa}_(k)(X)` | `@cumulant(3,X)`・`@cumulant(k,X)` |
//! | `{kappa} (X,Y,Z)`・`{Cum} (X,Y,Z)`・`{kappa}_3(X,Y,Z)` | `@cumulantof(X,Y,Z)` |
//! | `{kappa}_(2,1)(X,Y)` | `@cumulantof(X,X,Y)` |
//!
//! 直すのは、括弧の中に決めた乱数があって、$\kappa$ を利用者がほかに決めていないときだけ（曲率の $\kappa(t)$ などはそのまま）。
//!
//! # 値
//!
//! 定義 $\ln E[e^{\sum t_iX_i}]=\sum\kappa_a\,t^a/a!$ から、指数の並び $a$ ごとに
//! $$\kappa_a=m_a-\sum_{0<b<a}\binom{a-e_f}{b-e_f}\kappa_b\,m_{a-b}\qquad(f\text{ は }a\text{ の初めの 0 でない番号。}b_f\ge1)$$
//! （[`cumulants`]。$m_a=E[\prod X_i^{a_i}]$）。2 次からはずらしても変わらないので、平均を引いた量のモーメントを使い、桁落ちを防ぐ。
//!
//! 1. 独立な乱数の 1 次式だけなら、乱数ごとのキュムラント（[`law_cumulants`]）の和
//! 2. ほかはモーメントから（分布の式・和・積分 [`super::moments`]）
//! 3. どれもできなければ標本から（± つき。[`super::Statistic::Cumulant`]）
//!
//! モーメントが有限でなければ、キュムラントは無いと断る（標本の数を答えにしない）

use super::expect::{Failure, How, Terms};
use super::moments::{reached, together, Reached};
use crate::views::matching;
use super::*;
use crate::groebner::Rat;
use crate::linalg::rational_value;

/// 量の種類の数の上限ではなく、[`Statistic`] に入れられる種類の数（これより多いと、標本からは求めない）
pub(super) const KINDS: usize = 8;
/// 文字の次数 $\kappa_k$ の表に並べる次数
const LISTED: usize = 12;

// ---------------------------------------------------------------------------
// 書き方
// ---------------------------------------------------------------------------

const HEADS: [(&str, &str); 6] = [("{kappa}", "kappa"), ("kappa", "kappa"), ("{Cum}", "Cum"), ("{cum}", "cum"), ("Cum", "Cum"), ("cum", "cum")];

/// 文が `{kappa}_3(…)`・`{Cum} (…)` で始まるか（添字は、数か文字 1 つか括弧）
pub(super) fn leads(text: &str) -> bool {
    HEADS.iter().filter_map(|h| text.strip_prefix(h.0)).any(|rest| {
        let rest = match rest.strip_prefix("_(") {
            Some(r) => r.split_once(')').map_or("", |p| p.1),
            None => rest.strip_prefix('_').map_or(rest, |r| r.trim_start_matches(|c: char| c.is_alphanumeric())),
        };
        rest.trim_start().starts_with(['(', '['])
    })
}

/// 位置 `k` から始まる `{kappa}_3(X)` などを、命令の文と次の位置に
pub(super) fn spelled(chars: &[char], k: usize, claims: &crate::views::Claims, taken: &dyn Fn(&str) -> bool, own: &dyn Fn(&str) -> String) -> Option<(String, usize)> {
    if !matches!(chars.get(k), Some('{' | 'k' | 'C' | 'c')) {
        return None;
    }
    let starts = |t: &str| t.chars().enumerate().all(|(j, c)| chars.get(k + j) == Some(&c));
    let (text, name) = HEADS.iter().find(|h| starts(h.0))?;
    if text.starts_with(char::is_alphabetic) && k > 0 && (chars[k - 1].is_alphanumeric() || matches!(chars[k - 1], '_' | '{' | '@')) || taken(name) {
        return None;
    }
    let mut at = k + text.chars().count();
    let mut order: Option<String> = None;
    if chars.get(at) == Some(&'_') {
        if chars.get(at + 1) == Some(&'(') {
            let end = matching(chars, at + 1)?;
            order = Some(chars[at + 2..end].iter().collect());
            at = end + 1;
        } else {
            let digits: String = chars[at + 1..].iter().take_while(|c| c.is_ascii_digit()).collect();
            let word = if digits.is_empty() { chars.get(at + 1).filter(|c| c.is_alphabetic())?.to_string() } else { digits };
            at += 1 + word.chars().count();
            order = Some(word);
        }
    }
    while chars.get(at) == Some(&' ') {
        at += 1;
    }
    if !matches!(chars.get(at), Some('(' | '[')) {
        return None;
    }
    let end = matching(chars, at)?;
    let inner: String = chars[at + 1..end].iter().collect();
    // 条件つきのキュムラントは、まだ読まない（命令の中で断る）
    let items: Vec<String> = split_args(&inner)?.into_iter().map(|a| own(&a.text)).collect();
    if items.is_empty() || !mentions(&inner, claims) {
        return None;
    }
    let call = match (&order, items.as_slice()) {
        (Some(n), [one]) => format!(" @cumulant({n},{one})"),
        (None, all) => format!(" @cumulantof({})", all.join(",")),
        (Some(n), all) => {
            let list: Vec<usize> = split_args(n)?.iter().map(|a| a.text.parse().ok()).collect::<Option<_>>()?;
            if list == [all.len()] {
                format!(" @cumulantof({})", all.join(","))
            } else if list.len() == all.len() && list.iter().sum::<usize>() > 0 {
                let each: Vec<String> = list.iter().zip(all).flat_map(|(n, t)| std::iter::repeat_n(t.clone(), *n)).collect();
                format!(" @cumulantof({})", each.join(","))
            } else {
                // 次数と量の数が合わない（κ_3(X, X)）: 命令の側で、書き方を言う
                format!(" @cumulant({n},{})", all.join(","))
            }
        }
    };
    Some((call, end + 1))
}

// ---------------------------------------------------------------------------
// モーメントとキュムラントの行き来
// ---------------------------------------------------------------------------

fn choose(n: u32, k: u32) -> f64 {
    (0..k).fold(1.0, |c, j| c * f64::from(n - j) / f64::from(j + 1)).round()
}

/// 指数の並び（混ざった進法の番号の順。部分は必ず先に出る）
pub(super) fn exponents(top: &[u8]) -> Vec<Vec<u32>> {
    let size: usize = top.iter().map(|t| *t as usize + 1).product();
    (0..size)
        .map(|mut c| {
            top.iter()
                .map(|t| {
                    let d = c % (*t as usize + 1);
                    c /= *t as usize + 1;
                    d as u32
                })
                .collect()
        })
        .collect()
}

/// 並び `a` を作る式の、(係数, 引くキュムラントの番号 b, 掛けるモーメントの番号 a − b) の全部
fn pieces(top: &[u8], all: &[Vec<u32>], code: usize) -> Vec<(f64, usize, usize)> {
    let a = &all[code];
    let Some(first) = a.iter().position(|v| *v > 0) else { return Vec::new() };
    let mut step = vec![1usize; top.len()];
    for j in 1..top.len() {
        step[j] = step[j - 1] * (top[j - 1] as usize + 1);
    }
    (1..code)
        .filter(|&b| all[b][first] > 0 && all[b].iter().zip(a).all(|(p, q)| p <= q))
        .map(|b| {
            let c: f64 = a.iter().zip(&all[b]).enumerate().map(|(j, (p, q))| if j == first { choose(p - 1, q - 1) } else { choose(*p, *q) }).product();
            (c, b, code - b)
        })
        .collect()
}

/// モーメントの並び（番号は [`exponents`] の順）から、キュムラントの並び。2 つ目は、打ち消し合う前の大きさ
pub(super) fn cumulants(top: &[u8], m: &[f64]) -> Vec<(f64, f64)> {
    let all = exponents(top);
    let mut out: Vec<(f64, f64)> = vec![(0.0, 0.0); all.len()];
    for code in 1..all.len() {
        let (mut v, mut size) = (m[code], m[code].abs());
        for (c, b, rest) in pieces(top, &all, code) {
            v -= c * out[b].0 * m[rest];
            size += (c * out[b].0 * m[rest]).abs();
        }
        out[code] = (v, size);
    }
    out
}

/// （テストで行き来を確かめる）1 つの量の、キュムラント $\kappa_1,\dots$ から、モーメント $m_0,\dots$
#[cfg(test)]
fn from_cumulants(k: &[f64]) -> Vec<f64> {
    let mut m = vec![1.0];
    for n in 1..=k.len() {
        m.push((1..=n).map(|j| choose(n as u32 - 1, j as u32 - 1) * k[j - 1] * m[n - j]).sum());
    }
    m
}

/// 名前のある分布の $\kappa_1,\dots,\kappa_n$（式で分かるものだけ）
pub(super) fn law_cumulants(node: &Expr, n: usize) -> Option<Vec<f64>> {
    let (law, _) = law_of_node(node)?;
    let factorial = |k: usize| (1..=k).map(|v| v as f64).product::<f64>();
    let of = |f: &dyn Fn(usize) -> f64| Some((1..=n).map(f).collect());
    match law {
        Dist::Normal { mean, var } => of(&|k| match k {
            1 => mean,
            2 => var,
            _ => 0.0,
        }),
        Dist::Exp { rate } => of(&|k| factorial(k - 1) / rate.powi(k as i32)),
        Dist::Gamma { k: shape, theta } => of(&|k| shape * factorial(k - 1) * theta.powi(k as i32)),
        Dist::Poisson { rate } => of(&|_| rate),
        Dist::Uniform { a, b } => of(&|k| match k {
            1 => 0.5 * (a + b),
            k => crate::exact::num::bernoulli(k).to_f64().value() / k as f64 * (b - a).powi(k as i32),
        }),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 値
// ---------------------------------------------------------------------------

/// 同じ量をまとめた、量と重なりの数
pub(super) fn grouped(parts: &[Expr]) -> (Vec<Expr>, Vec<u8>) {
    let (mut kinds, mut top): (Vec<Expr>, Vec<u8>) = (Vec::new(), Vec::new());
    for p in parts {
        match kinds.iter().position(|k| k == p) {
            Some(j) => top[j] = top[j].saturating_add(1),
            None => {
                kinds.push(p.clone());
                top.push(1);
            }
        }
    }
    (kinds, top)
}

/// 積 $\prod X_i^{a_i}$
fn product(kinds: &[Expr], a: &[u32]) -> Expr {
    kinds.iter().zip(a).filter(|p| *p.1 > 0).map(|(e, k)| if *k == 1 { e.clone() } else { bin(BinOp::Pow, e.clone(), num(f64::from(*k))) }).reduce(mul).unwrap_or(num(1.0))
}

/// 独立な乱数の 1 次式だけのとき: 乱数ごとのキュムラント × 係数の積の和。モーメントの無い乱数があれば [`Failure::Endless`]
fn straight(kinds: &[Expr], top: &[u8], params: &Params) -> Option<Result<(f64, How), Failure>> {
    let lines = kinds.iter().map(|e| linear(e, params, &is_draw)).collect::<Option<Vec<_>>>()?;
    let mut nodes: Vec<Expr> = Vec::new();
    for (n, _) in lines.iter().flat_map(|l| &l.terms) {
        if !nodes.contains(n) {
            nodes.push(n.clone());
        }
    }
    let order: usize = top.iter().map(|t| *t as usize).sum();
    let (mut out, mut how) = (0.0, How::Sum);
    for n in &nodes {
        let slope = |l: &Linear| l.terms.iter().find(|t| t.0 == *n).map_or(0.0, |t| t.1);
        let own: usize = lines.iter().zip(top).filter(|(l, _)| slope(l) != 0.0).map(|(_, t)| *t as usize).sum();
        let k = match law_cumulants(n, own) {
            Some(k) => k,
            None => {
                let (Expr::Num(mean), _) = moments(n)? else { return None };
                if !mean.is_finite() {
                    return Some(Err(Failure::Endless));
                }
                let mut m = vec![1.0, 0.0];
                let mut t = Terms::new(None, params);
                for j in 2..=own {
                    match t.total(&bin(BinOp::Pow, sub(n.clone(), num(mean)), num(j as f64))) {
                        Ok(v) => m.push(v),
                        Err(Failure::Endless) => return Some(Err(Failure::Endless)),
                        Err(_) => return None,
                    }
                }
                how = if t.how() > how { t.how() } else { how };
                m.truncate(own + 1);
                let mut k: Vec<f64> = cumulants(&[own as u8], &m).iter().skip(1).map(|v| if v.0.abs() <= 1e-14 * v.1 { 0.0 } else { v.0 }).collect();
                k[0] = mean;
                k
            }
        };
        if own == order {
            out += k[order - 1] * lines.iter().zip(top).map(|(l, t)| slope(l).powi(i32::from(*t))).product::<f64>();
        }
    }
    Some(Ok((out, how)))
}

/// 係数に文字の残った、独立な乱数の 1 次式のキュムラント
fn lettered(parts: &[Expr], params: &Params) -> Option<Expr> {
    let lines = parts.iter().map(generating::slopes).collect::<Option<Vec<_>>>()?;
    let mut nodes: Vec<Expr> = Vec::new();
    for (n, _) in lines.iter().flat_map(|l| &l.1) {
        if !nodes.contains(n) {
            nodes.push(n.clone());
        }
    }
    let mut out = num(0.0);
    for n in &nodes {
        let own = lines.iter().map(|l| l.1.iter().find(|t| t.0 == *n).map(|t| t.1.clone())).collect::<Option<Vec<_>>>();
        let Some(own) = own else { continue };
        let Ok(Reached::Value(k, _)) = exact(&vec![n.clone(); parts.len()], params) else { return None };
        if k != 0.0 {
            out = add(out, own.into_iter().fold(num(k), mul));
        }
    }
    if parts.len() == 1 {
        out = add(lines[0].0.clone(), out);
    }
    Some(out)
}

/// 標本でないキュムラント
pub(super) fn exact(parts: &[Expr], params: &Params) -> Result<Reached, String> {
    if let [one] = parts {
        return reached(one, None, Statistic::Mean, params);
    }
    let (kinds, top) = grouped(parts);
    match straight(&kinds, &top, params) {
        Some(Ok((v, how))) => return Ok(Reached::Value(v, how)),
        Some(Err(_)) => return Ok(Reached::Endless),
        None => {}
    }
    if let [a, b] = parts {
        return together(a, b, params);
    }
    let mut how = How::Sum;
    let mut off = Vec::new();
    for e in &kinds {
        match reached(e, None, Statistic::Mean, params)? {
            Reached::Value(m, h) => {
                how = if h > how { h } else { how };
                off.push(if m == 0.0 { e.clone() } else { sub(e.clone(), num(m)) });
            }
            other => return Ok(other),
        }
    }
    let mut m = Vec::new();
    for a in exponents(&top) {
        m.push(match a.iter().sum::<u32>() {
            0 => 1.0,
            1 => 0.0,
            _ => match reached(&product(&off, &a), None, Statistic::Mean, params)? {
                Reached::Value(v, h) => {
                    how = if h > how { h } else { how };
                    v
                }
                other => return Ok(other),
            },
        });
    }
    let (v, size) = cumulants(&top, &m).pop().unwrap_or((0.0, 0.0));
    Ok(Reached::Value(if v.abs() <= 1e-13 * size { 0.0 } else { v }, how))
}

/// 標本からのキュムラント（列は、違う量ごと）
pub(super) fn sampled(top: &[u8], columns: &[Vec<f64>]) -> f64 {
    let (m, _) = sample_moments(top, columns);
    let k = cumulants(top, &m).pop().map_or(f64::NAN, |v| v.0);
    // 1 次だけは、ずらした平均を戻す
    if top.iter().map(|t| *t as usize).sum::<usize>() == 1 { columns[0].iter().sum::<f64>() / columns[0].len() as f64 } else { k }
}

/// 平均を引いた標本の、指数の並びごとの積の平均と、標本ごとの積
fn sample_moments(top: &[u8], columns: &[Vec<f64>]) -> (Vec<f64>, Vec<Vec<f64>>) {
    let n = columns[0].len();
    let off: Vec<Vec<f64>> = columns
        .iter()
        .map(|c| {
            let m = c.iter().sum::<f64>() / n as f64;
            c.iter().map(|v| v - m).collect()
        })
        .collect();
    let each: Vec<Vec<f64>> = exponents(top).iter().map(|a| (0..n).map(|j| a.iter().zip(&off).map(|(k, c)| c[j].powi(*k as i32)).product()).collect()).collect();
    (each.iter().map(|c: &Vec<f64>| c.iter().sum::<f64>() / n as f64).collect(), each)
}

/// 標本 1 つごとの寄与（[`super::influence`]）: 上の式を、モーメントで微分したもの
pub(super) fn influence(top: &[u8], columns: &[Vec<f64>]) -> Vec<f64> {
    let n = columns[0].len();
    let (m, each) = sample_moments(top, columns);
    let k = cumulants(top, &m);
    let all = exponents(top);
    let mut moved: Vec<Vec<f64>> = vec![vec![0.0; n]];
    for code in 1..all.len() {
        let mut d: Vec<f64> = each[code].iter().map(|v| v - m[code]).collect();
        for (c, b, rest) in pieces(top, &all, code) {
            for (j, d) in d.iter_mut().enumerate() {
                *d -= c * (moved[b][j] * m[rest] + k[b].0 * (each[rest][j] - m[rest]));
            }
        }
        moved.push(d);
    }
    moved.pop().unwrap_or_default()
}

fn title(n: usize) -> String {
    let low: String = n.to_string().chars().map(|c| char::from_u32('₀' as u32 + c.to_digit(10).unwrap_or(0)).unwrap_or('?')).collect();
    format!("κ{low}")
}

fn value(x: &mut Expander, parts: Vec<Expr>) -> Result<Val, String> {
    let n = parts.len();
    if parts.iter().any(|p| matches!(p, Expr::Tuple(_) | Expr::List(..))) {
        return Err("キュムラント κ の中は、数 1 つの量にしてください（点なら成分ごとに書く）".into());
    }
    if parts.iter().any(|p| !free_vars(p, x.params).is_empty()) {
        // 係数に座標の入った 1 次式 κ₃(xX + Y): 乱数ごとのキュムラント × 係数の積
        if let Some(e) = lettered(&parts, x.params) {
            crate::expand::add_note("正確な値です（標本でなく、分布の式から）");
            return Ok(Val::S(e));
        }
        return Err(parts.iter().find_map(|p| crate::eval::param_error_in(p, &[SAMPLE], x.params)).unwrap_or_else(|| "キュムラント κ の中は、乱数と、数とスライダーだけで書いてください".into()));
    }
    // 決まった量: 1 次はその量、2 次からは 0（ほかの量と組でも）
    if n > 1 && parts.iter().any(|p| !random(p)) {
        return Ok(Val::S(num(0.0)));
    }
    if n == 1 && !random(&parts[0]) {
        return Ok(Val::S(parts[0].clone()));
    }
    let found = match exact(&parts, x.params)? {
        Reached::Value(v, how) => Some((num(v), how)),
        Reached::Endless => return Err(format!("この {} はありません（使うモーメントが有限でなく、大きさ × 密度の積分が収束しません）", title(n))),
        Reached::No => None,
    };
    let (kinds, top) = grouped(&parts);
    if found.is_none() && kinds.len() > KINDS {
        return Err(format!("違う量が {} 個のキュムラントは、標本からは求めません（分布の式・和・積分でも求められませんでした）", kinds.len()));
    }
    let mut packed = [0u8; KINDS];
    packed.iter_mut().zip(&top).for_each(|(p, t)| *p = *t);
    if kinds.len() > KINDS {
        return Ok(Val::S(found.map_or(num(f64::NAN), |f| f.0)));
    }
    summarize(x, kinds, Statistic::Cumulant(packed), found)
}

/// `@cumulant(次数,量)`: $\kappa_k(X)$。次数が Σ の番号の文字なら、[`LISTED`] 次までの表から引く
pub(crate) fn single(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [n, e] = args else {
        return Err("キュムラントの次数と量の数が合いません。κ₃(X) と次数と量 1 つで書くか、κ(X, X, Y)・κ_{2,1}(X, Y) のように書いてください".into());
    };
    let order = x.scalar(n)?;
    let part = inner(x, &[e])?.remove(0);
    let one = |x: &mut Expander, k: usize| value(x, vec![part.clone(); k]);
    if let Some(k) = constant(&order, x.params) {
        if k == 0.0 {
            // ln E[e^{0·X}] = 0
            return Ok(Val::S(num(0.0)));
        }
        if !(k >= 1.0 && k.fract() == 0.0 && k <= 200.0) {
            return Err(format!("キュムラントの次数は、0 以上の整数にしてください（今は {}）", short(k)));
        }
        return one(x, k as usize);
    }
    if random(&order) {
        return Err("キュムラントの次数に乱数は使えません".into());
    }
    let mut list = vec![0.0];
    for k in 1..=LISTED {
        match exact(&vec![part.clone(); k], x.params)? {
            Reached::Value(v, _) => list.push(v),
            Reached::Endless if k == 1 => return Err("この κ₁ はありません（平均が有限でありません）".into()),
            _ if k == 1 => return Err("次数が文字のキュムラントは、分布の式・和・積分で求められる量だけで使えます".into()),
            _ => break,
        }
    }
    crate::expand::add_note(&format!("κ は {} 次まで計算しました（それより先の番号では値なし）", list.len() - 1));
    let id = values_table(&list)?;
    Ok(Val::S(rand_node(vec![num(given::PICK as f64), num(id as f64), order])))
}

/// `@cumulantof(量,…)`: $\kappa(X,Y,Z)$
pub(crate) fn joint(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    if args.is_empty() {
        return Err("キュムラント κ(X, Y, Z) の中に、量をカンマで分けて書いてください".into());
    }
    let parts = inner(x, &args.iter().collect::<Vec<_>>())?;
    value(x, parts)
}

// ---------------------------------------------------------------------------
// 厳密値の式
// ---------------------------------------------------------------------------

/// 分数・積分の式（モーメントの式が全部作れるとき）
pub(super) fn form(parts: &[Expr], params: &Params) -> Option<Expr> {
    let (kinds, top) = grouped(parts);
    let all = exponents(&top);
    if all.len() > 400 || parts.iter().any(|p| !free_vars(p, params).is_empty()) {
        return None;
    }
    let m = all.iter().map(|a| if a.iter().all(|k| *k == 0) { Some(num(1.0)) } else { super::closed::form(Statistic::Mean, &[product(&kinds, a)], params) }).collect::<Option<Vec<_>>>()?;
    if let Some(m) = m.iter().map(|e| rational_value(e, params)).collect::<Option<Vec<Rat>>>() {
        let mut k = vec![Rat::zero(); all.len()];
        for code in 1..all.len() {
            let mut v = m[code].clone();
            for (c, b, rest) in pieces(&top, &all, code) {
                let c = rational_value(&num(-c), params)?;
                v = v.add(&c.mul(&k[b])?.mul(&m[rest])?)?;
            }
            k[code] = v;
        }
        let v = k.pop()?;
        return Some(div(num_of(&v.0.numerator().to_string())?, num_of(&v.0.denominator().to_string())?));
    }
    if parts.len() > 4 {
        return None;
    }
    let mut k: Vec<Expr> = vec![num(0.0); all.len()];
    for code in 1..all.len() {
        let mut v = m[code].clone();
        for (c, b, rest) in pieces(&top, &all, code) {
            v = sub(v, mul(num(c), mul(k[b].clone(), m[rest].clone())));
        }
        k[code] = v;
    }
    k.pop()
}

/// 整数の文を、そのまま表せる数に
fn num_of(text: &str) -> Option<Expr> {
    let v: f64 = text.parse().ok()?;
    (v.abs() < 9e15).then_some(num(v))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moments_and_cumulants_go_back_and_forth() {
        // 確率 1/4 で 1、ほかは 0: m = 1/4 ずつ → κ₂ = 3/16、κ₃ = p(1−p)(1−2p) = 3/32
        let k = cumulants(&[4], &[1.0, 0.25, 0.25, 0.25, 0.25]);
        assert!((k[2].0 - 3.0 / 16.0).abs() < 1e-15);
        assert!((k[3].0 - 3.0 / 32.0).abs() < 1e-15);
        let m = from_cumulants(&k.iter().skip(1).map(|v| v.0).collect::<Vec<_>>());
        assert!(m.iter().skip(1).all(|v| (v - 0.25).abs() < 1e-15));
    }

    #[test]
    fn three_way_cumulant_of_the_exclusive_or() {
        // X, Y は 0/1、Z = X ⊕ Y: E[X] = E[Y] = E[Z] = 1/2、2 つの積はどれも 1/4、3 つの積は 0 → κ = −1/8 … 0 − 3·(1/4)(1/2) + 2/8 = −1/8
        let m: Vec<f64> = exponents(&[1, 1, 1]).iter().map(|a| match a.iter().sum::<u32>() {
            0 => 1.0,
            1 => 0.5,
            2 => 0.25,
            _ => 0.0,
        }).collect();
        assert_eq!(cumulants(&[1, 1, 1], &m).pop().unwrap().0, -0.125);
    }
}
