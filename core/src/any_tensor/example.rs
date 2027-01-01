//! 成り立たない公式の、小さな反例: 0 でない成分をできるだけ減らした値。
//!
//! 成分は座標 $x_1,x_2,\dots$ の、係数が小さな整数の多項式で書く。計量を使わない式だけ（計量を小さな値にすると、逆行列が無いことがある）

use super::eval::{Machine, Mode, Role, Setting, Val};
use super::jet::{Jet, Space, P};
use super::{gaps, screen, Case};

/// 計算し直す回数の上限（時間の守り。減らしきれなくても、反例としては正しい）
const TRIES: usize = 400;
/// 計算する成分の数と、動かす値の数の上限（超えたら反例を添えない）
const WORK: usize = 200_000;
const PARTS: usize = 240;

fn wrong(m: &mut Machine, case: &Case, strict: bool) -> bool {
    std::iter::once(&case.sides).chain(&case.rest).any(|s| gaps(m, s, strict).is_ok_and(|v| v.iter().any(|(_, v)| v.c.iter().any(|j| j.value() != 0))))
}

/// 多項式の文
fn polynomial(j: &Jet, s: &Space) -> String {
    let mut out = String::new();
    for (k, e) in s.exps.iter().enumerate() {
        let c = j.c[k];
        if c == 0 {
            continue;
        }
        let (minus, c) = if c > P / 2 { (true, P - c) } else { (false, c) };
        let letters: String = e.iter().enumerate().filter(|(_, d)| **d > 0).map(|(v, d)| format!("x{}{}", small(v + 1), if *d > 1 { raised(*d) } else { String::new() })).collect();
        out += if minus { "−" } else if out.is_empty() { "" } else { "+" };
        if letters.is_empty() || c != 1 {
            out += &c.to_string();
        }
        out += &letters;
    }
    out
}

fn small(k: usize) -> String {
    k.to_string().chars().filter_map(|c| char::from_u32('₀' as u32 + c.to_digit(10)?)).collect()
}

fn raised(k: usize) -> String {
    k.to_string().chars().map(|c| match c {
        '1' => '¹',
        '2' => '²',
        '3' => '³',
        c => char::from_u32('⁰' as u32 + c.to_digit(10).unwrap_or(0)).unwrap_or(c),
    }).collect()
}

/// 反例の文「A₁₂ = 1（ほかの成分は 0）」
pub(super) fn example(case: &Case, set: &Setting, n: usize, degrees: Vec<usize>, order: usize) -> Option<String> {
    let fixed = !set.turns.is_empty() || !set.units.is_empty() || !case.more.is_empty() || set.chart.is_some();
    if case.metric || fixed || matches!(set.mode, Mode::Flat(_)) || set.roles.values().any(|r| *r == Role::Map) {
        return None;
    }
    let strict = set.mode != Mode::Plain;
    let mut m = Machine::new(set, n, order, degrees, 5);
    m.most = WORK;
    // 名前の一覧を作る
    wrong(&mut m, case, strict).then_some(())?;
    let keys: Vec<_> = m.names.keys().filter(|k| k.0 != "x").cloned().collect();
    if keys.iter().map(|k| m.names[k].c.len() * m.s.exps.len()).sum::<usize>() > PARTS {
        return None;
    }
    // 1 つずつ動かせる値（対称・反対称の条件に合わせた組）
    let mut basis: Vec<(usize, Val)> = Vec::new();
    for (at, key) in keys.iter().enumerate() {
        let base = m.names[key].clone();
        let form = matches!(set.roles.get(&key.0), Some(Role::Form(_)));
        let size = if set.steady.contains(&key.0) { 1 } else { m.s.exps.len() };
        let mut seen: Vec<Vec<u64>> = Vec::new();
        for k in 0..base.c.len() * size {
            let mut e = Val { c: vec![Jet::zero(&m.s); base.c.len()], ..base.clone() };
            e.c[k / size].c[k % size] = 1;
            let e = m.shaped(&key.0, e, form).ok()?;
            // 同じ組を 2 度数えない（符号だけの違いも）
            let flat: Vec<u64> = e.c.iter().flat_map(|j| j.c.clone()).collect();
            let back: Vec<u64> = flat.iter().map(|x| (P - x) % P).collect();
            if flat.iter().all(|x| *x == 0) || seen.contains(&flat) || seen.contains(&back) {
                continue;
            }
            let most = flat.iter().filter(|x| **x != 0).map(|x| (*x).min(P - x)).min().unwrap_or(1);
            seen.push(flat);
            // 条件の組で 2 倍になった値は 1 に戻す
            let by = super::jet::inv(most)?;
            basis.push((at, Val { c: e.c.iter().map(|j| j.scaled(by)).collect(), ..e }));
        }
    }
    (!basis.is_empty()).then_some(())?;
    let mut on: Vec<u64> = (0..basis.len() as u64).map(|k| 1 + (k * k * 5 + k * 3 + 2) % 7).collect();
    let put = |m: &mut Machine, on: &[u64]| {
        for (at, key) in keys.iter().enumerate() {
            let base = m.names[key].clone();
            let mut v = Val { c: vec![Jet::zero(&m.s); base.c.len()], ..base };
            for ((_, e), t) in basis.iter().zip(on).filter(|((a, _), t)| *a == at && **t != 0) {
                v.c = v.c.iter().zip(&e.c).map(|(a, b)| a.plus(&b.scaled(*t), &m.s)).collect();
            }
            m.names.insert(key.clone(), v);
        }
        m.forget();
    };
    put(&mut m, &on);
    if !wrong(&mut m, case, strict) {
        return None;
    }
    // 半分ずつ 0 にしてみて、残る組を 1 つずつ
    let mut tries = 0;
    let mut step = basis.len().div_ceil(2);
    loop {
        let mut k = 0;
        // 次数の高い係数から消す
        while k < basis.len() && tries < TRIES {
            let (a, b) = (basis.len().saturating_sub(k + step), basis.len() - k);
            k += step;
            if on[a..b].iter().all(|t| *t == 0) {
                continue;
            }
            let mut next = on.clone();
            next[a..b].iter_mut().for_each(|t| *t = 0);
            tries += 1;
            put(&mut m, &next);
            if wrong(&mut m, case, strict) {
                on = next;
            }
        }
        if step == 1 {
            break;
        }
        step = step.div_ceil(2);
    }
    for k in 0..on.len() {
        if on[k] > 1 {
            let mut next = on.clone();
            next[k] = 1;
            put(&mut m, &next);
            if wrong(&mut m, case, strict) {
                on = next;
            }
        }
    }
    put(&mut m, &on);
    let mut out = Vec::new();
    let mut whole = false;
    for key in &keys {
        let v = &m.names[key];
        if key.0.contains('.') {
            return None;
        }
        let at = super::eval::all(n, v.up.len());
        let form = matches!(set.roles.get(&key.0), Some(Role::Form(_)));
        for (at, j) in at.iter().zip(&v.c).filter(|(at, j)| j.c.iter().any(|x| *x != 0) && !(form && at.windows(2).any(|w| w[0] >= w[1]))) {
            let mark: String = if v.up.len() == 1 && v.up[0] { raised(at[0] + 1) } else { at.iter().map(|k| small(k + 1)).collect() };
            out.push(format!("{}{mark} = {}", screen(&key.0), polynomial(j, &m.s)));
        }
        whole |= !v.up.is_empty();
    }
    (!out.is_empty() && out.len() < 9).then(|| format!("例: {}{}", out.join("、"), if whole { "（ほかの成分は 0）" } else { "" }))
}
