//! いちばん小さい、閉じた数の集合 $\bigcap\{K\subseteq\mathbb R\mid0\in K,\ \forall x\in K\,(x+1\in K)\}$（文書 34 の NS7 の E）。
//! 始めの元（$c\in K$）と、閉じている演算（$f(x)\in K$・$g(x,y)\in K$）から作られる集合を計算して、今までの形（等差・等比の並び）の文にする。
//!
//! 計算は 3 段（どれも分数のまま。演算は 1 次式と積 $xy$）:
//!
//! 1. 元を作り続けて増えなくなれば、有限集合
//! 2. **平行移動**が作れるとき（$x+1$ は始めから。$x+y$・$x-y$ なら、もうある元 $e$ を入れた $x+e$・$x-e$）: 幅 $M$ の移動で、どの元 $e$ からも
//!    $e+M,e+2M,\dots$ が入る。見つけた元をこの並びにまとめ、その和集合が**全部の演算で閉じていることを確かめる**。閉じていれば、
//!    これより小さい閉じた集合は無い
//! 3. 平行移動が無く、$x$ の 1 次式が全部同じ点 $p$ を動かさないとき: $p+(s-p)a_1^{i}a_2^{j}\cdots$
//!
//! 確かめられなければ、答えを言わない。∅ から始まる集合（フォン・ノイマンの $\omega$）は `set_of_sets/numerals.rs`

use super::endless::rule;
use super::{Read, Sheet};
use crate::exact::num::{as_int, gcd, Int, Rat};
use crate::parser::{BinOp, Expr};
use crate::views::set_of_sets::{bare, braced, condition_text, conjuncts, matching, name_of, outside, quoted, split};

/// 作る元の数の上限（増え続けるかを見るため）と、並びの本数の上限
const FOUND: usize = 4000;
const CLASSES: usize = 400;

/// 閉じている演算
#[derive(Debug, Clone, PartialEq)]
enum Op {
    /// $x\mapsto ax+b$
    One { a: Rat, b: Rat },
    /// $(x,y)\mapsto px+qy+c$
    Two { p: Rat, q: Rat, c: Rat },
    /// 積 $xy$
    Product,
}

struct Rules {
    seeds: Vec<Rat>,
    ops: Vec<Op>,
}

/// 数の並び。どの代表 `e` からも、幅 `step` で上（`up`）か両側へ続く
struct Runs {
    step: Rat,
    /// 上へ・下へ
    ends: (bool, bool),
    reps: Vec<Rat>,
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let Some(k) = line.find("@capof") else { return Ok(None) };
    let rest = line[k + "@capof".len()..].trim_start();
    let gap = line.len() - rest.len();
    if !rest.starts_with(['(', '⦃']) {
        return Ok(None);
    }
    let Some(end) = matching(rest).map(|e| gap + e + rest[e..].chars().next().map_or(1, char::len_utf8)) else { return Ok(None) };
    let Some((name, base, conds)) = family(&line[gap..end]) else { return Ok(None) };
    let mut used = Vec::new();
    let Some(rules) = rules(&name, &conds, sheet, &mut used)? else { return Ok(None) };
    let shown = conds.iter().map(|c| condition_text(c)).collect::<Vec<_>>().join(", ");
    let made = least(&rules).ok_or_else(|| format!("「{shown}」から作られる、いちばん小さい集合の形を決められません（等差か等比の並びになるものだけ計算できます）"))?;
    let k_letter = super::letter(sheet, line);
    let text = made.text(&k_letter);
    if !made.inside(&base) {
        return Err(format!("「{shown}」をみたす {base} の部分集合が無いので、共通部分がありません"));
    }
    notes.push(if rules.seeds.is_empty() {
        "始めの元の条件が無いので、空集合が条件をみたし、いちばん小さい".into()
    } else {
        format!("{}。{} から、閉じている演算で作られる、いちばん小さい集合", made.listed(), rules.seeds.iter().map(plain).collect::<Vec<_>>().join("・"))
    });
    // 後ろに残る文（=ℤ など）も、もう 1 度見る
    let out = format!("{}{text}{}", &line[..k], &line[end..]);
    let out = read(&out, sheet, notes)?.unwrap_or(out);
    super::depends(&out, used);
    Ok(Some(out))
}

/// `⦃K⊆ℝ∣条件⦄`・`⦃K∣(K⊆ℝ)∧(条件)⦄` の、文字・数の集合・条件
fn family(text: &str) -> Option<(String, String, Vec<String>)> {
    let sides = split(braced(bare(text))?, |c| c == '∣');
    let [head, cond] = sides.as_slice() else { return None };
    let mut conds: Vec<String> = conjuncts(cond).into_iter().map(String::from).collect();
    let (name, base) = match head.split_once(['⊆', '⊂']) {
        Some((n, b)) => (name_of(n)?, bare(b).to_string()),
        None => {
            let n = name_of(head)?;
            let at = conds.iter().position(|c| c.split_once(['⊆', '⊂']).is_some_and(|(l, r)| name_of(l).as_ref() == Some(&n) && outside(r, |c| "∈∪∩".contains(c)).is_empty()))?;
            let own = conds.remove(at);
            (n, bare(own.split_once(['⊆', '⊂'])?.1).to_string())
        }
    };
    ["ℝ", "ℚ", "ℤ", "ℕ"].contains(&base.as_str()).then_some((name, base, conds))
}

/// 条件の全部が、始めの元か閉じている演算なら、その並び。ほかの条件があれば None
fn rules(name: &str, conds: &[String], sheet: &Sheet, used: &mut Vec<String>) -> Result<Option<Rules>, String> {
    let mut out = Rules { seeds: Vec::new(), ops: Vec::new() };
    let own = |s: &str| name_of(bare(s)).as_deref() == Some(name);
    let number = |e: &Expr, used: &mut Vec<String>| {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        used.extend(names.into_iter().filter(|n| sheet.params.contains_key(n)));
        crate::belongs::exact_rational(e, sheet.params)
    };
    for c in conds {
        let mut t = bare(c);
        let mut vars: Vec<String> = Vec::new();
        while let Some(rest) = t.strip_prefix("@forall") {
            let rest = rest.trim_start();
            let Some(end) = matching(rest).filter(|_| rest.starts_with('(')) else { return Ok(None) };
            let Some((v, over)) = rest[1..end].split_once('∈') else { return Ok(None) };
            let (Some(v), true) = (name_of(v), own(over)) else { return Ok(None) };
            vars.push(v);
            t = bare(rest[end + 1..].trim_start_matches([' ', ',']));
        }
        if vars.len() > 2 {
            return Ok(None);
        }
        for part in split(t, |c| c == '∧' || c == ',') {
            // 始めの元を並べた ⦃1,2⦄⊆K
            if let (true, [(k, c)]) = (vars.is_empty(), outside(part, |c| "⊆⊂".contains(c)).as_slice()) {
                let Some(items) = braced(bare(&part[..*k])).filter(|_| own(&part[k + c.len_utf8()..])) else { return Ok(None) };
                for i in split(items, |c| c == ',') {
                    let Some(q) = crate::parser::parse_with(i, &[]).ok().and_then(|e| number(&e, used)) else { return Ok(None) };
                    out.seeds.push(q);
                }
                continue;
            }
            let signs = outside(part, |c| "∈=<>≤≥⇒⇔∨¬⊆".contains(c));
            let [(k, _)] = signs.as_slice() else { return Ok(None) };
            let Some(value) = part[*k..].strip_prefix('∈').filter(|s| own(s)).map(|_| part[..*k].trim()) else { return Ok(None) };
            let Ok(e) = crate::parser::parse_with(bare(value), &[]) else { return Ok(None) };
            let mut names = Vec::new();
            e.collect_vars(&mut names);
            if names.iter().any(|n| !vars.contains(n) && !sheet.params.contains_key(n)) {
                return Ok(None);
            }
            if !names.iter().any(|n| vars.contains(n)) {
                let Some(q) = number(&e, used) else { return Ok(None) };
                out.seeds.push(q);
                continue;
            }
            if product(&e, &vars) {
                out.ops.push(Op::Product);
                continue;
            }
            let Some([c, p, q]) = affine(&e, &vars, &mut |e| number(e, used)) else {
                return Err(format!("「{}」の {} は、1 次式（x + 1・2x・x − y など）でも積 xy でもないので、作られる集合を決められません", quoted(part), quoted(value)));
            };
            let zero = Rat::ZERO;
            out.ops.push(match (p == zero, q == zero) {
                (false, false) => Op::Two { p, q, c },
                (_, true) => Op::One { a: p, b: c },
                _ => Op::One { a: q, b: c },
            });
        }
    }
    out.seeds.sort();
    out.seeds.dedup();
    Ok(Some(out))
}

/// 積 $xy$ か
fn product(e: &Expr, vars: &[String]) -> bool {
    matches!((e, vars), (Expr::Bin(BinOp::Mul, a, b), [x, y]) if matches!((&**a, &**b), (Expr::Var(p), Expr::Var(q)) if p != q && [x, y].contains(&p) && [x, y].contains(&q)))
}

/// 1 次式の [定数, x の係数, y の係数]
fn affine(e: &Expr, vars: &[String], number: &mut dyn FnMut(&Expr) -> Option<Rat>) -> Option<[Rat; 3]> {
    if !vars.iter().any(|v| e.uses_var(v)) {
        return Some([number(e)?, Rat::ZERO, Rat::ZERO]);
    }
    let zip = |a: [Rat; 3], b: [Rat; 3], f: fn(Rat, Rat) -> Rat| {
        let ([a, b, c], [p, q, r]) = (a, b);
        [f(a, p), f(b, q), f(c, r)]
    };
    let times = |a: [Rat; 3], k: Rat| a.map(|v| v * k.clone());
    let constant = |a: &[Rat; 3]| (a[1] == Rat::ZERO && a[2] == Rat::ZERO).then(|| a[0].clone());
    Some(match e {
        Expr::Var(v) if vars.first() == Some(v) => [Rat::ZERO, Rat::ONE, Rat::ZERO],
        Expr::Var(_) => [Rat::ZERO, Rat::ZERO, Rat::ONE],
        Expr::Neg(a) => times(affine(a, vars, number)?, -Rat::ONE),
        Expr::Bin(BinOp::Add, a, b) => zip(affine(a, vars, number)?, affine(b, vars, number)?, |x, y| x + y),
        Expr::Bin(BinOp::Sub, a, b) => zip(affine(a, vars, number)?, affine(b, vars, number)?, |x, y| x - y),
        Expr::Bin(BinOp::Mul, a, b) => {
            let (a, b) = (affine(a, vars, number)?, affine(b, vars, number)?);
            match (constant(&a), constant(&b)) {
                (Some(k), _) => times(b, k),
                (_, Some(k)) => times(a, k),
                _ => return None,
            }
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let k = constant(&affine(b, vars, number)?).filter(|k| *k != Rat::ZERO)?;
            times(affine(a, vars, number)?, Rat::ONE / k)
        }
        _ => return None,
    })
}

/// 作られた集合
enum Made {
    Finite(Vec<Rat>),
    Runs(Runs),
    /// $p+(s-p)\prod a_i^{k_i}$（s ごと。逆の倍率もあれば k は負にもなる）
    Powers { fixed: Rat, seeds: Vec<Rat>, ratios: Vec<(Rat, bool)> },
}

fn least(r: &Rules) -> Option<Made> {
    // 元を作り続ける（大きさの小さい順に見つけるため、範囲を広げながら）
    let mut limit = r.seeds.iter().map(size).max().unwrap_or(Rat::ZERO) + Rat::from(Int::from(16));
    for _ in 0..5 {
        let (found, cut) = grow(r, &limit);
        if !cut {
            return Some(Made::Finite(found));
        }
        let moves = translations(r, &found);
        if !moves.is_empty() {
            if let Some(runs) = gathered(&found, &moves).filter(|s| closed(s, r)) {
                return Some(Made::Runs(runs));
            }
        } else if let Some(p) = powers(r) {
            return Some(p);
        }
        if found.len() >= FOUND {
            break;
        }
        limit = limit.clone() + limit;
    }
    None
}

fn size(q: &Rat) -> Rat {
    if *q < Rat::ZERO { -q.clone() } else { q.clone() }
}

fn whole(q: &Rat) -> bool {
    as_int(q).is_some()
}

/// 大きさが `limit` までの元を作り続ける。2 つ目は、範囲の外の元か、数の上限で止めたか
fn grow(r: &Rules, limit: &Rat) -> (Vec<Rat>, bool) {
    let mut found: std::collections::BTreeSet<Rat> = r.seeds.iter().cloned().collect();
    let mut queue: Vec<Rat> = r.seeds.clone();
    let mut cut = false;
    while let Some(x) = queue.pop() {
        let mut new = Vec::new();
        for op in &r.ops {
            match op {
                Op::One { a, b } => new.push(a.clone() * x.clone() + b.clone()),
                Op::Two { p, q, c } => {
                    for y in &found {
                        new.push(p.clone() * x.clone() + q.clone() * y.clone() + c.clone());
                        new.push(p.clone() * y.clone() + q.clone() * x.clone() + c.clone());
                    }
                }
                Op::Product => new.extend(found.iter().map(|y| x.clone() * y.clone())),
            }
        }
        for n in new {
            if size(&n) > *limit || n.denominator().bit_len_of() > 64 {
                cut = true;
            } else if !found.contains(&n) {
                if found.len() >= FOUND {
                    return (found.into_iter().collect(), true);
                }
                found.insert(n.clone());
                queue.push(n);
            }
        }
    }
    (found.into_iter().collect(), cut)
}

/// 分母の大きさを見る（割り続けて 0 に近づく元で、終わらなくなるのを止める）
trait Bits {
    fn bit_len_of(&self) -> usize;
}

impl Bits for crate::exact::num::Nat {
    fn bit_len_of(&self) -> usize {
        self.to_string().len() * 10 / 3
    }
}

/// どの元 x にも足してよい数（0 のほか）
fn translations(r: &Rules, found: &[Rat]) -> Vec<Rat> {
    let mut out: Vec<Rat> = Vec::new();
    for op in &r.ops {
        match op {
            Op::One { a, b } if *a == Rat::ONE => out.push(b.clone()),
            Op::Two { p, q, c } => {
                for e in found {
                    if *p == Rat::ONE {
                        out.push(c.clone() + q.clone() * e.clone());
                    }
                    if *q == Rat::ONE {
                        out.push(c.clone() + p.clone() * e.clone());
                    }
                }
            }
            _ => {}
        }
    }
    // 折り返し x ↦ −x + b で挟むと、逆向きの移動
    if r.ops.iter().any(|o| matches!(o, Op::One { a, .. } if *a == -Rat::ONE)) {
        out.extend(out.clone().iter().map(|m| -m.clone()));
    }
    out.retain(|m| *m != Rat::ZERO);
    out.sort_by_key(size);
    out.dedup();
    out
}

/// 見つけた元を、幅の同じ並びにまとめる
fn gathered(found: &[Rat], moves: &[Rat]) -> Option<Runs> {
    let up = moves.iter().find(|m| **m > Rat::ZERO);
    let down = moves.iter().find(|m| **m < Rat::ZERO).map(size);
    let step = match (up, &down) {
        // 両向きなら、公倍数の幅で両側へ続く
        (Some(a), Some(b)) => {
            let q = a.clone() / b.clone();
            // a = (n/d) b → d·a = n·b
            Rat::from(Int::from(q.denominator().clone())) * a.clone()
        }
        (Some(a), None) => a.clone(),
        (None, Some(b)) => b.clone(),
        (None, None) => return None,
    };
    let mut runs = Runs { step, ends: (up.is_some(), down.is_some()), reps: Vec::new() };
    // 上へだけ続くなら小さい元から、下へだけなら大きい元から
    let mut order: Vec<&Rat> = found.iter().collect();
    if runs.ends == (false, true) {
        order.reverse();
    }
    for e in order {
        if !runs.has(e) {
            if runs.reps.len() >= CLASSES {
                return None;
            }
            runs.reps.push(e.clone());
        }
    }
    Some(runs)
}

impl Runs {
    fn has(&self, x: &Rat) -> bool {
        self.reps.iter().any(|e| {
            let k = (x.clone() - e.clone()) / self.step.clone();
            whole(&k) && (k >= Rat::ZERO || self.ends.1) && (k <= Rat::ZERO || self.ends.0)
        })
    }
}

/// 並びの和集合が、全部の演算で閉じているか。並びの元は e + Mk なので、係数が整数なら、代表の値だけを見ればよい
fn closed(s: &Runs, r: &Rules) -> bool {
    let both = s.ends == (true, true);
    // 係数が正の整数なら、片側の並びの中で向きも変わらない
    let keeps = |a: &Rat| whole(a) && (both || *a > Rat::ZERO);
    r.seeds.iter().all(|e| s.has(e))
        && r.ops.iter().all(|op| match op {
            Op::One { a, b } if *a == Rat::ZERO => s.has(b),
            Op::One { a, b } => keeps(a) && s.reps.iter().all(|e| s.has(&(a.clone() * e.clone() + b.clone()))),
            Op::Two { p, q, c } => keeps(p) && keeps(q) && s.reps.iter().all(|e| s.reps.iter().all(|f| s.has(&(p.clone() * e.clone() + q.clone() * f.clone() + c.clone())))),
            Op::Product => {
                whole(&s.step)
                    && s.reps.iter().all(|e| whole(e) && (both || s.ends.0 && *e >= Rat::ZERO))
                    && s.reps.iter().all(|e| s.reps.iter().all(|f| s.has(&(e.clone() * f.clone()))))
            }
        })
}

/// 同じ点を動かさない 1 次式だけの集合・1 つの数の累乗
fn powers(r: &Rules) -> Option<Made> {
    let mut maps: Vec<(Rat, Rat)> = Vec::new();
    for op in &r.ops {
        match op {
            Op::One { a, b } if *a == Rat::ONE && *b == Rat::ZERO => {}
            Op::One { a, b } if *a != Rat::ZERO && *a != Rat::ONE => maps.push((a.clone(), b.clone())),
            // 積だけなら、始めの元が 1 と s のとき s の累乗
            Op::Product if r.ops.iter().all(|o| *o == Op::Product) => {
                let others: Vec<&Rat> = r.seeds.iter().filter(|s| **s != Rat::ONE).collect();
                let [s] = others.as_slice() else { return None };
                let one = r.seeds.contains(&Rat::ONE);
                let first = if one { Rat::ONE } else { (*s).clone() };
                return Some(Made::Powers { fixed: Rat::ZERO, seeds: vec![first], ratios: vec![((*s).clone(), false)] });
            }
            _ => return None,
        }
    }
    let fixed = |(a, b): &(Rat, Rat)| b.clone() / (Rat::ONE - a.clone());
    let p = fixed(maps.first()?);
    if maps.iter().any(|m| fixed(m) != p) {
        return None;
    }
    let mut ratios: Vec<(Rat, bool)> = Vec::new();
    for (a, _) in maps {
        match ratios.iter_mut().find(|r| r.0 == a || r.0.clone() * a.clone() == Rat::ONE) {
            // x ↦ 2x と x ↦ x/2 は、番号が負にもなる 1 つの倍率
            Some(r) => {
                r.1 |= r.0 != a;
                if r.1 && size(&r.0) < Rat::ONE {
                    r.0 = a;
                }
            }
            None => ratios.push((a, false)),
        }
    }
    Some(Made::Powers { fixed: p, seeds: r.seeds.clone(), ratios })
}

/// 説明に出す数
fn plain(q: &Rat) -> String {
    q.to_string().replace('-', "−")
}

fn number(q: &Rat) -> String {
    let t = as_int(q).map_or_else(|| format!("(({})/({}))", q.numerator(), q.denominator()), |i| i.to_string());
    if t.starts_with('-') { format!("({t})") } else { t }
}

impl Made {
    /// 説明に出す、始めのほうの元 {1, 2, 4, 8, …}
    fn listed(&self) -> String {
        let show = |mut v: Vec<Rat>, both: bool, n: usize| {
            v.sort_by_key(size);
            v.dedup();
            v.truncate(n);
            if both {
                v.sort();
            }
            let text = v.iter().map(plain).collect::<Vec<_>>().join(", ");
            if both { format!("{{…, {text}, …}}") } else { format!("{{{text}, …}}") }
        };
        match self {
            Made::Finite(v) => format!("{{{}}}", v.iter().map(plain).collect::<Vec<_>>().join(", ")),
            Made::Runs(r) => {
                let far = |k: i64| r.step.clone() * Rat::from(Int::from(k));
                if r.ends == (true, true) {
                    let near = |e: &Rat| Rat::from((e.clone() / r.step.clone()).round());
                    return show(r.reps.iter().flat_map(|e| (-3..=3).map(move |k| (e, k))).map(|(e, k)| e.clone() - near(e) * r.step.clone() + far(k)).collect(), true, 5);
                }
                let sign = if r.ends.0 { 1 } else { -1 };
                let mut v: Vec<Rat> = r.reps.iter().flat_map(|e| (0..5).map(move |k| (e, k))).map(|(e, k)| e.clone() + far(sign * k)).collect();
                v.sort();
                if !r.ends.0 {
                    v.reverse();
                }
                v.dedup();
                v.truncate(5);
                format!("{{{}, …}}", v.iter().map(plain).collect::<Vec<_>>().join(", "))
            }
            Made::Powers { fixed, seeds, ratios } => {
                let both = ratios.iter().any(|r| r.1);
                let mut v: Vec<Rat> = seeds.iter().map(|s| s.clone() - fixed.clone()).collect();
                for (a, inverse) in ratios {
                    let mut next = Vec::new();
                    for x in &v {
                        let (mut up, mut down) = (x.clone(), x.clone());
                        next.push(x.clone());
                        for _ in 0..4 {
                            up *= a.clone();
                            next.push(up.clone());
                            if *inverse {
                                down /= a.clone();
                                next.push(down.clone());
                            }
                        }
                    }
                    v = next;
                }
                let shrinks = ratios.iter().all(|r| size(&r.0) < Rat::ONE);
                v.sort_by_key(size);
                v.dedup();
                if shrinks {
                    v.reverse();
                }
                if both {
                    // 始めの元のまわり
                    v.retain(|x| seeds.iter().any(|s| { let q = size(x) / size(&(s.clone() - fixed.clone())); q <= size(&ratios[0].0) && q >= Rat::ONE / size(&ratios[0].0) }));
                }
                v.truncate(5);
                let text = v.iter().map(|x| plain(&(x.clone() + fixed.clone()))).collect::<Vec<_>>().join(", ");
                if both { format!("{{…, {text}, …}}") } else { format!("{{{text}, …}}") }
            }
        }
    }

    /// 数の集合 `base` に入るか
    fn inside(&self, base: &str) -> bool {
        let fits = |q: &Rat| match base {
            "ℤ" => whole(q),
            "ℕ" => whole(q) && *q >= Rat::ONE,
            _ => true,
        };
        match self {
            Made::Finite(v) => v.iter().all(fits),
            Made::Runs(r) => r.reps.iter().all(fits) && (base != "ℕ" || !r.ends.1) && (!["ℤ", "ℕ"].contains(&base) || whole(&r.step)),
            Made::Powers { fixed, seeds, ratios } => !["ℤ", "ℕ"].contains(&base) || seeds.iter().all(fits) && *fixed == Rat::ZERO && ratios.iter().all(|r| fits(&r.0) && !r.1),
        }
    }

    fn text(&self, k: &str) -> String {
        match self {
            Made::Finite(v) if v.is_empty() => "∅".into(),
            // 数を並べただけの波括弧は、行ではベクトルとも読めるので、条件の形で
            Made::Finite(v) => format!("⦃{k}∣{k}∈⦃{}⦄⦄", v.iter().map(number).collect::<Vec<_>>().join(",")),
            Made::Runs(r) => r.text(k),
            Made::Powers { fixed, seeds, ratios } => {
                let letters: Vec<String> = (0..ratios.len()).map(|j| if j == 0 { k.to_string() } else { format!("{{rank{}}}", char::from(b'a' + (j % 26) as u8)) }).collect();
                let range = ratios.iter().zip(&letters).map(|(r, l)| if r.1 { format!("({l}∈ℤ)") } else { format!("({l}∈ℤ)∧({l}>=0)") }).collect::<Vec<_>>().join("∧");
                let times = ratios.iter().zip(&letters).map(|(r, l)| format!("({})^({l})", number(&r.0))).collect::<Vec<_>>().join("*");
                let one = |s: &Rat| {
                    let gap = s.clone() - fixed.clone();
                    if gap == Rat::ZERO {
                        return format!("⦃{}⦄", number(s));
                    }
                    let head = if gap == Rat::ONE { times.clone() } else { format!("{}*{times}", number(&gap)) };
                    let head = if *fixed == Rat::ZERO { head } else { format!("{}+{head}", number(fixed)) };
                    format!("⦃{head}∣{range}⦄")
                };
                let all = joined(seeds.iter().map(one).collect());
                // 点 p に限りなく近づく並びは p を含まない。番号が大きい所の丸めた値が p になるので、除いて書いておく
                let near = ratios.iter().any(|r| r.1 || size(&r.0) < Rat::ONE) && !seeds.contains(fixed);
                if near { format!("({all}∖⦃{}⦄)", number(fixed)) } else { all }
            }
        }
    }
}

/// 集合の文の和集合
fn joined(mut v: Vec<String>) -> String {
    if v.len() == 1 { v.remove(0) } else { format!("({})", v.join("∪")) }
}

impl Runs {
    fn text(&self, k: &str) -> String {
        let ends = (self.ends.1, self.ends.0);
        // 元の全部が乗る格子の幅
        let unit = self.reps.iter().fold(self.step.clone(), |g, e| common(&g, &(e.clone() - self.reps[0].clone())));
        let first = self.reps[0].clone();
        if ends == (true, true) || self.reps.len() == 1 {
            // いちばん細かい幅: 代表の全部を保つ移動
            let count = self.step.clone() / unit.clone();
            let n = as_int(&count).and_then(|i| i64::try_from(i).ok()).unwrap_or(1);
            let d = (1..=n).filter(|d| n % d == 0).map(|d| unit.clone() * Rat::from(Int::from(d))).find(|d| self.reps.iter().all(|e| self.has(&(e.clone() + d.clone())))).unwrap_or_else(|| self.step.clone());
            let mut kept: Vec<Rat> = Vec::new();
            for e in &self.reps {
                if !kept.iter().any(|f| whole(&((e.clone() - f.clone()) / d.clone()))) {
                    kept.push(e.clone());
                }
            }
            if ends == (true, true) {
                return joined(kept.iter().map(|e| rule(e, &d, ends, k)).collect());
            }
            return rule(&first, &if self.ends.0 { d } else { -d }, (false, true), k);
        }
        // 片側: はじめのほうの元を並べ、その先は全部の並び
        let way = if self.ends.0 { unit.clone() } else { -unit.clone() };
        // ここから先は、格子の全部が入る所: いちばん遠い代表から 1 つずつ戻る
        let far = self.reps[self.reps.len() - 1].clone();
        let every = as_int(&(self.step.clone() / unit.clone())).is_some_and(|n| n == Int::from(self.reps.len() as i64));
        if every {
            let mut start = far;
            while self.has(&(start.clone() - way.clone())) {
                start -= way.clone();
            }
            let mut before = Vec::new();
            let mut x = first.clone();
            while x != start {
                if self.has(&x) {
                    before.push(number(&x));
                }
                x += way.clone();
            }
            let tail = rule(&start, &way, (false, true), k);
            return if before.is_empty() { tail } else { format!("⦃{k}∣{k}∈(⦃{}⦄∪{tail})⦄", before.join(",")) };
        }
        let step = if self.ends.0 { self.step.clone() } else { -self.step.clone() };
        joined(self.reps.iter().map(|e| rule(e, &step, (false, true), k)).collect())
    }
}

/// 2 つの分数の、公約数（どちらも整数倍になる、いちばん大きい数）
fn common(a: &Rat, b: &Rat) -> Rat {
    let d = Int::from(a.denominator().clone()) * Int::from(b.denominator().clone());
    let scale = Rat::from(d);
    let part = |q: &Rat| as_int(&(q.clone() * scale.clone())).unwrap_or(Int::ZERO);
    Rat::from(gcd(&part(a), &part(b))) / scale.clone()
}
