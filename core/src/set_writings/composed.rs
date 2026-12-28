//! その場で書いた関係の合成 $R\circ S=\{(x,z)\mid\exists y,\ (x,y)\in S,\ (y,z)\in R\}$（写像の合成と同じく、**右の $S$ を先に使う**）。
//!
//! | $R$ | $S$ | $R\circ S$ |
//! |---|---|---|
//! | $\{(x,f(x))\mid x\in D\}$・$\{(x,y)\mid y=f(x)\}$ | $\{(a(s),b(s))\mid s\in E\}$ | $\{(a(s),f(b(s)))\mid s\in E,\ b(s)\in D\}$（いつも成り立つ $b(s)\in D$ は書かない） |
//! | 組の並び | 組の並び | つながる組の並び |
//! | ほかの組の集合 | $\{(s,b(s))\mid s\in E\}$ | $\{(s,z)\mid s\in E,\ (b(s),z)\in R\}$ |
//! | ほかの組の集合 | 同じ | $\exists y$ の定義のとおり（行の全体が合成だけのとき。等式などの中は、今までの関係の道が読む） |
//!
//! 名前で書いた $R\circ S$ は、どちらの行も 1 つ目と 2 つ目の形のときだけ直す（ほかは、今までの関係の道）

use super::{braced, builder, conditions, factor, factor_before, placed, rational, tuple, Page, Told};
use crate::exact::poly::to_poly;
use crate::generic::Scan;
use crate::textbook::index_sets::put;
use crate::views::set_of_sets::{bare, name_of, split};

/// 組の集合の形
enum Pairs<'a> {
    /// 並べた組
    Listed(Vec<(&'a str, &'a str)>),
    /// `(a(s),b(s))`、s∈E（E が無ければ ℝ）と、残りの条件
    /// `graph` は、グラフ {(x,y) ∣ y=f(x)} の形で書いたときの y
    Traced { letter: &'a str, a: &'a str, b: &'a str, over: &'a str, more: Vec<&'a str>, graph: Option<&'a str> },
    Other,
}

fn pairs(text: &str) -> Option<Pairs<'_>> {
    let inner = braced(text)?;
    let Some((head, cond)) = builder(text) else {
        let items: Option<Vec<(&str, &str)>> = split(inner, |c| c == ',').into_iter().map(|p| tuple(p).filter(|v| v.len() == 2).map(|v| (v[0], v[1]))).collect();
        return items.map(Pairs::Listed);
    };
    let v = tuple(head).filter(|v| v.len() == 2)?;
    let mut parts = conditions(cond);
    // y = f(x)
    if name_of(v[0]).as_deref() == Some(v[0]) && name_of(v[1]).as_deref() == Some(v[1]) {
        if let [one] = parts[..] {
            if let Some((l, r)) = one.split_once('=').filter(|(l, r)| !l.ends_with(['<', '>']) && !r.contains(['=', '<', '>', '∈'])) {
                let body = if bare(l) == v[1] { r } else if bare(r) == v[1] { l } else { return Some(Pairs::Other) };
                if !crate::generic::uses(body, v[1]) {
                    return Some(Pairs::Traced { letter: v[0], a: v[0], b: body.trim(), over: "ℝ", more: Vec::new(), graph: Some(v[1]) });
                }
            }
        }
        return Some(Pairs::Other);
    }
    // 動く文字 1 つ
    let names = Scan::new(head)?.names();
    let at = parts.iter().position(|p| p.split_once('∈').is_some_and(|(l, _)| names.iter().any(|n| n == l.trim())))?;
    let (letter, over) = parts.remove(at).split_once('∈')?;
    let letter = letter.trim();
    Some(Pairs::Traced { letter, a: v[0], b: v[1], over: over.trim(), more: parts, graph: None })
}

/// 式 `b` の値が、s∈`over` のときいつも `into` に入るか
fn stays(b: &str, letter: &str, over: &str, into: &str, page: &Page) -> bool {
    if into == "ℝ" {
        return true;
    }
    if bare(b) == letter && over == into {
        return true;
    }
    // 整数係数の多項式は、整数を整数に写す。分数係数なら、有理数を有理数に
    let whole = matches!((over, into), ("ℤ" | "ℕ", "ℤ"));
    if !whole && !matches!((over, into), ("ℤ" | "ℕ" | "ℚ", "ℚ")) {
        return false;
    }
    let Some(p) = crate::exact::convert_source_with(b, page.params, 50_000).0.ok().and_then(|c| to_poly(&c.term, letter)) else { return false };
    // 整数係数か: 原始の因数を掛け戻した係数を、点の値の差分で見る（次数 + 1 個の整数で整数なら、どの整数でも整数）
    !whole || (0..=p.deg().max(0) as i64).all(|k| p.eval(&crate::exact::num::Rat::from(k)).denominator().is_one())
}

/// R∘S の文（`alone` は、行の全体が合成か）
fn composed(r: &str, s: &str, alone: bool, page: &Page) -> Option<String> {
    let (f, g) = (pairs(r)?, pairs(s)?);
    if let (Pairs::Listed(f), Pairs::Listed(g)) = (&f, &g) {
        let same = |a: &str, b: &str| match (rational(a, page.params), rational(b, page.params)) {
            (Some(a), Some(b)) => a == b,
            _ => a.replace(' ', "") == b.replace(' ', ""),
        };
        let mut out: Vec<(&str, &str)> = Vec::new();
        for (x, y) in g {
            for (u, z) in f {
                if same(y, u) && !out.iter().any(|o| same(o.0, x) && same(o.1, z)) {
                    out.push((x, z));
                }
            }
        }
        if out.is_empty() {
            return Some("∅".into());
        }
        return Some(format!("⦃{}⦄", out.iter().map(|(x, z)| format!("({x},{z})")).collect::<Vec<_>>().join(",")));
    }
    if let (Pairs::Traced { letter, a, b, over, more, .. }, Pairs::Traced { letter: s, a: p, b: q, over: e, more: rest, graph }) = (&f, &g) {
        if bare(a) == *letter {
            let mut conds = vec![format!("{s}∈{e}")];
            conds.extend(rest.iter().map(|c| c.to_string()));
            if !stays(q, s, e, over, page) {
                conds.push(format!("({q})∈{over}"));
            }
            let value = format!("({q})");
            for c in more {
                conds.push(put(c, letter, &value)?);
            }
            let z = simple(&put(b, letter, &value)?, page);
            // 曲線の形で書いてあれば、曲線の形で
            if let (Some(y), 1) = (graph, conds.len()) {
                return Some(format!("⦃({p},{y})∣{y}={z}⦄"));
            }
            return Some(format!("⦃({p},{z})∣{}⦄", conds.join(", ")));
        }
    }
    let busy = format!("{r} {s}");
    if let Pairs::Traced { letter, a, b, over, more, .. } = &g {
        if bare(a) == *letter {
            // 途中の点は (s, b(s)) だけなので、∃ が要らない
            let z = ["y", "z", "v", "w"].into_iter().find(|l| l != letter && !page.params.contains_key(*l) && !crate::generic::uses(b, l))?;
            let more = more.iter().map(|c| format!(", {c}")).collect::<String>();
            return Some(format!("⦃({letter},{z})∣{letter}∈{over}{more}, ((({b}),{z})∈{r})⦄"));
        }
    }
    // 定義のとおり。∃ の文字は、座標でない文字で
    let y = page.letter(&busy, &["s", "v", "b", "u", "w"]).filter(|_| alone && !page.params.contains_key("x") && !page.params.contains_key("y"))?;
    Some(format!("⦃(x,y)∣@exists({y}) (((x,{y})∈{s})∧(({y},y)∈{r}))⦄"))
}

/// 1 文字の多項式は、展開した式に
fn simple(text: &str, page: &Page) -> String {
    let read = || {
        let t = crate::exact::convert_source_with(text, page.params, 50_000).0.ok()?.term;
        let names = Scan::new(text)?.names();
        let [v] = names.as_slice() else { return None };
        if page.params.contains_key(v) {
            return None;
        }
        Some(crate::exact::latex::to_engine(&crate::exact::poly::from_poly(&to_poly(&t, v)?, v)))
    };
    read().unwrap_or_else(|| text.to_string())
}

pub(super) fn read(line: &str, page: &Page, told: &mut Told) -> Result<Option<String>, String> {
    if !line.contains('∘') {
        return Ok(None);
    }
    let mut out = line.to_string();
    let (mut from, mut changed) = (0, false);
    // 左から順に（合成は結合法則が成り立つ）
    while let Some(k) = out[from..].find('∘').map(|k| k + from) {
        from = k + '∘'.len_utf8();
        let Some(a) = factor_before(&out[..k]) else { continue };
        let Some(len) = factor(&out[from..]) else { continue };
        let (left, right) = (out[a..k].trim(), out[from..from + len].trim());
        let literal = |t: &str| braced(bare(t)).is_some();
        let mut own = Told::default();
        let (r, s) = (page.spelled(left, &mut own).to_string(), page.spelled(right, &mut own).to_string());
        let traced = |t: &str| matches!(pairs(t), Some(Pairs::Traced { .. }));
        if !(literal(left) || literal(right)) && !(traced(&r) && traced(&s)) {
            continue;
        }
        let alone = out[..a].trim().is_empty() && out[from + len..].trim().is_empty();
        // 名前で書いた、グラフどうしの合成だけの行と、それに名前を付けた行は、写像の合成の図（代入した式も言う）
        let named = out[from + len..].trim().is_empty() && out[..a].trim().strip_suffix('=').is_some_and(|n| name_of(n).is_some());
        let graph = |t: &str| matches!(pairs(t), Some(Pairs::Traced { graph: Some(_), .. }));
        if (alone || named) && !literal(left) && !literal(right) && graph(&r) && graph(&s) {
            continue;
        }
        let Some(new) = composed(&r, &s, alone, page) else { continue };
        own.names.iter().for_each(|n| told.uses(n));
        let before = out[..a].to_string();
        out = placed(&before, &new, &out[from + len..]);
        from = before.len();
        changed = true;
    }
    if changed {
        told.note("関係の合成 R∘S は、写像の合成と同じく、右の S を先に使います: {(x, z) ∣ ある y で (x, y) ∈ S, (y, z) ∈ R}");
    }
    Ok(changed.then_some(out))
}
