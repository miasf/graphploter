//! 有限の位相群の行 $(G,m,T)$・$(G,T,m)$・$(G,+,T)$: 群か、積 $G\times G\to G$ と逆元 $G\to G$ が連続かを、反例の開集合つきで答える。

use super::super::set_of_sets::{name_of, split};
use super::super::Row;
use super::{holds_sets, written, Pair, Space};
use crate::scene::Scene;

/// 演算: 2 変数の関数の名前か、記号
enum Product {
    Named(String),
    Sign(char),
}

impl Product {
    fn read(t: &str) -> Option<Product> {
        let mut cs = t.trim().chars();
        match (cs.next()?, cs.next()) {
            (c @ ('+' | '*' | '×'), None) => Some(Product::Sign(c)),
            _ => name_of(t).filter(|n| crate::expand::is_defined(n)).map(Product::Named),
        }
    }

    fn shown(&self) -> String {
        match self {
            Product::Named(n) => crate::expand::screen_name(n),
            Product::Sign('*') => "·".into(),
            Product::Sign(c) => c.to_string(),
        }
    }

    /// `n`: $\mathbb Z/n\mathbb Z$ の代表元のときの法
    fn text(&self, a: &str, b: &str, n: Option<usize>) -> String {
        match self {
            Product::Named(f) => format!("{}({a},{b})", crate::views::written(f)),
            Product::Sign(c) => {
                let c = if *c == '+' { '+' } else { '*' };
                n.map_or_else(|| format!("({a}){c}({b})"), |n| format!("mod(({a}){c}({b}),{n})"))
            }
        }
    }
}

/// 行の 3 つの成分: 空間と演算
fn parts(text: &str) -> Option<(Pair, Product)> {
    let t = text.trim();
    let inner = t.strip_prefix('(')?.strip_suffix(')')?;
    let [g, a, b] = split(inner, |c| c == ',')[..] else { return None };
    let (family, product) = match (holds_sets(a), holds_sets(b)) {
        (true, false) => (a, b),
        (false, true) => (b, a),
        _ => return None,
    };
    let pair = Pair { name: None, first: g.trim().into(), second: family.trim().into() };
    pair.is_space().then_some(())?;
    Some((pair, Product::read(product)?))
}

/// 積の表。閉じていなければ、台に無い値の文
fn table(space: &Space, m: &Product, n: Option<usize>) -> Result<Vec<Vec<usize>>, String> {
    let names = &space.names;
    let at = |i: usize, j: usize| -> Result<usize, String> {
        let (a, b) = (super::item_text(&space.points[i])?, super::item_text(&space.points[j])?);
        let v = super::super::set_of_sets::item_of(&m.text(&a, &b, n))?;
        space.at(&v).ok_or_else(|| format!("{} と {} の積 {} が台に入りません", names[i], names[j], v.text()))
    };
    (0..names.len()).map(|i| (0..names.len()).map(|j| at(i, j)).collect()).collect()
}

/// 群でない理由。群なら、逆元の番号
fn inverses(t: &[Vec<usize>], names: &[String]) -> Result<Vec<usize>, String> {
    let n = t.len();
    for a in 0..n {
        for b in 0..n {
            if let Some(c) = (0..n).find(|c| t[t[a][b]][*c] != t[a][t[b][*c]]) {
                return Err(format!("結合律が {}, {}, {} で成り立ちません", names[a], names[b], names[c]));
            }
        }
    }
    let one = (0..n).find(|e| (0..n).all(|a| t[*e][a] == a && t[a][*e] == a)).ok_or("単位元がありません")?;
    (0..n).map(|a| (0..n).find(|b| t[a][*b] == one && t[*b][a] == one).ok_or_else(|| format!("{} の逆元がありません", names[a]))).collect()
}

pub(super) fn row(row: &Row, text: &str) -> Result<Option<Scene>, String> {
    let Some((pair, m)) = parts(text) else { return Ok(None) };
    let shown = format!("({}, {}, {})", written(&pair.first), m.shown(), written(&pair.second));
    let space = pair.space()?.checked(&written(&pair.second)).map_err(|e| format!("{shown}: {e}"))?;
    let modulus = crate::textbook::residues(&pair.first).map(|_| space.points.len());
    if let Product::Named(n) = &m {
        crate::expand::note_used(n);
    }
    let names = &space.names;
    let near = space.near();
    let group = table(&space, &m, modulus).and_then(|t| inverses(&t, names).map(|i| (t, i)));
    let mut scene = super::figure(row, &shown, Some(&pair), &space);
    let (t, inverse) = match group {
        Ok(g) => g,
        Err(why) => {
            scene.kind = format!("成り立たない（偽）: {shown} は位相群でない（群でない: {why}）");
            return Ok(Some(scene));
        }
    };
    let n = names.len();
    // 積の逆像が開集合でない所: 点 (i, j) の最小の近傍から、積の最小の近傍の外へ出る組
    let torn = (0..n * n).map(|k| (k / n, k % n)).find(|(i, j)| space.members(near[*i]).any(|a| space.members(near[*j]).any(|b| near[t[*i][*j]] >> t[a][b] & 1 == 0)));
    let turned = (0..n).find(|i| space.members(near[*i]).any(|a| near[inverse[*i]] >> inverse[a] & 1 == 0));
    scene.kind = match (torn, turned) {
        (None, None) => format!("成り立つ（真）: {shown} は位相群（積 G×G → G と逆元 G → G が連続）"),
        (Some((i, j)), _) => {
            let open = near[t[i][j]];
            let back: Vec<String> = (0..n * n).filter(|k| open >> t[k / n][k % n] & 1 == 1).map(|k| format!("({}, {})", names[k / n], names[k % n])).collect();
            format!("成り立たない（偽）: {shown} は位相群でない（積が連続でない: 開集合 {} の逆像 {{{}}} が、G×G の開集合でない）", space.tell(open), back.join(", "))
        }
        (None, Some(i)) => {
            let open = near[inverse[i]];
            let back = (0..n).filter(|k| open >> inverse[*k] & 1 == 1).fold(0u64, |c, k| c | 1 << k);
            format!("成り立たない（偽）: {shown} は位相群でない（逆元が連続でない: 開集合 {} の逆像 {} が、開集合でない）", space.tell(open), space.tell(back))
        }
    };
    // 位相群なら、平行移動は同相写像
    let moved = (0..n).find_map(|g| space.sets.iter().map(|u| (g, *u, space.members(*u).fold(0u64, |c, k| c | 1 << t[g][k]))).find(|x| !space.has(x.2)));
    match moved {
        Some((g, u, v)) => scene.note(format!("平行移動 x ↦ {} で、開集合 {} が {} に移り、開集合でなくなる", m.text(&names[g], "x", None).replace('*', "·"), space.tell(u), space.tell(v))),
        None => scene.note("平行移動は、どれも開集合を開集合に移す（群のすべての点で、近くの様子が同じ）"),
    }
    Ok(Some(scene))
}
