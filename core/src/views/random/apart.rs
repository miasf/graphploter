//! 独立の行 $B\perp(X,Z)$・$X\perp X+Z$。
//!
//! 宣言した乱数は、名前と番号が違えば独立に引いている。それで決まる所だけを真偽で答える:
//! - 使う乱数が重ならなければ独立（関数にしても独立は変わらない）
//! - 重なる乱数の 1 次式どうしは、ダルモア・スキトヴィッチの定理から: 独立な乱数の 1 次式 2 つが独立なら、どちらにも出る乱数は正規分布。
//!   正規分布の分は、共分散が 0 のときだけ独立
//! - 離散の乱数だけなら、値の組を全部調べる
//! - ほかは、共分散（2 乗したものとの間も）が 0 でないか、分布関数が積にならなければ独立でない。どちらでも見つからなければ、決められないと言う（標本で「独立」とは言わない）

use super::expect::{atoms_of, nodes, parts_of};
use super::*;

/// 値の組を全部調べる数の目安
const GRID: usize = 1_000_000;

/// 2 つの量の組が独立か
enum Verdict {
    /// 独立か、そのわけ
    Known(bool, String),
    /// 決められないわけ
    Open(String),
}

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    // ¬(X ⟂ Y)
    let denied = row.source.trim().strip_prefix("¬(").and_then(|s| s.strip_suffix(')')).filter(|s| !s.contains(['¬', '∧', '∨', '⇒']));
    if let Some(source) = denied {
        return Ok(match self::row(&Row { source, ..*row })? {
            Shaped::Scene(mut s) => {
                s.kind = if s.kind.contains("独立です（真）") { s.kind.replacen("独立です（真）", "独立なので、独立でないという文は成り立たない（偽）", 1) } else { s.kind.replacen("独立ではありません（偽）", "独立ではありません。独立でないという文は成り立つ（真）", 1) };
                Shaped::Scene(s)
            }
            other => other,
        });
    }
    let defs = current_defs();
    if !row.source.split(['⟂', '∣']).any(|s| mentions(s, &defs.views)) {
        return Ok(Shaped::No);
    }
    if row.source.contains('∣') {
        return Err("条件つきの独立 X ⟂ Y ∣ Z は、まだ調べられません（X ⟂ Y の形だけ使えます）".into());
    }
    if row.source.contains(['=', '<', '>', '≤', '≥', '∧', '∨', '⇒', '¬']) {
        return Ok(Shaped::No);
    }
    let sides: Vec<String> = row.source.split('⟂').map(|s| s.trim().to_string()).collect();
    if sides.len() < 2 || sides.iter().any(String::is_empty) {
        return Err("独立の行は、B ⟂ (X, Z) のように ⟂ の左右に量を書いてください".into());
    }
    let taken = |n: &str| words::taken(n, row.source, row.params, &defs.views, &defs.views.lines());
    let mut x = Expander::new(&defs, row.params);
    let mut read = Vec::new();
    for s in &sides {
        // X, Z ⟂ B の左は、組 (X, Z)
        let text = if split_args(s).is_some_and(|a| a.len() > 1) { format!("({s})") } else { s.clone() };
        let text = words::rewritten(&text, &defs.views, &taken).unwrap_or(text);
        let e = crate::parser::parse_with(&text, &crate::expand::names()).map_err(|e| e.to_string())?;
        let v = inner(&mut x, &[&e])?.remove(0);
        let parts = match v {
            Expr::Tuple(p) | Expr::List(p, ..) => p,
            Expr::Matrix { items, .. } => items,
            v => vec![v],
        };
        if let Some(v) = parts.iter().flat_map(|p| free_vars(p, row.params)).next() {
            return Err(format!("変数 '{v}' はここでは使えません"));
        }
        read.push(parts);
    }
    // 3 つ以上並べたら、前の全部の組と次のもの（全体として独立）
    let mut why = String::new();
    for k in 1..read.len() {
        let before: Vec<Expr> = read[..k].concat();
        match judge(&before, &read[k], row.params) {
            Verdict::Known(true, w) => {
                if why.is_empty() {
                    why = w;
                }
            }
            Verdict::Known(false, w) => return Ok(answer(&sides, false, &w)),
            Verdict::Open(w) => return Err(format!("{} が独立かは、この図からは決められません: {w}", sides.join(" と "))),
        }
    }
    Ok(answer(&sides, true, &why))
}

fn answer(sides: &[String], yes: bool, why: &str) -> Shaped {
    let mut s = Scene::new(format!("{} は{}: {why}", sides.join(" と "), if yes { "独立です（真）" } else { "独立ではありません（偽）" }));
    if yes {
        s.note("宣言した乱数は、名前と番号が違えば独立に引いています");
    }
    Shaped::Scene(s)
}

/// 乱数の節の分散が 0（1 つの値だけ）か
fn settled(n: &Expr) -> bool {
    moments(n).is_some_and(|(_, v)| v == num(0.0))
}

fn normal(n: &Expr) -> bool {
    matches!(law_of_node(n), Some((Dist::Normal { .. }, _)))
}

/// 左右の成分の組が独立か
fn judge(a: &[Expr], b: &[Expr], params: &Params) -> Verdict {
    let moving = |v: &[Expr]| -> Vec<Expr> { v.iter().filter(|e| random(e)).cloned().collect() };
    let (a, b) = (moving(a), moving(b));
    if a.is_empty() || b.is_empty() {
        return Verdict::Known(true, "決まった値（乱数の無い量）は、どの乱数とも独立です".into());
    }
    if let Some((yes, why)) = given::independent(&a, &b, params) {
        return Verdict::Known(yes, why);
    }
    if a.iter().chain(&b).any(given::involved) && a.iter().chain(&b).any(|e| nodes(e).is_none()) {
        return Verdict::Open("同時密度と、別々の密度の積が違う点が見つからず、同じ式だとも確かめられません".into());
    }
    let used = |v: &[Expr]| v.iter().map(nodes).collect::<Option<Vec<_>>>().map(|n| n.concat());
    let (Some(p), Some(q)) = (used(&a), used(&b)) else {
        return Verdict::Open("ほかの乱数で決まる母数・過程の値などが入っています。宣言した乱数の式だけなら調べられます".into());
    };
    if !p.iter().any(|n| q.contains(n)) {
        return Verdict::Known(true, "別々に引いた乱数から作っていて、共通の乱数がありません".into());
    }
    if let Some(v) = straight(&a, &b, params) {
        return v;
    }
    if let Some(v) = listed(&a, &b, &[p, q].concat(), params) {
        return v;
    }
    correlated(&a, &b, params)
}

/// どの成分も乱数の 1 次式のとき
fn straight(a: &[Expr], b: &[Expr], params: &Params) -> Option<Verdict> {
    let lines = |v: &[Expr]| {
        let one = |e: &Expr| Some(parts_of(e, params)?.1.into_iter().filter(|t| !settled(&t.0)).collect::<Vec<_>>());
        v.iter().map(one).collect::<Option<Vec<_>>>()
    };
    let (p, q) = (lines(a)?, lines(b)?);
    for l in &p {
        for r in &q {
            let (mut cov, mut size) = (0.0, 0.0);
            for (n, c) in l {
                let Some((_, d)) = r.iter().find(|t| t.0 == *n) else { continue };
                if !normal(n) {
                    return Some(Verdict::Known(false, "どちらも同じ乱数を使っていて、その乱数が正規分布ではありません（1 次式どうしが独立になるのは、共通の乱数が正規分布のときだけです）".into()));
                }
                let var = law_of_node(n)?.0.var();
                cov += c * d * var;
                size += (c * d * var).abs();
            }
            if cov.abs() > 1e-12 * size {
                return Some(Verdict::Known(false, format!("共分散が {} で、0 ではありません", short(cov))));
            }
        }
    }
    Some(Verdict::Known(true, if p.iter().flatten().any(|t| q.iter().flatten().any(|u| u.0 == t.0)) {
        "共通の乱数はどれも正規分布で、共分散が 0 です（正規分布の 1 次式どうしは、共分散が 0 なら独立）".into()
    } else {
        "共通の乱数が打ち消し合って残りません".into()
    }))
}

/// 離散の乱数だけのとき: 値の組の確率と、別々の確率の積を比べる
fn listed(a: &[Expr], b: &[Expr], used: &[Expr], params: &Params) -> Option<Verdict> {
    let mut names: Vec<Expr> = Vec::new();
    used.iter().for_each(|n| if !names.contains(n) { names.push(n.clone()) });
    let lists: Vec<Vec<(f64, f64)>> = names.iter().map(atoms_of).collect::<Option<_>>()?;
    let size = lists.iter().map(Vec::len).fold(1usize, usize::saturating_mul);
    if size > GRID {
        return None;
    }
    // 乱数ごとの列を作って、まとめて計算する
    let vars: Vec<String> = (0..names.len()).map(|k| format!("#value{k}")).collect();
    let refs: Vec<&str> = vars.iter().map(String::as_str).collect();
    let mut cols = vec![vec![0.0; size]; names.len()];
    let mut weights = vec![1.0; size];
    for (k, w) in weights.iter_mut().enumerate() {
        let mut rest = k;
        for (c, l) in cols.iter_mut().zip(&lists) {
            let (v, p) = l[rest % l.len()];
            rest /= l.len();
            c[k] = v;
            *w *= p;
        }
    }
    let inputs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
    let values = |e: &Expr| {
        let e = e.rewrite(&|n: &Expr| names.iter().position(|m| m == n).map(|k| Expr::Var(vars[k].clone())));
        let mut out = vec![0.0; size];
        Program::compile_with(&e, &refs, params).ok()?.eval_batch_real(&inputs, &mut out);
        out.iter().all(|v| v.is_finite()).then_some(out)
    };
    // 丸めの違う同じ値を 1 つに
    let keys = |v: &[Expr]| -> Option<Vec<String>> {
        let cols = v.iter().map(values).collect::<Option<Vec<_>>>()?;
        Some((0..size).map(|k| cols.iter().map(|c| format!("{:.9e},", if c[k].abs() < 1e-12 { 0.0 } else { c[k] })).collect()).collect())
    };
    let (p, q) = (keys(a)?, keys(b)?);
    let mut left: BTreeMap<&str, f64> = BTreeMap::new();
    let mut right: BTreeMap<&str, f64> = BTreeMap::new();
    let mut both: BTreeMap<(&str, &str), f64> = BTreeMap::new();
    for ((x, y), w) in p.iter().zip(&q).zip(&weights) {
        *left.entry(x).or_default() += w;
        *right.entry(y).or_default() += w;
        *both.entry((x, y)).or_default() += w;
    }
    if left.len() * right.len() > GRID {
        return None;
    }
    let worst = left.iter().flat_map(|(x, v)| right.iter().map(move |(y, w)| (*x, *y, v * w))).map(|(x, y, v)| (both.get(&(x, y)).copied().unwrap_or(0.0), v)).max_by(|s, t| (s.0 - s.1).abs().total_cmp(&(t.0 - t.1).abs()))?;
    if (worst.0 - worst.1).abs() > 1e-9 {
        return Some(Verdict::Known(false, format!("ある値の組の確率が {}、別々の確率の積が {} です", short(worst.0), short(worst.1))));
    }
    // 値が限りなくある分布は、途中までしか調べていない
    let endless = names.iter().any(|n| law_of_node(n).is_some_and(|(d, _)| d.whole_range().1.is_infinite() || d.whole_range().0.is_infinite()));
    Some(if endless {
        Verdict::Open("値が限りなくある分布で、調べた値の組では、組の確率が積と同じでした（全部は調べられません）".into())
    } else {
        Verdict::Known(true, "値の組の確率が、どれも別々の確率の積と同じです".into())
    })
}

/// $P(A\le s,B\le t)$ と $P(A\le s)P(B\le t)$ が、分布の式から求められて違う所を探す（$X_1$ と $\max_iX_i$ など）。$s$・$t$ は標本の四分位
fn thresholds(a: &[Expr], b: &[Expr], params: &Params) -> Option<Verdict> {
    let chance = |m: &[(Expr, bool)]| constant(&exact_prob(m, params).or_else(|| family::chance(m, params))?, params);
    let quarters = |e: &Expr| {
        let (cols, _) = columns(std::slice::from_ref(e), params, 1_000).ok()?;
        let mut v = cols[0].clone();
        v.sort_by(f64::total_cmp);
        Some([v[v.len() / 4], v[v.len() / 2], v[3 * v.len() / 4]])
    };
    for p in a {
        for q in b {
            let (Some(s), Some(t)) = (quarters(p), quarters(q)) else { continue };
            for (s, t) in s.iter().flat_map(|s| t.iter().map(move |t| (*s, *t))) {
                // 独立なら、「以下」「以上」のどの組でも積になる（最大の「以下」・最小の「以上」のように、片方の向きだけ求まることがある）
                for (up, over) in [(false, false), (false, true), (true, false), (true, true)] {
                    let side = |e: &Expr, v: f64, up: bool| (if up { sub(e.clone(), num(v)) } else { sub(num(v), e.clone()) }, false);
                    let (l, r) = (side(p, s, up), side(q, t, over));
                    let (Some(both), Some(x), Some(y)) = (chance(&[l.clone(), r.clone()]), chance(&[l]), chance(&[r])) else { continue };
                    if (both - x * y).abs() > 1e-6 {
                        let word = |up: bool| if up { "以上" } else { "以下" };
                        return Some(Verdict::Known(false, format!("左が {} {}・右が {} {}の確率が {}、別々の確率の積が {} です", short(s), word(up), short(t), word(over), short(both), short(x * y))));
                    }
                }
            }
        }
    }
    None
}

/// 共分散が 0 でないものを探す（成分どうしと、2 乗したもの）
fn correlated(a: &[Expr], b: &[Expr], params: &Params) -> Verdict {
    let square = |e: &Expr| bin(BinOp::Pow, e.clone(), num(2.0));
    for p in a {
        for q in b {
            for (l, r, what) in [(p.clone(), q.clone(), "共分散"), (square(p), square(q), "2 乗どうしの共分散"), (p.clone(), square(q), "片方を 2 乗した共分散"), (square(p), q.clone(), "片方を 2 乗した共分散")] {
                let Some((v, size)) = moments::covariance(&l, &r, params) else { continue };
                if v.abs() > 1e-6 * size {
                    return Verdict::Known(false, format!("{what}が {} で、0 ではありません", short(v)));
                }
            }
        }
    }
    if let Some(v) = thresholds(a, b, params) {
        return v;
    }
    Verdict::Open("どちらも同じ乱数を使っていて、独立でないとも独立とも確かめられませんでした（共分散が 0 か、求められない式です）".into())
}
