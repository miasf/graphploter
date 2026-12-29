//! 積の平均 $E[X_1X_2X_3X_4]$ の「組み分け」の図（⚙「展開」の `pairs`。[`super::expansion`]）。
//!
//! どの分布でも、積の平均は、因子を組に分ける全部の分け方 $\pi$ についての $\prod_{B\in\pi}\kappa(X_i:i\in B)$ の和になる。
//! 平均 0 の同時正規分布では、2 つずつの組のほかは $\kappa=0$ なので、
//! $E[X_1X_2X_3X_4]=\Sigma_{12}\Sigma_{34}+\Sigma_{13}\Sigma_{24}+\Sigma_{14}\Sigma_{23}$ の 3 通りだけが残る。
//! 正規でない分布では、3 つ以上の組の $\kappa$ が残りうる（2 つずつの組の和との差が、図の残りの項になる）。
//!
//! 因子を円の上に並べ、組が 2 つなら線、3 つ以上なら塗り、1 つなら小さい輪。値が 0 の分け方は、2 つずつの組だけを残して省く

use super::expansion::{Asked, Stage};
use super::moments::{reached, Reached};
use super::*;

/// 図の 1 つ分の幅・高さ（円の半径は 1）
const WIDE: f64 = 3.4;
const TALL: f64 = 4.0;

/// 積を因子に分ける。`k` は数の係数
fn factors(e: &Expr, params: &Params, claims: &crate::views::Claims, out: &mut Vec<Expr>, k: &mut f64) -> Option<()> {
    let plain = |e: &Expr| {
        let mut vars = Vec::new();
        e.collect_vars(&mut vars);
        !vars.iter().any(|v| random_claim(claims, v))
    };
    if plain(e) {
        *k *= constant(&crate::expand::expand(e, params).ok()?, params)?;
        return Some(());
    }
    match e {
        Expr::Neg(a) => {
            *k = -*k;
            factors(a, params, claims, out, k)
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            factors(a, params, claims, out, k)?;
            factors(b, params, claims, out, k)
        }
        Expr::Bin(BinOp::Div, a, b) if plain(b) => {
            *k /= constant(&crate::expand::expand(b, params).ok()?, params)?;
            factors(a, params, claims, out, k)
        }
        Expr::Bin(BinOp::Pow, a, n) => match **n {
            Expr::Num(n) if (1.0..=64.0).contains(&n) && n.fract() == 0.0 => (0..n as usize).try_for_each(|_| factors(a, params, claims, out, k)),
            _ => {
                out.push(e.clone());
                Some(())
            }
        },
        _ => {
            out.push(e.clone());
            Some(())
        }
    }
}

/// $\{0,\dots,n-1\}$ の組み分けの全部（組は印の集まり）
fn partitions(n: usize) -> Vec<Vec<usize>> {
    (0..n).fold(vec![Vec::new()], |all, i| {
        all.into_iter()
            .flat_map(|p| {
                let mut out: Vec<Vec<usize>> = (0..p.len())
                    .map(|k| {
                        let mut q = p.clone();
                        q[k] |= 1 << i;
                        q
                    })
                    .collect();
                let mut q = p;
                q.push(1 << i);
                out.push(q);
                out
            })
            .collect()
    })
}

fn letter(e: &Expr, k: usize) -> String {
    match e {
        Expr::Var(v) => crate::expand::pretty_name(v),
        Expr::Index { name, index } => match &**index {
            Expr::Num(j) => format!("{}[{}]", crate::expand::pretty_name(name), short(*j)),
            _ => format!("({})", k + 1),
        },
        _ => format!("({})", k + 1),
    }
}

pub(super) fn row(row: &Row) -> Result<Option<Scene>, String> {
    let defs = current_defs();
    let taken = |n: &str| defs.get(n).is_some() || words::taken(n, row.source, row.params, &defs.views, &defs.views.lines());
    let text = words::rewritten_row(row.source, &defs.views, &taken);
    let Some(e) = quantity(text.as_deref().unwrap_or(row.source), &defs.views, row) else { return Ok(None) };
    let Expr::Op { op, args } = &e else { return Ok(None) };
    let ("mean", [inside]) = (op.as_str(), args.as_slice()) else { return Ok(None) };
    let (mut list, mut k) = (Vec::new(), 1.0);
    if factors(inside, row.params, &defs.views, &mut list, &mut k).is_none() || list.is_empty() {
        return Err("組み分けの図は、乱数の積の平均 E[XYZW]・E[X⁴] の行で使えます".into());
    }
    let n = list.len();
    if n > 8 {
        return Err(format!("因子が {n} 個あります。組み分けの図は、分け方が多くなりすぎるので、8 個までです"));
    }
    let own: Vec<Expr> = list.iter().map(|e| all(|| crate::expand::expand(e, row.params)).map_err(explain)).collect::<Result<_, _>>()?;
    // 組ごとのキュムラント（同じ因子の組は 1 回だけ）
    let mut known: Vec<(Vec<usize>, f64)> = Vec::new();
    let (kinds, _) = cumulant::grouped(&own);
    let kind = |i: usize| kinds.iter().position(|e| *e == own[i]).unwrap_or(0);
    let mut kappa = |b: usize| -> Result<f64, String> {
        let mut key: Vec<usize> = (0..n).filter(|i| b >> i & 1 == 1).map(kind).collect();
        key.sort_unstable();
        if let Some(v) = known.iter().find(|v| v.0 == key) {
            return Ok(v.1);
        }
        let parts: Vec<Expr> = key.iter().map(|j| kinds[*j].clone()).collect();
        let v = match cumulant::exact(&parts, row.params)? {
            Reached::Value(v, _) => v,
            Reached::Endless => return Err("使うモーメントが有限でないので、組み分けの和に開けません".into()),
            Reached::No => return Err("組ごとのキュムラントを、分布の式・和・積分で求められませんでした（標本の値では開きません）".into()),
        };
        known.push((key, v));
        Ok(v)
    };
    let mut terms: Vec<(Vec<usize>, Vec<f64>, f64)> = Vec::new();
    let mut hidden = 0;
    for p in partitions(n) {
        let v = p.iter().map(|b| kappa(*b)).collect::<Result<Vec<_>, _>>()?;
        let product = k * v.iter().product::<f64>();
        if product != 0.0 || p.iter().all(|b| b.count_ones() == 2) {
            terms.push((p, v, product));
        } else {
            hidden += 1;
        }
    }
    // 2 つずつの組が先、組の大きいものほど後
    let size = |p: &[usize]| p.iter().map(|b| b.count_ones()).max().unwrap_or(0);
    let pairs = |p: &[usize]| p.iter().all(|b| b.count_ones() == 2);
    let place = |p: &[usize]| p.iter().map(|b| (0..n).filter(|i| b >> i & 1 == 1).collect::<Vec<_>>()).collect::<Vec<_>>();
    terms.sort_by(|a, b| (!pairs(&a.0), size(&a.0), place(&a.0)).cmp(&(!pairs(&b.0), size(&b.0), place(&b.0))));
    let two = terms.iter().filter(|t| pairs(&t.0)).count();
    let total: f64 = terms.iter().map(|t| t.2).sum();
    let straight: f64 = terms.iter().take(two).map(|t| t.2).sum();
    let exact = match reached(&own.iter().cloned().reduce(mul).unwrap_or(num(1.0)), None, Statistic::Mean, row.params)? {
        Reached::Value(v, _) => Some(k * v),
        _ => None,
    };
    if let Some(v) = exact {
        let large = terms.iter().map(|t| t.2.abs()).fold(v.abs(), f64::max);
        if (v - total).abs() > 1e-7 * large {
            return Err(format!("組み分けの和 {} と、別に求めた平均 {} が合わないので、答えません", short(total), short(v)));
        }
    }
    if terms.is_empty() {
        let mut s = Scene::new("組み分けの和: 0 でない分け方はありません（平均は 0）".to_string());
        s.note(format!("因子が {n} 個（奇数）で、2 つずつには分けられません"));
        return Ok(Some(s));
    }
    let asked = Asked::read(row, Some(terms.len()), if two > 0 { two } else { terms.len() })?;
    let sum: f64 = terms.iter().take(asked.n).map(|t| t.2).sum();
    let clean = |v: f64| if v.abs() <= 1e-13 * terms.iter().map(|t| t.2.abs()).fold(0.0, f64::max) { 0.0 } else { v };
    let now = match asked.stage {
        Stage::Whole => total,
        Stage::Term => terms[asked.n - 1].2,
        Stage::Sum => sum,
        Stage::Rest => clean(total - sum),
    };
    let mut s = Scene::new(format!("組み分けの和: {} = {}", asked.title("", asked.n == terms.len()).replace("項  だけ", "項だけ"), short(clean(now))));
    s.note(format!("E = {}{}", short(clean(total)), if exact.is_some() { "（別に求めた平均と、丸めの範囲で同じ）" } else { "" }));
    if two > 0 {
        s.note(if terms.len() == two {
            format!("2 つずつの組み分け {two} 通りの和だけで決まります")
        } else {
            format!("2 つずつの組み分け {two} 通りの和は {}。E との差 {} は、ほかの大きさの組の κ の分です（平均 0 の同時正規分布なら 0 になります）", short(clean(straight)), short(clean(total - straight)))
        });
    }
    let names: Vec<String> = list.iter().enumerate().map(|(j, e)| letter(e, j)).collect();
    s.note(format!("省いた分け方（値が 0）は {hidden} 通り"));
    s.note("線は 2 つの組（κ は共分散）、塗りは 3 つ以上の組、小さい輪は 1 つだけの組（κ は平均）。下の数は、組ごとの κ の積");
    if !row.draw {
        return Ok(Some(s));
    }
    // 横に並べる数: 図の全体が、正方形に近くなるように
    let count = terms.len();
    let across = (1..=count).min_by(|a, b| {
        let shape = |c: usize| (c as f64 * WIDE).max(count.div_ceil(c) as f64 * TALL);
        shape(*a).total_cmp(&shape(*b)).then(b.cmp(a))
    }).unwrap_or(1);
    let down = count.div_ceil(across);
    let start = std::f64::consts::FRAC_PI_2 + if n % 2 == 0 { std::f64::consts::PI / n as f64 } else { 0.0 };
    for (j, (p, v, product)) in terms.iter().enumerate() {
        let c = [((j % across) as f64 - 0.5 * (across - 1) as f64) * WIDE, (0.5 * (down - 1) as f64 - (j / across) as f64) * TALL];
        let used = match asked.stage {
            Stage::Whole => true,
            Stage::Term => j + 1 == asked.n,
            Stage::Sum => j < asked.n,
            Stage::Rest => j >= asked.n,
        };
        let at = |i: usize, r: f64| {
            let t = start - std::f64::consts::TAU * i as f64 / n as f64;
            [c[0] + r * t.cos(), c[1] + r * t.sin()]
        };
        let role = if used { Role::Main } else { Role::Faint };
        let mut lines: Vec<P3> = Vec::new();
        for b in p {
            let own: Vec<usize> = (0..n).filter(|i| b >> i & 1 == 1).collect();
            match own.as_slice() {
                [i] => {
                    let q = at(*i, 1.0);
                    lines.extend((0..=24).map(|k| {
                        let t = std::f64::consts::TAU * f64::from(k) / 24.0;
                        row.place(&[q[0] + 0.2 * t.cos(), q[1] + 0.2 * t.sin()])
                    }));
                }
                [i, j] => lines.extend([row.place(&at(*i, 1.0)), row.place(&at(*j, 1.0))]),
                many => {
                    lines.extend(many.iter().chain([&many[0]]).map(|i| row.place(&at(*i, 1.0))));
                    let fan: Vec<P3> = (1..many.len() - 1).flat_map(|k| [many[0], many[k], many[k + 1]]).map(|i| row.place(&at(i, 1.0))).collect();
                    s.fill(Layer::new(role, &fan));
                }
            }
            lines.push(BREAK);
        }
        s.line(Layer::new(role, &lines));
        s.point(Layer::new(role, &(0..n).map(|i| row.place(&at(i, 1.0))).collect::<Vec<_>>()));
        let word = |v: f64| if v < 0.0 { format!("({})", short(v)) } else { short(v) };
        let text = v.iter().map(|v| word(*v)).collect::<Vec<_>>().join("·");
        let text = if k == 1.0 { text } else { format!("{}·{text}", word(k)) };
        let text = if v.len() == 1 && k == 1.0 { text } else { format!("{text} = {}", short(*product)) };
        let quiet = if used { Role::Main } else { Role::Faint };
        // 向きのある字（長さの無い矢印の札）: 点の外側と、図の下
        let mut mark = |p: [f64; 2], d: [f64; 2], text: String| {
            s.arrows.push(crate::scene::Arrow { role: quiet, tone: 0, from: row.place(&p), to: row.place(&[p[0] + 1e-3 * d[0], p[1] + 1e-3 * d[1]]), tag: text });
        };
        mark([c[0], c[1] - 1.45], [0.0, -1.0], text);
        for (i, name) in names.iter().enumerate() {
            let (p, q) = (at(i, 1.05), at(i, 2.05));
            mark(p, [q[0] - p[0], q[1] - p[1]], name.clone());
        }
    }
    let mut so_far = 0.0;
    let ys: Vec<f64> = terms.iter().map(|t| {
        so_far += t.2;
        so_far
    }).collect();
    if count > 1 {
        s.graphs.push(MiniSeries {
            title: "足した所まで".into(),
            xs: (1..=count).map(|k| k as f64).collect(),
            series: vec![Series { name: "足した所まで".into(), ys }, Series { name: "E".into(), ys: vec![total; count] }],
            log: [false, false],
            follow: Follow::At(asked.n as f64),
        });
    }
    s.actions.push(Action { label: "図に合わせて拡大".into(), what: Act::Zoom([0.0, 0.0, 0.0, 0.5 * (across as f64 * WIDE).max(down as f64 * TALL) + 0.4]) });
    Ok(Some(s))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_partitions_are_counted() {
        assert_eq!((1..=6).map(|n| partitions(n).len()).collect::<Vec<_>>(), [1, 2, 5, 15, 52, 203]);
        assert_eq!(partitions(4).iter().filter(|p| p.iter().all(|b| b.count_ones() == 2)).count(), 3);
        assert_eq!(partitions(6).iter().filter(|p| p.iter().all(|b| b.count_ones() == 2)).count(), 15);
    }
}
