//! 構造の間の写像と、群の作用。
//!
//! - 矢印の写像 $f:G\to H,\ x\mapsto2x$ の両側が構造（か $\mathbb Z/n\mathbb Z$）なら、値を余りにそろえ、演算を保つか（準同型か）を注に書く
//! - $\ker f$・$\operatorname{im}f$ は、$\{x\in G\mid f(x)=e_H\}$・$f(G)$ に直す
//! - 剰余類の全体 $G/H$
//! - 作用 $A=(G,X,\cdot)$ の法則と、軌道の図

use super::draw::Graph;
use super::laws::{self, Found, Outcome};
use super::{elements, letters};
use crate::algebra::eval::{open_table, single_sign, subset, Elem, Opened};
use crate::algebra::{hidden, Asked, Shape, Source, World};
use crate::eval::Params;
use crate::exact::num::Rat;
use crate::expand::pretty_name;
use crate::scene::Scene;
use crate::value_logic::finite::Truth;
use crate::views::Row;

/// 矢印の写像の両側（構造の名前か、`ℤ/6ℤ` の n）
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Sides {
    pub from: Side,
    pub to: Side,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Side {
    /// 構造の名前と、台の集合の文
    Named(String, String),
    Residues(u64),
}

impl Side {
    /// 計算エンジンの文の集合
    fn set(&self) -> String {
        match self {
            Side::Named(_, set) => set.clone(),
            Side::Residues(n) => hidden(&format!("ℤ{n}"), "set"),
        }
    }

    /// $\mathbb Z/n\mathbb Z$ の台の、隠れた定義の行
    pub(crate) fn definition(&self) -> Option<String> {
        let Side::Residues(n) = self else { return None };
        Some(format!("{}=(⦃{}⦄)", self.set(), (0..*n).map(|k| k.to_string()).collect::<Vec<_>>().join(",")))
    }

    /// 単位元の文
    fn unit(&self) -> String {
        match self {
            Side::Named(n, _) => format!("{{e_{n}}}"),
            Side::Residues(_) => "0".into(),
        }
    }
}

/// 矢印の行 `@arrow f=⦃(x,y)∣((x,y)∈A×B)∧(y=…)⦄` の、名前・A・B・右辺と、右辺の後ろ
fn parts(line: &str) -> Option<(String, String, String, String)> {
    let (left, right) = line.trim().strip_prefix("@arrow")?.split_once('=')?;
    let body = right.trim().strip_prefix("⦃(x,y)∣((x,y)∈")?.strip_suffix(")⦄")?;
    let (sets, rule) = body.split_once(")∧(y=")?;
    let (a, b) = sets.split_once('×')?;
    (!b.contains('×')).then(|| (left.trim().to_string(), a.trim().to_string(), b.trim().to_string(), rule.trim().to_string()))
}

/// 矢印の写像の行を、両側の構造に合わせて直す。関係ない行は None
pub(crate) fn arrow(line: &str, side: &dyn Fn(&str) -> Option<(Side, Option<u64>)>) -> Option<(String, String, Sides)> {
    let (name, a, b, rule) = parts(line)?;
    let ((from, _), (to, n)) = (side(&a)?, side(&b)?);
    let rule = n.map_or(rule.clone(), |n| format!("mod({rule},{n})"));
    let text = format!("@arrow {name}=⦃(x,y)∣((x,y)∈{}×{})∧(y={rule})⦄", from.set(), to.set());
    Some((crate::expand::set_def_name(&name), text, Sides { from, to }))
}

/// `@ker f`・`Im f` を、集合の文に（f が構造の間の写像のとき）
pub(crate) fn kernels(line: &str, arrows: &std::collections::BTreeMap<String, Sides>) -> Option<String> {
    let mut out = line.to_string();
    for (f, s) in arrows {
        let w = crate::views::written(f);
        for (head, new) in [("@ker", format!("⦃x∣(x∈{})∧({w}(x)={})⦄", s.from.set(), s.to.unit())), ("Im", format!("{w}({})", s.from.set()))] {
            for old in [format!("{head} {w}"), format!("{head}({w})"), format!("{head} ({w})")] {
                while let Some(at) = out.find(&old) {
                    let after = out[at + old.len()..].chars().next();
                    if after.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '(') {
                        break;
                    }
                    out.replace_range(at..at + old.len(), &new);
                }
            }
        }
    }
    (out != line).then_some(out)
}

/// 演算の表（$\mathbb Z/n\mathbb Z$ だけなら和の表）と、演算の記号
fn side_table(side: &Side, params: &Params) -> Option<(Opened, char)> {
    match side {
        Side::Named(k, _) => {
            let s = crate::algebra::world().source(k).ok()?;
            let o = open_table(k, params).ok()??;
            (s.shape == Shape::One && o.n > 0).then(|| (o, single_sign(&s)))
        }
        Side::Residues(n) => {
            let n = *n as u32;
            let elems = (0..n).map(|k| Elem::Num(Rat::from(crate::exact::num::Int::from(k)))).collect();
            let a = crate::algebra::from_tables("", elems, Default::default());
            Some((Opened { a, n: n as usize, tables: vec![(0..n * n).map(|k| (k / n + k % n) % n).collect()] }, '+'))
        }
    }
}

/// 矢印の写像の行（`source`）が構造の間の写像なら、演算を保つかを注に書く
pub(crate) fn note(source: &str, params: &Params) {
    let Some(name) = source.trim().strip_prefix("@arrow").and_then(|l| l.split_once('=')).map(|x| crate::expand::set_def_name(x.0.trim())) else { return };
    let world = crate::algebra::world();
    if let Some(told) = world.arrow(&name).and_then(|s| preserved(params, &name, s)) {
        crate::expand::add_note(&told);
    }
}

/// 演算を保つか
fn preserved(params: &Params, name: &str, sides: &Sides) -> Option<String> {
    let ((g, s), (h, t)) = (side_table(&sides.from, params)?, side_table(&sides.to, params)?);
    if g.n > 400 {
        return None;
    }
    let f = crate::parser::parse_with(&format!("{}(x)", crate::views::written(name)), &crate::expand::names()).ok()?;
    let mut truth = Truth::new(params);
    let mut at = Vec::new();
    for a in &g.a.elems[..g.n] {
        let Elem::Num(v) = a else { return None };
        let y = truth.value_at(&[("x".into(), v.clone())], &f)?;
        at.push(h.a.index(&Elem::Num(y)).filter(|y| (*y as usize) < h.n)?);
    }
    let name = pretty_name(name);
    for a in 0..g.n {
        for b in 0..g.n {
            let v = g.tables[0][a * g.n + b] as usize;
            if v >= g.n {
                return None;
            }
            let (l, r) = (at[v], h.tables[0][at[a] as usize * h.n + at[b] as usize]);
            if l != r {
                let (x, y) = (g.a.text(a as u32), g.a.text(b as u32));
                return Some(format!("× 演算を保たない（反例 a = {x}, b = {y}: {name}(a {s} b) = {}、{name}(a) {t} {name}(b) = {}）", h.a.text(l), super::text(&h, r)));
            }
        }
    }
    let mut seen = at.clone();
    seen.sort_unstable();
    seen.dedup();
    let more = match (seen.len() == g.n, seen.len() == h.n) {
        (true, true) => "。1 対 1 で全部に届く（同型）",
        (true, false) => "。1 対 1",
        (false, true) => "。全部の元に届く",
        _ => "",
    };
    Some(format!("○ 演算を保つ: {name}(a {s} b) = {name}(a) {t} {name}(b)（{} 組の全部で確かめた。準同型）{more}", g.n * g.n))
}

/// 剰余類の全体 $G/H$ の行
pub(crate) fn cosets(row: &Row, k: &str, h: &Asked, written: &str) -> Result<Scene, String> {
    let name = pretty_name(k);
    let Some(o) = open_table(k, row.params)? else { return Ok(Scene::new(format!("{name} の表を作っている途中"))) };
    if o.n == 0 || !laws::is_group(&o, 0) {
        return Err(format!("{name}/{written} は、{name} が元の有限個の群のときに使えます（{name} の行で、壊れている法則を見てください）"));
    }
    let sign = single_sign(&*crate::algebra::world().source(k)?);
    let sub = subset(k, h, row.params)?;
    let op = |a: u32, b: u32| o.tables[0][a as usize * o.n + b as usize];
    let tell = |v: &[u32]| format!("{{{}}}", v.iter().map(|a| o.a.text(*a)).collect::<Vec<_>>().join(", "));
    let e = laws::unit(&o, 0).ok_or("単位元がありません")?;
    if let Some((a, b)) = sub.iter().flat_map(|a| sub.iter().map(move |b| (*a, *b))).find(|(a, b)| !sub.contains(&op(*a, *b))) {
        return Err(format!("{} は {name} の部分群ではありません（{} {sign} {} = {} が入っていません）", tell(&sub), o.a.text(a), o.a.text(b), o.a.text(op(a, b))));
    }
    if !sub.contains(&e) {
        return Err(format!("{} は {name} の部分群ではありません（単位元 {} が入っていません）", tell(&sub), o.a.text(e)));
    }
    let side = |left: bool| {
        let mut out: Vec<Vec<u32>> = Vec::new();
        for a in 0..o.n as u32 {
            if !out.iter().any(|c| c.contains(&a)) {
                let mut c: Vec<u32> = sub.iter().map(|b| if left { op(a, *b) } else { op(*b, a) }).collect();
                c.sort_unstable();
                out.push(c);
            }
        }
        out
    };
    let (left, right) = (side(true), side(false));
    let normal = left.iter().all(|c| right.contains(c));
    let mut s = Scene::new(format!("剰余類 {name}/{written}（{} 個。1 つに元 {} 個）", left.len(), sub.len()));
    s.note(format!("a {sign} H: {}", left.iter().take(12).map(|c| tell(c)).collect::<Vec<_>>().join("、")));
    match left.iter().find(|c| !right.contains(c)) {
        None => s.note("左の剰余類 a H と右の剰余類 H a が同じ（正規部分群）なので、剰余類どうしの演算が決まる"),
        Some(c) => {
            let a = c[0];
            let r = right.iter().find(|r| r.contains(&a)).cloned().unwrap_or_default();
            s.note(format!("左と右の剰余類が違う（a = {}: a {sign} H = {}、H {sign} a = {}）ので、剰余類どうしの演算は決まらない", o.a.text(a), tell(c), tell(&r)));
        }
    }
    if row.draw {
        // 元を剰余類ごとに並べ直した演算の表。色は、値の入る剰余類
        super::draw::coset_table(&mut s, &o, &left, sign);
        s.note(if normal { "絵は、剰余類ごとに並べた演算の表。色は、値の入る剰余類。四角のかたまりが 1 色なら、剰余類どうしの演算" } else { "絵は、剰余類ごとに並べた演算の表。色は、値の入る剰余類。四角のかたまりの中で色が混ざる所がある" });
    }
    Ok(s)
}

/// 作用 $A=(G,X,\cdot)$
pub(crate) fn action(row: &Row, k: &str, s: &Source, name: &str) -> Result<Scene, String> {
    let (c, x) = (s.carrier.as_ref().ok_or("台がありません")?, s.other.as_ref().ok_or("作用を受ける集合がありません")?);
    let (group, points) = (elements(k, c, row.params)?.0, elements(k, x, row.params)?.0);
    let numbers = |v: &[Elem]| -> Result<Vec<Vec<Rat>>, String> {
        v.iter()
            .map(|e| match e {
                Elem::Num(v) => Ok(vec![v.clone()]),
                Elem::Tuple(v) => Ok(v.clone()),
                _ => Err(format!("{name} の元は、数か数の組にしてください")),
            })
            .collect()
    };
    let (gs, xs) = (numbers(&group)?, numbers(&points)?);
    let vars = letters(&[gs[0].len(), xs[0].len()]).ok_or("元の成分が多すぎます")?.concat();
    let e = crate::parser::parse_with(&format!("{}({})", hidden(k, "act"), vars.join(",")), &crate::expand::names()).map_err(|e| format!("{name} の作用の式を読めません: {e}"))?;
    let mut truth = Truth::new(row.params);
    let shown = crate::algebra::from_tables(k, points.clone(), Default::default());
    let named = crate::algebra::from_tables(k, group.clone(), Default::default());
    let point = |a: usize| shown.text(a as u32);
    let of = |a: usize| named.text(a as u32);
    // 行き先（台の外なら None）
    let mut to: Vec<Option<usize>> = Vec::new();
    let mut escaped = None;
    for (a, g) in gs.iter().enumerate() {
        for (b, x) in xs.iter().enumerate() {
            let env: Vec<(String, Rat)> = vars.iter().cloned().zip(g.iter().chain(x).cloned()).collect();
            let v = truth.value_at(&env, &e);
            let at = v.as_ref().and_then(|v| points.iter().position(|p| *p == Elem::Num(v.clone())));
            if at.is_none() && escaped.is_none() {
                escaped = Some(match v {
                    Some(v) => format!("{} ・ {} = {v} が X に入りません", of(a), point(b)),
                    None => format!("{} ・ {} の値が決まりません", of(a), point(b)),
                });
            }
            to.push(at);
        }
    }
    crate::expand::note_params(&truth.used);
    let n = xs.len();
    let go = |a: usize, x: usize| to[a * n + x];
    let mut found = vec![Found::new("X に閉じている", escaped.map_or(Outcome::Holds((gs.len() * n) as u64), Outcome::Fails))];
    let table = s.group.as_ref().and_then(|g| open_table(g, row.params).ok().flatten()).filter(|o| o.n == gs.len());
    let mut broken: Vec<(usize, usize)> = Vec::new();
    match &table {
        Some(o) => {
            let e = laws::unit(o, 0);
            found.push(match e {
                None => Found::new("単位元は動かさない", Outcome::Open("群の単位元が無い".into())),
                Some(e) => match (0..n).find(|&x| go(e as usize, x) != Some(x)) {
                    None => Found::new("単位元は動かさない", Outcome::Holds(n as u64)),
                    Some(x) => {
                        broken.push((e as usize, x));
                        Found::new("単位元は動かさない", Outcome::Fails(format!("e = {}, x = {}: e ・ x = {}", of(e as usize), point(x), go(e as usize, x).map_or("X の外".into(), point))))
                    }
                },
            });
            let m = gs.len();
            let bad = (0..m * m * n).find_map(|i| {
                let (a, b, x) = (i / (m * n), i / n % m, i % n);
                let ab = o.tables[0][a * m + b] as usize;
                if ab >= m {
                    return None;
                }
                let (l, r) = (go(ab, x)?, go(a, go(b, x)?)?);
                (l != r).then_some((a, b, x, l, r))
            });
            let sign = s.group.as_ref().and_then(|g| crate::algebra::world().source(g).ok()).map_or('∘', |s| single_sign(&s));
            found.push(match bad {
                None if found[0].out.holds() => Found::new("続けて動かすのと、演算してから動かすのが同じ", Outcome::Holds((m * m * n) as u64)),
                None => Found::new("続けて動かすのと、演算してから動かすのが同じ", Outcome::Open("X の外に出る組があって、決まらない".into())),
                Some((a, b, x, l, r)) => Found::new(
                    "続けて動かすのと、演算してから動かすのが同じ",
                    Outcome::Fails(format!("g = {0}, h = {1}, x = {2}: (g {sign} h) ・ x = {3}、g ・ (h ・ x) = {4}", of(a), of(b), point(x), point(l), point(r))),
                ),
            });
        }
        None => found.push(Found::new("単位元と、続けて動かすこと", Outcome::Open("1 つ目を G = (台, 演算) の行の名前にすると調べます".into()))),
    }
    // 軌道
    let mut orbit: Vec<Option<usize>> = vec![None; n];
    let mut count = 0;
    for x in 0..n {
        if orbit[x].is_none() {
            let mut rest = vec![x];
            while let Some(y) = rest.pop() {
                if orbit[y].is_none() {
                    orbit[y] = Some(count);
                    rest.extend((0..gs.len()).filter_map(|a| go(a, y)));
                }
            }
            count += 1;
        }
    }
    let mut out = Scene::new(format!("構造 {name}（作用。元 {} 個が、{n} 個の点を動かす）", gs.len()));
    super::tell(&mut out, &found);
    if found.iter().all(|f| f.out.holds()) {
        let of = |c: usize| format!("{{{}}}", (0..n).filter(|x| orbit[*x] == Some(c)).map(point).collect::<Vec<_>>().join(", "));
        out.note(format!("軌道は {count} 個: {}{}", (0..count.min(8)).map(of).collect::<Vec<_>>().join("、"), if count > 8 { "…" } else { "" }));
    }
    if !row.draw {
        return Ok(out);
    }
    let names: Vec<String> = (0..n).map(point).collect();
    let mut g = Graph::circle(&(0..n).collect::<Vec<_>>(), &names);
    for x in 0..n {
        g.tones[x] = orbit[x].map_or(0, |c| (c % 8) as u8 + 1);
    }
    // 動かす元（⚙ の gens。書いていなければ、いちばん多くの点を動かす元）
    let chosen: Vec<usize> = match row.settings.text("gens").map(str::trim).filter(|t| !t.is_empty()) {
        Some(t) => crate::views::split_args(t)
            .unwrap_or_default()
            .iter()
            .map(|a| named.element(&a.text, row.params).map(|k| k as usize).ok_or_else(|| format!("{} は、動かす側の元ではありません", a.text)))
            .collect::<Result<_, _>>()?,
        None => (0..gs.len()).rev().max_by_key(|&a| (0..n).filter(|&x| go(a, x).is_some_and(|y| y != x)).count()).into_iter().collect(),
    };
    for (j, &a) in chosen.iter().enumerate() {
        for x in 0..n {
            if let Some(y) = go(a, x) {
                let lit = broken.contains(&(a, x));
                g.arrow(&mut out, x, y, j as u8 + 1, lit, x != y && go(a, y) == Some(x));
            }
        }
    }
    out.note(format!("矢印は x → g ・ x（g = {}。⚙ で選べます）。同じ色の点は同じ軌道", chosen.iter().map(|a| of(*a)).collect::<Vec<_>>().join("、")));
    g.nodes(&mut out);
    Ok(out)
}

/// 行の文から、矢印の両側を読む（構造の名前・ℤ/nℤ）
pub(crate) fn side(world: &World, t: &str, modulus: &dyn Fn(&str) -> Option<u64>) -> Option<(Side, Option<u64>)> {
    if let Some(n) = crate::algebra::residues(t) {
        let n = modulus(n)?;
        return Some((Side::Residues(n), Some(n)));
    }
    let name = crate::views::unwritten(t);
    let s = world.source(&name).ok().filter(|s| matches!(s.shape, Shape::One | Shape::Two))?;
    let set = world.set_name(&name).ok()?;
    Some((Side::Named(name, set), s.modulus))
}
