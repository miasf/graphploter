//! 条件つきの $\exists$ と、いくつかの外積の和（文書 40 の EX7）。
//!
//! | 文 | 決め方 |
//! |---|---|
//! | $\exists u,v,\ \xi=u\wedge v\land u\cdot v=0$ | $\xi$ が 1 枚の平面に戻せれば、その平面の中で直交する組に取り直せる |
//! | $\dots\land|u|=r$・$|u|=|v|$・$u\cdot v=c$ | $|u|^2|v|^2-(u\cdot v)^2=|\xi|^2$。平面の中の組は、この式を満たす $(|u|^2,u\cdot v,|v|^2)$ の全部を取れる |
//! | $\dots\land u\cdot w=c$（$w$ は決まったベクトル） | $u=ap+bq$ の $a,b$ の 1 次の条件。$ad-bc=1$ と合わせて解く |
//! | $\exists u,v,w,z,\ \xi=u\wedge v+w\wedge z$ | 係数の交代行列の階数 $2r$ のとき、要る外積はちょうど $r$ 個。階数は、$2m+2$ 次の主パフィアンで見る（$\mathbb F_2$ でも正しい） |
//!
//! ∧ は外積とも「かつ」とも読めるので、[`pieces`] が両側の型で分ける。見つけた組は、どれも掛け直して（足し直して）$\xi$ に戻ることと、条件を満たすことを確かめてから見せる

use std::collections::BTreeMap;

use fieldnum::canonical::{Field as _, Ring};
use fieldnum::exterior::{self as core, Ext, Matrix, Plane};

use super::grades::{unwrapped, Asked};
use super::read::{Env, Reader};
use super::say::Style;
use super::scalar::C;
use super::value::{say, Elem, Got, Halt, Value, MANY};
use crate::exact::num::{self, Int, Rat};
use crate::expand::screen_name;
use crate::generic::Scan;
use crate::functions::Func;
use crate::parser::{Rel, Tok};

/// 直交の印 `u⟂v` を、内積の条件 `u*v=0` に（字句に ⟂ が無いので、文のまま書き直す）
pub(super) fn upright_signs(line: &str) -> String {
    let c: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut k = 0;
    while k < c.len() {
        if c[k] != '⟂' {
            out.push(c[k]);
            k += 1;
            continue;
        }
        while out.ends_with(' ') {
            out.pop();
        }
        out.push('*');
        k += 1;
        while c.get(k) == Some(&' ') {
            k += 1;
        }
        // 右の 1 つの名前か、括弧でくくった式
        let close = match c.get(k) {
            Some('{') => Some('}'),
            Some('(') => Some(')'),
            _ => None,
        };
        let mut depth = 0;
        while let Some(x) = c.get(k) {
            out.push(*x);
            k += 1;
            depth += i32::from(matches!(x, '{' | '(')) - i32::from(matches!(x, '}' | ')'));
            if depth == 0 && close.is_none_or(|e| e == *x) {
                break;
            }
        }
        // 添字
        if c.get(k) == Some(&'_') {
            out.push('_');
            k += 1;
            let group = c.get(k) == Some(&'(');
            while let Some(x) = c.get(k).filter(|x| group || x.is_ascii_digit()) {
                out.push(*x);
                k += 1;
                if group && *x == ')' {
                    break;
                }
            }
        }
        out.push_str("=0");
    }
    out
}

/// 動くベクトルへの条件
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Condition {
    /// $x_i\cdot x_j=c$（$i=j$ なら、長さの 2 乗）
    Inner(usize, usize, C),
    /// $|x_i|=|x_j|$
    Same(usize, usize),
    /// $x_i\cdot w=c$
    Along(usize, Vec<C>, C),
}

/// 等式の部分と、条件の部分に分ける: `ξ=u∧v∧u·v=0` の 2 つ目の ∧ は「かつ」。
///
/// 等号（か、括弧でくくった文）の間の ∧ から 1 つずつ選び、どの等号の両側も型の合う切り方を探す。2 通りに読めれば、コンマで書くように言う
pub(super) fn pieces(r: &Reader, t: &Scan, a: usize, b: usize, env: &Env) -> Got<Vec<(usize, usize)>> {
    let (a, b) = unwrapped(t, a, b);
    let outside = |k: usize| t.around(k).iter().all(|o| *o < a);
    if let Some(c) = (a..b).find(|k| outside(*k) && t.tok(*k) == Some(&Tok::Comma)) {
        let mut out = pieces(r, t, a, c, env)?;
        out.extend(pieces(r, t, c + 1, b, env)?);
        return Ok(out);
    }
    // 等号と、文をくくった括弧の範囲
    let mut anchors: Vec<(usize, usize)> = Vec::new();
    for k in (a..b).filter(|k| outside(*k)) {
        if relation(t, k) {
            anchors.push((k, k));
        } else if let Some(e) = t.close(k).filter(|e| t.tok(k) == Some(&Tok::LParen) && (k + 1..*e).any(|j| t.around(j).last() == Some(&k) && relation(t, j))) {
            anchors.push((k, e));
        }
    }
    if anchors.len() <= 1 {
        return Ok(vec![(a, b)]);
    }
    let mut cuts: Vec<Vec<usize>> = vec![Vec::new()];
    for w in anchors.windows(2) {
        let between: Vec<usize> = (w[0].1 + 1..w[1].0).filter(|k| outside(*k) && t.tok(*k) == Some(&Tok::Sym('∧'))).collect();
        cuts = cuts.iter().flat_map(|c| between.iter().map(|w| c.iter().copied().chain([*w]).collect::<Vec<_>>())).collect();
        if cuts.len() > 256 {
            return Err(Halt::Big);
        }
    }
    let split = |c: &[usize]| -> Vec<(usize, usize)> {
        let mut from = a;
        c.iter().copied().chain([b]).map(|w| { let own = (from, w); from = w + 1; own }).collect()
    };
    let mut fits: Vec<Vec<(usize, usize)>> = Vec::new();
    for c in &cuts {
        let inner: Option<Vec<Vec<(usize, usize)>>> = split(c).into_iter().map(|(p, q)| pieces(r, t, p, q, env).ok().filter(|v| v.iter().all(|x| typed(r, t, *x, env)))).collect();
        fits.extend(inner.map(|v| v.concat()));
    }
    match fits.len() {
        0 => Err(Halt::Not),
        1 => Ok(fits.remove(0)),
        _ => say("∧ が外積か「かつ」か決まりません。条件をコンマで分けて、ξ=u∧v, u·v=0 のように書いてください"),
    }
}

fn relation(t: &Scan, k: usize) -> bool {
    matches!(t.tok(k), Some(Tok::Rel(_) | Tok::Sym('≠')))
}

/// 両側の型の合う関係か（同じ次数の元どうし・数どうし・0 と何か）
fn typed(r: &Reader, t: &Scan, (a, b): (usize, usize), env: &Env) -> bool {
    let marks: Vec<usize> = (a..b).filter(|k| t.around(*k).iter().all(|o| *o < a) && relation(t, *k)).collect();
    let [m] = marks[..] else { return false };
    let degree = |a: usize, b: usize| -> Option<Option<usize>> {
        if norm(r, t, a, b, env).is_some() {
            return Some(Some(0));
        }
        match r.range(t, a, b, env).ok()? {
            v @ (Value::Num(_) | Value::Elem(_)) => v.element(&r.s)?.x.degree(),
            _ => None,
        }
    };
    // v∧(u·v)=0 のように、数を掛けただけの ∧ は「かつ」のほう
    let plain = |p: Option<usize>, a: usize, b: usize| p != Some(1) || !(a..b).any(|k| t.tok(k) == Some(&Tok::Sym('∧')));
    match (degree(a, m), degree(m + 1, b)) {
        (Some(p), Some(q)) => (p == q || p.is_none() || q.is_none()) && plain(p, a, m) && plain(q, m + 1, b),
        _ => false,
    }
}

/// `abs(u)`・`@norm u` の中のベクトル
fn norm(r: &Reader, t: &Scan, a: usize, b: usize, env: &Env) -> Option<Elem> {
    let head = match t.tok(a)? {
        Tok::Func(Func::Abs) => true,
        Tok::Op(o) => o == "norm",
        _ => false,
    };
    if !head || t.tok(a + 1) != Some(&Tok::LParen) || t.close(a + 1) != Some(b - 1) {
        return None;
    }
    match r.range(t, a + 2, b - 1, env).ok()? {
        Value::Elem(e) if e.is_degree(1) => Some(e),
        _ => None,
    }
}

/// 条件 1 つを読む。`found` は動くベクトル（成分は動く文字）
pub(super) fn condition(r: &Reader, t: &Scan, (a, b): (usize, usize), found: &[(String, Value)], env: &Env) -> Got<Vec<Condition>> {
    let shape = || Halt::Say("∃ の条件に使えるのは、u·v=0・u⟂v・|u|=1・|u|=|v|・u·w=c（w は決めたベクトル）・u_3=0 の形です".into());
    let m = (a..b).find(|k| t.around(*k).iter().all(|o| *o < a) && matches!(t.tok(*k), Some(Tok::Rel(_) | Tok::Sym('≠')))).ok_or_else(shape)?;
    let which = |e: &Elem| found.iter().position(|x| matches!(&x.1, Value::Elem(y) if y.x == e.x));
    let ring = &r.s.ring;
    if t.tok(m) != Some(&Tok::Rel(Rel::Eq)) {
        return Err(shape());
    }
    let (p, q) = (norm(r, t, a, m, env), norm(r, t, m + 1, b, env));
    let length = |e: &Elem, (a, b): (usize, usize)| -> Got<Condition> {
        let i = which(e).ok_or_else(shape)?;
        let Value::Num(c) = r.range(t, a, b, env)? else { return Err(shape()) };
        if r.s.rational(&r.s.at_sliders(&c, r.sheet.params).ok_or_else(shape)?).is_some_and(|q| num::sign(&q) < 0) {
            return say("長さは 0 以上なので、負の数とは等しくなりません");
        }
        Ok(Condition::Inner(i, i, ring.mul(&c, &c)))
    };
    match (p, q) {
        (Some(p), Some(q)) => {
            let (i, j) = which(&p).zip(which(&q)).ok_or_else(shape)?;
            return Ok(vec![Condition::Same(i, j)]);
        }
        (Some(p), None) => return Ok(vec![length(&p, (m + 1, b))?]),
        (None, Some(q)) => return Ok(vec![length(&q, (a, m))?]),
        _ => {}
    }
    match (r.range(t, a, m, env)?, r.range(t, m + 1, b, env)?) {
        (x @ Value::Num(_), Value::Num(c)) => polynomial(r, x, c, found).ok_or_else(shape).map(|c| vec![c]),
        // u = (1,2,0): 成分ごとの 1 次の条件
        (Value::Elem(x), Value::Elem(y)) if x.is_degree(1) && y.is_degree(1) => {
            let n = x.dim.or(y.dim).ok_or_else(shape)?;
            let (x, y) = (x.components(&r.s, n), y.components(&r.s, n));
            x.iter().zip(&y).filter(|(x, y)| x != y).map(|(x, y)| polynomial(r, Value::Num(x.clone()), y.clone(), found).ok_or_else(shape)).collect()
        }
        _ => Err(shape()),
    }
}

/// 数の等式 `x=c` を、内積の条件か、1 本についての 1 次の条件に
fn polynomial(r: &Reader, x: Value, c: C, found: &[(String, Value)]) -> Option<Condition> {
    let Value::Num(x) = x else { return None };
    let ring = &r.s.ring;
    let gap = ring.sub(&x, &c);
    let parts: Vec<Vec<C>> = found.iter().map(|(_, v)| if let Value::Elem(e) = v { e.components(&r.s, e.dim.unwrap_or(0)) } else { Vec::new() }).collect();
    let moving = |c: &C| c.letters().into_iter().any(|v| parts.iter().flatten().any(|p| p.letters().contains(&v)));
    if !moving(&gap) {
        return None;
    }
    let constant = gap.split(|v| moving(&C { terms: BTreeMap::from([(vec![(v, 1)], Rat::ONE)]) })).remove(&Vec::new()).unwrap_or_default();
    let rest = ring.sub(&gap, &constant);
    let minus = ring.neg(&constant);
    for i in 0..parts.len() {
        for j in i..parts.len() {
            let own = parts[i].iter().zip(&parts[j]).fold(C::default(), |s, (a, b)| ring.add(&s, &ring.mul(a, b)));
            if ring.is_zero(&own) {
                continue;
            }
            // 定数倍も
            let (m, k) = own.terms.iter().next()?;
            let Some(by) = rest.terms.get(m).map(|x| ring.base.mul(x, &ring.base.inv(k))) else { continue };
            if ring.is_zero(&ring.sub(&rest, &ring.mul(&ring.number(by.clone()), &own))) {
                return Some(Condition::Inner(i, j, ring.mul(&ring.number(ring.base.inv(&by)), &minus)));
            }
        }
    }
    for (i, p) in parts.iter().enumerate() {
        let ids: Vec<u32> = p.iter().filter_map(|c| c.letters().into_iter().next()).collect();
        let split = rest.split(|v| ids.contains(&v));
        let linear = split.keys().all(|m| matches!(m.as_slice(), [(_, 1)])) && split.values().all(|c| !moving(c));
        if linear {
            let w = ids.iter().map(|v| split.get(&vec![(*v, 1)]).cloned().unwrap_or_default()).collect();
            return Some(Condition::Along(i, w, minus));
        }
    }
    None
}

// ---- いくつかの外積の和 ----

/// $\xi=\sum_s\lambda_s\,x_{i_s}\wedge x_{j_s}$ の組（番号と倍率）。動く所がこの形でなければ None
fn paired(r: &Reader, found: &[(String, Value)], moving: &Ext<C>) -> Option<Vec<(usize, usize, Rat)>> {
    let ring = &r.s.ring;
    let vectors: Vec<&Elem> = found.iter().map(|(_, v)| if let Value::Elem(e) = v { e.is_degree(1).then_some(e) } else { None }).collect::<Option<_>>()?;
    let mut used = vec![false; vectors.len()];
    let mut out = Vec::new();
    let mut left = moving.clone();
    for i in 0..vectors.len() {
        for j in i + 1..vectors.len() {
            let own = vectors[i].x.wedge(ring, &vectors[j].x)?;
            let (key, c) = own.terms.iter().next()?;
            let (m, one) = c.terms.iter().next()?;
            let Some(by) = moving.terms.get(key).and_then(|x| x.terms.get(m)).map(|x| ring.base.mul(x, &ring.base.inv(one))) else { continue };
            if used[i] || used[j] {
                return None;
            }
            (used[i], used[j]) = (true, true);
            left = left.sub(ring, &own.scale(ring, &ring.number(by.clone())));
            out.push((i, j, by));
        }
    }
    (left.is_zero() && used.iter().all(|u| *u) && out.len() > 1).then_some(out)
}

/// 係数の交代行列
fn table(r: &Reader, x: &Ext<C>, n: usize) -> Matrix<C> {
    let ring = &r.s.ring;
    let at = |i: usize, j: usize| if i < j { x.at(ring, &[i, j]) } else if i > j { ring.neg(&x.at(ring, &[j, i])) } else { ring.zero() };
    Matrix::new((0..n).map(|i| (0..n).map(|j| at(i, j)).collect()).collect(), n)
}

/// 数の 2 次の元を、外積の和に（1 つずつ引いていく。個数は階数の半分で、いちばん少ない）
fn peeled(r: &Reader, x: &Ext<Rat>, n: usize) -> Option<Vec<[Vec<Rat>; 2]>> {
    let base = &r.s.ring.base;
    let mut left = x.clone();
    let mut out = Vec::new();
    while let Some((key, c)) = left.terms.iter().next().map(|(k, c)| (k.clone(), c.clone())) {
        let w = core::around(base, &left, &key, n);
        let by = base.inv(&c);
        let [p, q] = <[Vec<Rat>; 2]>::try_from(w).ok()?;
        let q: Vec<Rat> = q.iter().map(|v| base.mul(v, &by)).collect();
        left = left.sub(base, &core::product(base, &[p.clone(), q.clone()])?);
        out.push([p, q]);
        if out.len() > n {
            return None;
        }
    }
    Some(out)
}

/// $\xi=u\wedge v+w\wedge z+\cdots$ の文。`target`: 動く所を片側に移した、$\xi$ の側。この形でなければ None
pub(super) fn several(r: &Reader, found: &[(String, Value)], fixed: &Ext<C>, moving: &Ext<C>, conditions: &[Condition], name: Option<&str>) -> Got<Option<Asked>> {
    let Some(pairs) = paired(r, found, moving) else { return Ok(None) };
    let ring = &r.s.ring;
    let base = &ring.base;
    let n = found.iter().find_map(|x| if let Value::Elem(e) = &x.1 { e.dim } else { None }).ok_or(Halt::Not)?;
    // Σ λ_s u_s∧v_s + (残り) = 0
    let target = fixed.neg(ring);
    let m = pairs.len();
    let mut gaps: Vec<(String, C)> = target.terms.iter().filter(|(k, _)| k.len() != 2).map(|(k, c)| (if k.is_empty() { "数の部分".into() } else { format!("{} の係数", Style::Plain.basis(k, false)) }, c.clone())).collect();
    let mut reason = gaps.first().map(|g| format!("2 本ずつの外積の和は 2 次の元なのに、{}が 0 でありません", g.0));
    let xi = target.grade(2);
    let a = table(r, &xi, n);
    let name = name.unwrap_or("この元");
    for key in core::keys(n, 2 * m + 2, MANY).ok_or(Halt::Big)? {
        let own = Matrix::new(key.iter().map(|i| key.iter().map(|j| a.rows[*i][*j].clone()).collect()).collect(), key.len());
        let c = core::pfaffian(ring, &own).map_err(Halt::Say)?.ok_or(Halt::Big)?;
        if r.s.stopped() {
            return Err(Halt::Big);
        }
        if !ring.is_zero(&c) {
            gaps.push((format!("番号 {} の行と列のパフィアン", key.iter().map(|k| (k + 1).to_string()).collect::<Vec<_>>().join(", ")), c));
        }
    }
    let now = super::grades::number_terms(r, &xi).map(|terms| Ext { terms });
    let least = now.as_ref().and_then(|x| peeled(r, x, n));
    let changed = now.as_ref().is_some_and(|x| x.terms.len() != xi.terms.len() || xi.terms.iter().any(|(i, c)| r.s.rational(c).as_ref() != x.terms.get(i)));
    if let (None, Some(v)) = (&reason, least.as_ref().filter(|v| v.len() > m)) {
        reason = Some(format!("{name} の係数の行列の階数は {} なので、外積が {} 個要ります（{m} 個では足りません）", 2 * v.len(), v.len()));
    }
    // 直交の条件: 交代行列は、互いに直交する組の外積の和に書ける（実数の標準形）ので、いつも取れる
    for c in conditions {
        match c {
            Condition::Inner(i, j, c) if i != j && ring.is_zero(c) && r.field.p().is_none() => {}
            _ => return say("外積がいくつかある ∃ の文に足せる条件は、u·v=0 の形（直交）だけです"),
        }
    }
    if !conditions.is_empty() && n < 2 * m && conditions.len() > m {
        return say("直交の条件が多すぎて、この次元では決められません");
    }
    let mut example = Vec::new();
    if let (true, Some(v), Some(x)) = (super::answer::spread(r, gaps.clone()).is_empty(), least.as_ref().filter(|v| v.len() <= m), &now) {
        let mut vectors: Vec<Vec<Rat>> = vec![vec![Rat::ZERO; n]; found.len()];
        for ((i, j, by), [p, q]) in pairs.iter().zip(v) {
            let same = conditions.contains(&Condition::Inner(*i, *j, C::default()));
            vectors[*i] = p.iter().map(|x| base.mul(x, &base.inv(by))).collect();
            vectors[*j] = if same { upright(r, p, q) } else { q.clone() };
        }
        // 足し直して、もとの元に戻るか
        let sum = pairs.iter().try_fold(Ext::zero(), |s: Ext<Rat>, (i, j, by)| Some(s.add(base, &core::product(base, &[vectors[*i].clone(), vectors[*j].clone()])?.scale(base, by))));
        let fine = conditions.iter().all(|c| if let Condition::Inner(i, j, _) = c { inner(r, &vectors[*i], &vectors[*j]).is_zero() } else { false });
        if sum.as_ref() == Some(x) && fine {
            example = found.iter().zip(&vectors).map(|((n, _), v)| written(n, v)).collect();
        }
    }
    let count = least.as_ref().map_or(String::new(), |v| format!("。要る外積の最小の数は {}（係数の行列の階数 {} の半分）", v.len(), 2 * v.len()));
    let about = format!("外積 {m} 個の和に書けるのは、係数の行列の階数が {} 以下のときだけ", 2 * m);
    let fine = if conditions.is_empty() { format!("係数の行列の階数が {} 以下なので、外積 {m} 個の和に書けます", 2 * m) } else { "係数の行列（交代行列）は、互いに直交する組の外積の和に書けます".into() };
    let note = format!("{about}{}", if changed || least.is_none() { String::new() } else { count });
    Ok(Some(Asked { gaps, example, letters: None, now: Some(changed), reason, about: note.clone(), fine, notes: vec![note] }))
}

fn written(name: &str, v: &[Rat]) -> String {
    format!("{} = ({})", screen_name(name), v.iter().map(|q| Style::Plain.rat(q)).collect::<Vec<_>>().join(", "))
}

fn inner(r: &Reader, p: &[Rat], q: &[Rat]) -> Rat {
    let base = &r.s.ring.base;
    p.iter().zip(q).fold(Rat::ZERO, |s, (a, b)| base.add(&s, &base.mul(a, b)))
}

/// q から p の倍を引いて、p と直交させる（p∧q は変わらない）
fn upright(r: &Reader, p: &[Rat], q: &[Rat]) -> Vec<Rat> {
    let base = &r.s.ring.base;
    let pp = inner(r, p, p);
    if pp.is_zero() {
        return q.to_vec();
    }
    let k = base.neg(&base.mul(&inner(r, p, q), &base.inv(&pp)));
    q.iter().zip(p).map(|(b, a)| base.add(b, &base.mul(&k, a))).collect()
}

// ---- 外積 1 つと、条件 ----

/// 条件を満たす組の答え
enum Meets {
    /// 見つけた組（有理数で書けるとき）と、成り立つ理由
    Yes(Option<Vec<Vec<Rat>>>, String),
    No(String),
}

/// 外積 1 つに分ける文に、条件を足す。`asked` は、条件の無い文の答え
pub(super) fn conditioned(r: &Reader, found: &[(String, Value)], mut asked: Asked, target: &Ext<C>, conditions: &[Condition]) -> Got<Asked> {
    if r.field.p().is_some() {
        return say("内積の条件のある ∃ の文は、ℝ の上のベクトルで答えます");
    }
    let ring = &r.s.ring;
    let k = found.len();
    let n = found.iter().find_map(|x| if let Value::Elem(e) = &x.1 { e.dim } else { None }).ok_or(Halt::Not)?;
    let upright_only = conditions.iter().all(|c| matches!(c, Condition::Inner(i, j, c) if i != j && ring.is_zero(c)));
    let possible = super::answer::spread(r, asked.gaps.clone()).is_empty();
    let now = super::grades::number_terms(r, target).map(|terms| Ext { terms });
    let plane = || -> Option<Vec<Vec<Rat>>> {
        let x = now.as_ref()?;
        if x.is_zero() {
            return Some(vec![vec![Rat::ZERO; n]; k]);
        }
        let Some(Plane::Simple { by, along }) = core::factors(&ring.base, x, n).ok()? else { return None };
        let mut v = along;
        v[0] = v[0].iter().map(|c| ring.base.mul(c, &by)).collect();
        // 前のものと直交させる
        for i in 1..k {
            for j in 0..i {
                v[i] = upright(r, &v[j].clone(), &v[i]);
            }
        }
        (core::product(&ring.base, &v).as_ref() == Some(x)).then_some(v)
    };
    if upright_only {
        // 平面に戻せれば、直交する組に取り直せる。係数が文字でも同じ
        asked.example = if possible { plane().map(|v| found.iter().zip(&v).map(|((n, _), v)| written(n, v)).collect()).unwrap_or_default() } else { Vec::new() };
        asked.letters = None;
        asked.fine = "1 枚の平面に戻せるので、その平面の中で直交する組に取り直せます".into();
        asked.notes.push("直交の条件は、いつも満たせる: 1 本目から順に、前の向きの分を引けばよい（外積は変わらない）".into());
        return Ok(asked);
    }
    if !possible {
        // 条件の前に、平面に戻せない
        if asked.gaps.iter().any(|g| r.s.rational(&g.1).is_some_and(|q| !q.is_zero())) {
            return Ok(asked);
        }
        return say("長さや決めたベクトルとの内積の条件は、ξ の係数が数かスライダーのときに調べられます");
    }
    let (Some(x), Some(p)) = (now.as_ref(), plane()) else { return say("長さや決めたベクトルとの内積の条件は、ξ の係数が数かスライダーのときに調べられます") };
    // 条件の数も、スライダーの今の値で
    let mut slid = asked.now == Some(true);
    let mut number = |c: &C| -> Got<Rat> {
        slid |= r.s.rational(c).is_none();
        r.s.at_sliders(c, r.sheet.params).and_then(|c| r.s.rational(&c)).ok_or_else(|| Halt::Say("条件の中の文字の値を決めてください".into()))
    };
    let mut inners: BTreeMap<(usize, usize), Rat> = BTreeMap::new();
    let mut same = Vec::new();
    let mut along: Vec<(usize, Vec<Rat>, Rat)> = Vec::new();
    let mut clash = false;
    for c in conditions {
        match c {
            Condition::Inner(i, j, c) => {
                let q = number(c)?;
                clash |= inners.insert((*i, *j), q.clone()).is_some_and(|old| old != q);
            }
            Condition::Same(i, j) if i == j => {}
            Condition::Same(i, j) => same.push((*i.min(j), *i.max(j))),
            Condition::Along(i, w, c) => along.push((*i, w.iter().map(&mut number).collect::<Got<_>>()?, number(c)?)),
        }
    }
    let answer = if clash {
        Meets::No("同じ内積に、違う 2 つの値の条件があります".into())
    } else if along.is_empty() {
        lengths(r, &p, x, k, &inners, &same)?
    } else {
        directions(r, &p, x, k, &inners, &same, &along)?
    };
    let zero = |text: String| vec![(text, ring.one())];
    match answer {
        Meets::No(why) => {
            asked.gaps = zero("条件".into());
            asked.reason = Some(why);
            asked.example = Vec::new();
        }
        Meets::Yes(v, why) => {
            // 見せる前に、外積と条件の全部を確かめる
            let fine = |v: &Vec<Vec<Rat>>| {
                core::product(&ring.base, v).as_ref() == Some(x)
                    && inners.iter().all(|((i, j), c)| inner(r, &v[*i], &v[*j]) == *c)
                    && same.iter().all(|(i, j)| inner(r, &v[*i], &v[*i]) == inner(r, &v[*j], &v[*j]))
                    && along.iter().all(|(i, w, c)| inner(r, &v[*i], w) == *c)
            };
            asked.example = v.filter(fine).map(|v| found.iter().zip(&v).map(|((n, _), v)| written(n, v)).collect()).unwrap_or_default();
            asked.fine = why.clone();
            asked.notes.push(why);
        }
    }
    asked.letters = None;
    asked.now = Some(slid);
    Ok(asked)
}

/// 有理数の平方根（無ければ None）
fn root(q: &Rat) -> Option<Rat> {
    if num::sign(q) < 0 {
        return None;
    }
    let whole = |n: &Int| -> Option<Int> {
        // ニュートン法の整数の平方根
        let two = Int::from(2);
        let mut x: Int = n.clone() + Int::ONE;
        loop {
            let next = (&x + n / &x) / &two;
            if next >= x {
                break;
            }
            x = next;
        }
        (&x * &x == *n).then_some(x)
    };
    let below = whole(&q.denominator().clone().into())?;
    Some(Rat::from(whole(q.numerator())?) / Rat::from(below))
}

/// 内積と長さだけの条件。平面の中の組 $(u_1,\dots,u_k)$ の内積の表は、行列式が $|\xi|^2$ の正定値の表の全部を動く
fn lengths(r: &Reader, p: &[Vec<Rat>], x: &Ext<Rat>, k: usize, inners: &BTreeMap<(usize, usize), Rat>, same: &[(usize, usize)]) -> Got<Meets> {
    let base = &r.s.ring.base;
    let total = x.terms.values().fold(Rat::ZERO, |s, c| base.add(&s, &base.mul(c, c)));
    if total.is_zero() {
        return say("ξ = 0 のときの長さの条件は、まだ調べられません");
    }
    let shown = |q: &Rat| Style::Plain.rat(q);
    if inners.iter().any(|((i, j), c)| i == j && num::sign(c) <= 0) {
        return Ok(Meets::No("外積が 0 でないので、長さが 0 のベクトルは使えません".into()));
    }
    if k == 2 {
        // E = |u|²、F = u·v、G = |v|²: EG − F² = |ξ|²
        let (mut e, f, mut g) = (inners.get(&(0, 0)).cloned(), inners.get(&(0, 1)).cloned(), inners.get(&(1, 1)).cloned());
        let equal = !same.is_empty();
        if equal {
            match (&e, &g) {
                (Some(a), Some(b)) if a != b => return Ok(Meets::No(format!("|u|² = {} と |v|² = {} が違います", shown(a), shown(b)))),
                (Some(_), None) => g = e.clone(),
                (None, Some(_)) => e = g.clone(),
                _ => {}
            }
        }
        let law = format!("|u|²|v|² − (u·v)² = |ξ|² = {}", shown(&total));
        // (E, F, G) の 1 組（F の平方根だけは、有理数でないことがある）
        let (e, f, g) = match (e, f, g) {
            (Some(e), Some(f), Some(g)) => {
                let left = base.add(&base.mul(&e, &g), &base.neg(&base.mul(&f, &f)));
                if left != total {
                    return Ok(Meets::No(format!("{law} のはずが、条件からは {} になります", shown(&left))));
                }
                (e, Some(f), g)
            }
            (Some(e), None, Some(g)) => {
                let square = base.add(&base.mul(&e, &g), &base.neg(&total));
                if num::sign(&square) < 0 {
                    return Ok(Meets::No(format!("{law} なので、|u|²|v|² = {} では小さすぎます", shown(&base.mul(&e, &g)))));
                }
                (e, root(&square), g)
            }
            (Some(e), f, None) => {
                let f = f.unwrap_or(Rat::ZERO);
                let g = base.mul(&base.add(&total, &base.mul(&f, &f)), &base.inv(&e));
                (e, Some(f), g)
            }
            (None, f, Some(g)) => {
                let f = f.unwrap_or(Rat::ZERO);
                let e = base.mul(&base.add(&total, &base.mul(&f, &f)), &base.inv(&g));
                (e, Some(f), g)
            }
            (None, f, None) => {
                let f = f.unwrap_or(Rat::ZERO);
                let both = base.add(&total, &base.mul(&f, &f));
                match (equal, root(&both)) {
                    (true, Some(s)) => (s.clone(), Some(f), s),
                    (true, None) => return Ok(Meets::Yes(None, format!("{law}。|u| = |v| = ⁴√{} とすればよい", shown(&both)))),
                    // 直交する 2 本 p, q の、q だけを傾ける
                    _ => {
                        let e = inner(r, &p[0], &p[0]);
                        let g = base.mul(&both, &base.inv(&e));
                        (e, Some(f), g)
                    }
                }
            }
        };
        let _ = g;
        // u = s(p₁ を長さ √E に)…: p₁⟂p₂ で |p₁|²|p₂|² = |ξ|²。u = a p₁ + b p₂ と、v = (F/E)u + u を 90° 回したもの
        let (n1, n2) = (inner(r, &p[0], &p[0]), inner(r, &p[1], &p[1]));
        let size = |a: &Rat, b: &Rat| base.add(&base.mul(&base.mul(a, a), &n1), &base.mul(&base.mul(b, b), &n2));
        let small = || (0..=12i64).flat_map(|d| (0..=12i64).map(move |a| (a, d))).flat_map(|(a, d)| (1..=6i64).map(move |c| (Rat::from(Int::from(a)) / Rat::from(Int::from(c)), Rat::from(Int::from(d)) / Rat::from(Int::from(c)))));
        let ab = root(&base.mul(&e, &base.inv(&n1))).map(|a| (a, Rat::ZERO)).or_else(|| root(&base.mul(&e, &base.inv(&n2))).map(|b| (Rat::ZERO, b))).or_else(|| small().find(|(a, b)| size(a, b) == e));
        let v = ab.zip(f).map(|((a, b), f)| {
            let u: Vec<Rat> = p[0].iter().zip(&p[1]).map(|(x, y)| base.add(&base.mul(&a, x), &base.mul(&b, y))).collect();
            // 平面の中で u に直角で、u∧w = p₁∧p₂ になる w = (−b n₂ p₁ + a n₁ p₂)/E
            let (c, d) = (base.mul(&base.neg(&base.mul(&b, &n2)), &base.inv(&e)), base.mul(&base.mul(&a, &n1), &base.inv(&e)));
            let t = base.mul(&f, &base.inv(&e));
            let v = (0..u.len()).map(|i| base.add(&base.add(&base.mul(&c, &p[0][i]), &base.mul(&d, &p[1][i])), &base.mul(&t, &u[i]))).collect();
            vec![u, v]
        });
        return Ok(Meets::Yes(v, format!("{law}。これに合う長さと内積の組は、平面の中で全部取れる")));
    }
    // 3 本から上: 内積は 0 だけ
    if inners.iter().any(|((i, j), c)| i != j && !c.is_zero()) || !same.is_empty() {
        return say(format!("{k} 本の ∃ の文に足せる条件は、u·v=0 と |u|=c です"));
    }
    let fixed: Vec<Option<&Rat>> = (0..k).map(|i| inners.get(&(i, i))).collect();
    let law = format!("|ξ|² = {} は、長さの 2 乗の積以下で、全部が直交するときだけ等しい", shown(&total));
    let scaled = |v: &mut Vec<Vec<Rat>>| -> Option<()> {
        // 長さを決めたものを合わせ、決めていない 1 本で帳尻を合わせる
        let free = fixed.iter().position(Option::is_none)?;
        for (i, c) in fixed.iter().enumerate() {
            let Some(c) = c else { continue };
            let by = root(&base.mul(c, &base.inv(&inner(r, &v[i], &v[i]))))?;
            v[i] = v[i].iter().map(|x| base.mul(x, &by)).collect();
            v[free] = v[free].iter().map(|x| base.mul(x, &base.inv(&by))).collect();
        }
        Some(())
    };
    if fixed.iter().any(Option::is_none) {
        let mut v = p.to_vec();
        let found = scaled(&mut v).map(|_| v);
        return Ok(Meets::Yes(found, format!("{law}。長さを決めていない 1 本で合わせられる")));
    }
    let product = fixed.iter().flatten().fold(Rat::ONE, |s, c| base.mul(&s, c));
    let every = (0..k).all(|i| (i + 1..k).all(|j| inners.contains_key(&(i, j))));
    let order = num::sign(&base.add(&product, &base.neg(&total)));
    Ok(match (every, order) {
        (true, 0) | (false, 0..) => Meets::Yes(None, law),
        _ => Meets::No(format!("{law}（条件の長さの 2 乗の積は {}）", shown(&product))),
    })
}

/// 決まったベクトルとの内積の条件: $u=ap+bq$・$v=cp+dq$・$ad-bc=1$ の $a,b,c,d$ の 1 次の条件
fn directions(r: &Reader, p: &[Vec<Rat>], x: &Ext<Rat>, k: usize, inners: &BTreeMap<(usize, usize), Rat>, same: &[(usize, usize)], along: &[(usize, Vec<Rat>, Rat)]) -> Got<Meets> {
    let base = &r.s.ring.base;
    if k != 2 || x.is_zero() {
        return say("決めたベクトルとの内積の条件は、0 でない 2 次の元 ξ=u∧v の文で調べられます");
    }
    let upright = match inners.iter().collect::<Vec<_>>().as_slice() {
        [] => false,
        [((0, 1), c)] if c.is_zero() => true,
        _ => return say("長さの条件と、決めたベクトルとの内積の条件は、一緒にはまだ調べられません"),
    };
    if !same.is_empty() {
        return say("長さの条件と、決めたベクトルとの内積の条件は、一緒にはまだ調べられません");
    }
    // 1 本ごとの、解の集まり: 1 点と、動ける向き
    let solve = |i: usize| -> Option<([Rat; 2], Vec<[Rat; 2]>)> {
        let rows: Vec<[Rat; 3]> = along.iter().filter(|x| x.0 == i).map(|(_, w, c)| [inner(r, &p[0], w), inner(r, &p[1], w), c.clone()]).collect();
        let a: Vec<Rat> = rows.iter().flatten().cloned().collect();
        let (m, pivots) = fieldnum::canonical::rref(base, &fieldnum::canonical::Mat { rows: rows.len(), cols: 3, a });
        if pivots.contains(&2) {
            return None;
        }
        let mut at = [Rat::ZERO, Rat::ZERO];
        pivots.iter().enumerate().for_each(|(t, c)| at[*c] = m.at(t, 2).clone());
        let free: Vec<[Rat; 2]> = (0..2).filter(|c| !pivots.contains(c)).map(|c| {
            let mut v = [Rat::ZERO, Rat::ZERO];
            v[c] = Rat::ONE;
            pivots.iter().enumerate().for_each(|(t, q)| v[*q] = base.neg(m.at(t, c)));
            v
        }).collect();
        Some((at, free))
    };
    let name = ["1 本目", "2 本目"];
    let (Some(u), Some(v)) = (solve(0), solve(1)) else {
        let i = usize::from(solve(0).is_some());
        return Ok(Meets::No(format!("ξ の平面の中に、{}の条件を満たすベクトルがありません", name[i])));
    };
    let det = |a: &[Rat; 2], b: &[Rat; 2]| base.add(&base.mul(&a[0], &b[1]), &base.neg(&base.mul(&a[1], &b[0])));
    let plus = |a: &[Rat; 2], t: &Rat, b: &[Rat; 2]| [base.add(&a[0], &base.mul(t, &b[0])), base.add(&a[1], &base.mul(t, &b[1]))];
    let nonzero = |a: &[Rat; 2]| !(a[0].is_zero() && a[1].is_zero());
    let whole = |c: &[Rat; 2]| -> Vec<Rat> { p[0].iter().zip(&p[1]).map(|(x, y)| base.add(&base.mul(&c[0], x), &base.mul(&c[1], y))).collect() };
    // 解の集まりの中の、いくつかの点（1 次の向きへ −3〜3）
    let points = |s: &([Rat; 2], Vec<[Rat; 2]>)| -> Vec<[Rat; 2]> {
        let mut out = vec![s.0.clone()];
        for d in &s.1 {
            out = out.iter().flat_map(|a| (-3..=3i64).map(|t| plus(a, &Rat::from(Int::from(t)), d)).collect::<Vec<_>>()).collect();
        }
        out.sort_by_key(|a| [&a[0], &a[1]].iter().map(|q| (q.to_f64().value().abs() * 1e6) as i64).sum::<i64>());
        out
    };
    let (us, vs) = (points(&u), points(&v));
    if upright {
        // 片方だけに条件があれば、もう片方は直角に取れる
        let (own, i) = if along.iter().all(|x| x.0 == 0) { (&us, 0) } else if along.iter().all(|x| x.0 == 1) { (&vs, 1) } else { return say("直交と、2 本ともへの条件は、一緒にはまだ調べられません") };
        let Some(c) = own.iter().find(|c| nonzero(c)) else { return Ok(Meets::No(format!("条件を満たす{}は 0 だけで、外積が 0 になります", name[i]))) };
        // p₁⟂p₂ なので、c に直角な向きは (−c₂|p₂|², c₁|p₁|²)
        let (n1, n2) = (inner(r, &p[0], &p[0]), inner(r, &p[1], &p[1]));
        let turned = [base.neg(&base.mul(&c[1], &n2)), base.mul(&c[0], &n1)];
        let by = base.inv(&if i == 0 { det(c, &turned) } else { det(&turned, c) });
        let other = whole(&turned).iter().map(|x| base.mul(x, &by)).collect::<Vec<_>>();
        let v = if i == 0 { vec![whole(c), other] } else { vec![other, whole(c)] };
        return Ok(Meets::Yes(Some(v), "1 本を条件に合わせて取り、もう 1 本を平面の中で直角に取れる".into()));
    }
    // ad − bc = 1 を、どれか 1 つの向きへ動かして合わせる
    for a in &us {
        for b in &vs {
            let now = det(a, b);
            if now == Rat::ONE {
                return Ok(Meets::Yes(Some(vec![whole(a), whole(b)]), "平面の中の組 u = ap + bq, v = cp + dq で、ad − bc = 1 と条件を満たすものがある".into()));
            }
            let need = base.add(&Rat::ONE, &base.neg(&now));
            for d in &v.1 {
                let slope = det(a, d);
                if !slope.is_zero() {
                    let b = plus(b, &base.mul(&need, &base.inv(&slope)), d);
                    return Ok(Meets::Yes(Some(vec![whole(a), whole(&b)]), "平面の中の組 u = ap + bq, v = cp + dq で、ad − bc = 1 と条件を満たすものがある".into()));
                }
            }
            for d in &u.1 {
                let slope = det(d, b);
                if !slope.is_zero() {
                    let a = plus(a, &base.mul(&need, &base.inv(&slope)), d);
                    return Ok(Meets::Yes(Some(vec![whole(&a), whole(b)]), "平面の中の組 u = ap + bq, v = cp + dq で、ad − bc = 1 と条件を満たすものがある".into()));
                }
            }
        }
    }
    // どの向きへ動かしても ad − bc が変わらない（1 次の式の傾きが、調べた点の全部で 0 なら、いつも 0）
    let now = det(&u.0, &v.0);
    Ok(Meets::No(format!("条件を満たす組の外積は、いつも ξ の {} 倍になり、ξ にはなりません", Style::Plain.rat(&now))))
}
