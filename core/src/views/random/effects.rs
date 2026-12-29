//! 主効果と交互作用: 独立な乱数の量 $f(X_1,\dots,X_d)$ を、入力の組ごとの項 $f_S$ の和に分ける（⚙「展開」の `effects`。[`super::expansion`]）。
//!
//! $g_T(x_T)=E[f\mid X_T=x_T]$ とすると $f_S=\sum_{T\subseteq S}(-1)^{|S|-|T|}g_T$。$f_\varnothing=E[f]$、$f_{\{i\}}$ は主効果、2 つ以上の入力の項は交互作用。
//! 入力が独立なら、違う項どうしの積の平均は 0 なので、$\operatorname{Var}f=\sum_{S\ne\varnothing}\operatorname{Var}f_S$ と分かれる。
//! **独立でなければこの和は成り立たない**ので、同じもとの乱数を使う入力・同時密度で決めた入力は断る。
//!
//! 平均は、入力ごとの分布のガウスの公式（[`super::expansion::Family`]）を掛け合わせた格子の和。点の数を変えて 2 回計算し、分散の割合が
//! 合わなければ（折れ目・跳びのある式）、合った桁だけを約と書くか、断る。
//!
//! 図は、入力 2 つ（⚙ の `exaxes`。番号 `1,2`）を軸に取り、ほかの入力を平均の値に止めた断面。2D は値の色のマス目、3D は面

use super::expansion::{Asked, Family, Stage};
use super::moments::{reached, Reached};
use super::*;
use crate::raster::{Raster, RasterKind};
use crate::scene::{Cells, Palette};

/// 図のマス目の細かさ
const SIDE: usize = 48;

/// 入力 1 つ: 名前と、もとの乱数の 1 次式 $c+dN$
struct Input {
    name: String,
    node: Expr,
    rest: f64,
    slope: f64,
}

/// 式に書いてある乱数（番号つきも）を、出てくる順に
fn written_inputs(e: &Expr, claims: &crate::views::Claims) -> Vec<Expr> {
    let found: RefCell<Vec<Expr>> = RefCell::new(Vec::new());
    let _ = e.rewrite(&|n: &Expr| {
        let hit = match n {
            Expr::Var(v) => random_claim(claims, v),
            Expr::Index { name, .. } => random_claim(claims, name),
            _ => false,
        };
        if hit && !found.borrow().contains(n) {
            found.borrow_mut().push(n.clone());
        }
        hit.then(|| n.clone())
    });
    found.into_inner()
}

fn name_of(e: &Expr) -> String {
    match e {
        Expr::Var(v) => crate::expand::pretty_name(v),
        Expr::Index { name, index } => format!("{}[{}]", crate::expand::pretty_name(name), if let Expr::Num(k) = &**index { short(*k) } else { "…".into() }),
        _ => "?".into(),
    }
}

/// 独立な入力の並び。独立と言えなければ、わけを言って断る
fn inputs(row: &Row, e: &Expr, written: &Expr) -> Result<Vec<Input>, String> {
    let defs = current_defs();
    // 名前だけの行 Z は、Z を作った式で
    let made = match written {
        Expr::Var(v) => defs.views.get(v).and_then(|c| match held(c) {
            Some(Held::Made(t)) => crate::parser::parse_with(t, &crate::expand::names()).ok(),
            _ => None,
        }),
        _ => None,
    };
    let names = written_inputs(made.as_ref().unwrap_or(written), &defs.views);
    let mut out: Vec<Input> = Vec::new();
    let mut own: Vec<(String, Vec<Expr>)> = Vec::new();
    for n in &names {
        let name = name_of(n);
        let v = all(|| crate::expand::expand(n, row.params)).map_err(explain)?;
        let Some(nodes) = super::expect::nodes(&v) else {
            return Err(format!("{name} は同時密度や確率過程などで決めた乱数なので、ほかの入力と独立だと確かめられません。主効果と交互作用に分けられるのは、独立な入力の量だけです"));
        };
        if let Some((other, _)) = own.iter().find(|o| o.1.iter().any(|m| nodes.contains(m))) {
            let why = match (reached_cov(&own, other, &names, n, row)?, ()) {
                (Some(c), ()) if c != 0.0 => format!("（共分散 {}）", short(c)),
                _ => "（同じもとの乱数から決まります）".into(),
            };
            return Err(format!("{other} と {name} は独立でないので{why}、主効果と交互作用に分けられません（独立でないと、項ごとの分散の和が元の分散になりません）"));
        }
        own.push((name.clone(), nodes));
        let line = super::expect::parts_of(&v, row.params);
        match line {
            Some((rest, t)) if t.len() == 1 && t[0].1 != 0.0 => out.push(Input { name, node: t[0].0.clone(), rest, slope: t[0].1 }),
            _ => return Err(format!("{name} は、いくつかの乱数か 1 次式でない式から作った量です。入力には、宣言した乱数（かその 1 次式）を 1 つずつ使ってください")),
        }
    }
    let all = super::expect::nodes(e).ok_or("この量には、確率過程や同時密度などの乱数が入っているので、入力ごとに分けられません")?;
    if all.iter().any(|n| !out.iter().any(|i| i.node == *n)) {
        return Err("関数の定義の中で使っている乱数があります。入力は、f(X, Y) のように引数に書いてください".into());
    }
    if out.len() < 2 {
        return Err(format!("主効果と交互作用は、独立な乱数 2 つ以上の量 f(X, Y) で使えます（この量の入力は {} つ）", out.len()));
    }
    Ok(out)
}

/// 独立でない 2 つの入力の共分散（わけの文に添える。求められなければ `None`）
fn reached_cov(own: &[(String, Vec<Expr>)], other: &str, names: &[Expr], now: &Expr, row: &Row) -> Result<Option<f64>, String> {
    let Some(k) = own.iter().position(|o| o.0 == other) else { return Ok(None) };
    let open = |e: &Expr| all(|| crate::expand::expand(e, row.params)).map_err(explain);
    Ok(moments::covariance(&open(&names[k])?, &open(now)?, row.params).map(|c| c.0))
}

/// 入力ごとの、点と重さ
type Rule = Vec<(f64, f64)>;

/// 分けた結果: 項の並び（入力の印の集まり。大きさの順）と、項ごとの分散
struct Parts {
    masks: Vec<usize>,
    mean: f64,
    shares: Vec<f64>,
}

/// 項の並び: 平均・主効果・2 つの交互作用・…（同じ大きさなら、番号の小さい入力から）
fn ordered(d: usize) -> Vec<usize> {
    let key = |m: usize| (m.count_ones(), (0..d).filter(|i| m >> i & 1 == 1).collect::<Vec<_>>());
    let mut out: Vec<usize> = (0..1 << d).collect();
    out.sort_by_key(|m| key(*m));
    out
}

/// 格子の上の値（初めの入力がいちばん速く動く）から、項ごとの分散
fn divide(rules: &[Rule], values: Vec<f64>) -> Parts {
    let d = rules.len();
    let mut g: Vec<Vec<f64>> = vec![Vec::new(); 1 << d];
    g[(1 << d) - 1] = values;
    let axes = |m: usize| (0..d).filter(|i| m >> i & 1 == 1).collect::<Vec<_>>();
    for m in (0..(1usize << d) - 1).rev() {
        // 1 つ多い組から、その軸を足し合わせる
        let i = (0..d).find(|i| m >> i & 1 == 0).unwrap_or(0);
        let from = &g[m | 1 << i];
        let below: usize = axes(m).iter().filter(|a| **a < i).map(|a| rules[*a].len()).product();
        let n = rules[i].len();
        g[m] = (0..from.len() / n)
            .map(|k| {
                let (low, high) = (k % below, k / below);
                rules[i].iter().enumerate().map(|(j, r)| r.1 * from[low + below * (j + n * high)]).sum()
            })
            .collect();
    }
    let masks = ordered(d);
    let mean = g[0][0];
    let mut f: Vec<Vec<f64>> = vec![Vec::new(); 1 << d];
    let mut shares = Vec::new();
    for &m in &masks {
        let own = axes(m);
        let mut v = g[m].clone();
        let mut w = vec![1.0; v.len()];
        for (k, (v, w)) in v.iter_mut().zip(&mut w).enumerate() {
            let mut rest = k;
            let at: Vec<usize> = own.iter().map(|a| {
                let j = rest % rules[*a].len();
                rest /= rules[*a].len();
                j
            }).collect();
            *w = own.iter().zip(&at).map(|(a, j)| rules[*a][*j].1).product();
            // 含まれる項を引く
            let mut sub = (m.wrapping_sub(1)) & m;
            while m != 0 {
                let (mut index, mut step) = (0, 1);
                for (a, j) in own.iter().zip(&at).filter(|p| sub >> p.0 & 1 == 1) {
                    index += j * step;
                    step *= rules[*a].len();
                }
                *v -= f[sub][index];
                if sub == 0 {
                    break;
                }
                sub = (sub - 1) & m;
            }
        }
        shares.push(if m == 0 { 0.0 } else { v.iter().zip(&w).map(|(v, w)| w * v * v).sum() });
        f[m] = v;
    }
    Parts { masks, mean, shares }
}

fn eval(prog: &Program, columns: &[Vec<f64>]) -> Result<Vec<f64>, String> {
    let mut out = vec![0.0; columns[0].len()];
    prog.eval_batch_real(&columns.iter().map(Vec::as_slice).collect::<Vec<_>>(), &mut out);
    if out.iter().any(|v| !v.is_finite()) {
        return Err("入力の値の範囲の中に、この式の値が無い所があります（0 で割る・負の数の ln など）".into());
    }
    Ok(out)
}

/// 格子の点の全部での値
fn on_grid(prog: &Program, rules: &[Rule]) -> Result<Vec<f64>, String> {
    let size: usize = rules.iter().map(Vec::len).product();
    let mut step = 1;
    let columns: Vec<Vec<f64>> = rules
        .iter()
        .map(|r| {
            let c = (0..size).map(|k| r[k / step % r.len()].0).collect();
            step *= r.len();
            c
        })
        .collect();
    eval(prog, &columns)
}

/// 図の断面の点（入力 `a`・`b` の値の並び。ほかは `still`）での、組 `m` の $g_m$
fn conditional(prog: &Program, rules: &[Rule], m: usize, (a, xs): (usize, &[f64]), (b, ys): (usize, &[f64]), still: &[f64]) -> Result<Vec<f64>, String> {
    let d = rules.len();
    let one = |i: usize, all: &[f64]| if m >> i & 1 == 1 { all.to_vec() } else { vec![f64::NAN] };
    let (us, vs) = (one(a, xs), one(b, ys));
    let free: Vec<usize> = (0..d).filter(|i| m >> i & 1 == 0).collect();
    let inner: usize = free.iter().map(|i| rules[*i].len()).product();
    let size = us.len() * vs.len() * inner;
    let mut weights = vec![1.0; inner];
    let mut columns: Vec<Vec<f64>> = vec![Vec::new(); d];
    let mut step = 1;
    for i in 0..d {
        columns[i] = if m >> i & 1 == 0 {
            let r = &rules[i];
            weights.iter_mut().enumerate().for_each(|(k, w)| *w *= r[k / step % r.len()].1);
            let c = (0..size).map(|k| r[k % inner / step % r.len()].0).collect();
            step *= r.len();
            c
        } else if i == a {
            (0..size).map(|k| us[k / inner % us.len()]).collect()
        } else if i == b {
            (0..size).map(|k| vs[k / inner / us.len()]).collect()
        } else {
            vec![still[i]; size]
        };
    }
    let v = eval(prog, &columns)?;
    let small: Vec<f64> = v.chunks(inner).map(|c| c.iter().zip(&weights).map(|(v, w)| v * w).sum()).collect();
    // 動かない軸の分は、同じ値を並べる
    Ok((0..xs.len() * ys.len()).map(|k| small[(k % xs.len()).min(us.len() - 1) + us.len() * (k / xs.len()).min(vs.len() - 1)]).collect())
}

/// 割合の文。`gap` は確かさ（ずれの割合）で、それより細かい桁は書かない
fn percent(v: f64, gap: f64) -> String {
    let step = if gap > 5e-5 { 10f64.powi((200.0 * gap).log10().ceil() as i32) } else { 0.01 };
    format!("{} %", short((v * 100.0 / step).round() * step))
}

pub(super) fn row(row: &Row, e: &Expr, written: &Expr) -> Result<Scene, String> {
    let inputs = inputs(row, e, written)?;
    let d = inputs.len();
    // 入力の数ごとの、1 つの軸の点の数（粗い側・細かい側）
    let (coarse, fine) = match d {
        2 => (96, 144),
        3 => (24, 36),
        4 => (12, 17),
        5 => (9, 12),
        6 => (7, 9),
        7 => (6, 7),
        _ => return Err(format!("入力が {d} 個あります。格子の点が多くなりすぎるので、分けられるのは 7 個までです")),
    };
    let vars: Vec<String> = (0..d).map(|k| format!("#input{k}")).collect();
    let body = e.rewrite(&|n: &Expr| inputs.iter().position(|i| i.node == *n).map(|k| Expr::Var(vars[k].clone())));
    let prog = row.compile(&body, &vars.iter().map(String::as_str).collect::<Vec<_>>())?;
    let rules = |m: usize| -> Result<Vec<Rule>, String> {
        inputs.iter().map(|i| Family::of(&i.node, m, row.params).map(|f| f.rule.gauss(m).into_iter().map(|(x, w)| (f.middle + f.scale * x, w)).collect())).collect()
    };
    let grid = rules(fine)?;
    let parts = divide(&grid, on_grid(&prog, &grid)?);
    let rough = {
        let r = rules(coarse)?;
        divide(&r, on_grid(&prog, &r)?)
    };
    let whole: f64 = parts.shares.iter().sum();
    let label = |m: usize| -> String {
        let own: Vec<&str> = (0..d).filter(|i| m >> i & 1 == 1).map(|i| inputs[i].name.as_str()).collect();
        match own.len() {
            0 => "平均 f₀".into(),
            1 => format!("主効果 {}", own[0]),
            _ => format!("交互作用 {}", own.join("×")),
        }
    };
    let asked = Asked::read(row, Some(parts.masks.len()), 1 + d)?;
    let chosen = parts.masks[asked.n - 1];
    let mut s = Scene::new(format!("主効果と交互作用: {}", asked.title(&format!("（{}）", label(chosen)), asked.n == parts.masks.len())));
    // 点の数を変えたときのずれ
    let gap = parts.shares.iter().zip(&rough.shares).map(|(a, b)| (a - b).abs()).fold((parts.mean - rough.mean).abs().powi(2), f64::max);
    if whole <= 1e-24 * parts.mean.powi(2).max(f64::MIN_POSITIVE) {
        s.note(format!("平均 f₀ = {}。この量は変わらないので、分ける分散がありません", short(parts.mean)));
    } else {
        if gap > 0.02 * whole {
            return Err("この式は折れ目や跳びが多く、格子の点を増やしても分散の割合が落ち着かないので、分けられません（E[f ∣ X] と Var の行なら、1 つずつ求められることがあります）".into());
        }
        let about = if gap > 1e-7 * whole { "約 " } else { "" };
        let shown: Vec<String> = parts.masks.iter().zip(&parts.shares).skip(1).map(|(m, v)| (label(*m), v / whole)).filter(|p| d == 2 || p.1 > 1e-9).map(|(n, v)| format!("{n} {about}{}", percent(if v < 1e-13 { 0.0 } else { v }, gap / whole))).collect();
        // 折れ目のある式の平均と分散は、分布の式・積分で求まればその値
        let own = |what: Statistic, v: f64| match reached(e, None, what, row.params) {
            Ok(Reached::Value(v, _)) if !about.is_empty() => short(v),
            _ => format!("{about}{}", short(v)),
        };
        let mean = own(Statistic::Mean, if parts.mean.abs() <= 1e-13 * whole.sqrt() { 0.0 } else { parts.mean });
        let rough = if about.is_empty() { String::new() } else { format!("（折れ目のある式などで、格子の点を {coarse} 個ずつから {fine} 個ずつに増やすと、割合が {} ずれます）", percent(gap / whole, 0.0)) };
        s.note(format!("平均 f₀ = {mean}、分散 {}。分散の割合: {}{rough}", own(Statistic::Var, whole), shown.join("、")));
        if d > 2 {
            let zero: Vec<String> = parts.masks.iter().zip(&parts.shares).skip(1).filter(|p| *p.1 <= 1e-9 * whole).map(|p| label(*p.0)).collect();
            // スライダーで 0 になったり戻ったりしても、行の数は変えない
            let more = if zero.len() > 12 { format!(" など {} 個", zero.len()) } else { String::new() };
            s.note(format!("割合が 0（丸めの範囲で）の項: {}{more}", if zero.is_empty() { "なし".into() } else { zero[..zero.len().min(12)].join("、") }));
        }
        if let Ok(Reached::Value(v, _)) = reached(e, None, Statistic::Var, row.params) {
            if (v - whole).abs() > 1e-6 * v.max(whole) && about.is_empty() {
                return Err(format!("項ごとの分散の和 {} と、別に求めた分散 {} が合わないので、答えません", short(whole), short(v)));
            }
        }
    }
    s.note(format!("入力 {} は互いに独立（もとの乱数が別）", inputs.iter().map(|i| i.name.as_str()).collect::<Vec<_>>().join("・")));
    if !row.draw {
        return Ok(s);
    }
    // 図の軸
    let axes: Vec<usize> = row.settings.text("exaxes").unwrap_or("").split([',', '、', ' ']).filter_map(|t| t.trim().parse::<usize>().ok()).filter(|k| (1..=d).contains(k)).map(|k| k - 1).collect();
    let (a, b) = match axes.as_slice() {
        [a, b, ..] if a != b => (*a, *b),
        _ => (0, 1),
    };
    // 入力の値の範囲
    let range = |i: usize| -> (f64, f64) {
        let input = &inputs[i];
        let (lo, hi) = match (super::expect::atoms_of(&input.node), law_of_node(&input.node)) {
            (Some(p), _) => {
                let mut v: Vec<f64> = p.iter().filter(|p| p.1 > 1e-4).map(|p| p.0).collect();
                v.sort_by(f64::total_cmp);
                (v.first().copied().unwrap_or(0.0), v.last().copied().unwrap_or(1.0))
            }
            (_, Some((l, _))) => {
                let ((m, sd), (p, q)) = (l.middle(), l.support());
                ((m - 3.0 * sd).max(p), (m + 3.0 * sd).min(q))
            }
            _ => {
                let (m, v) = moments(&input.node).and_then(|(m, v)| Some((constant(&m, row.params)?, constant(&v, row.params)?))).unwrap_or((0.0, 1.0));
                (m - 3.0 * v.sqrt(), m + 3.0 * v.sqrt())
            }
        };
        let ends = [input.rest + input.slope * lo, input.rest + input.slope * hi];
        let (lo, hi) = (ends[0].min(ends[1]), ends[0].max(ends[1]));
        if hi > lo { (lo, hi) } else { (lo - 0.5, hi + 0.5) }
    };
    let side = if row.coarse { SIDE / 2 } else { SIDE };
    let ((x0, x1), (y0, y1)) = (range(a), range(b));
    // 2D はマスの真ん中、3D は面の角
    let spots = |lo: f64, hi: f64| -> Vec<f64> { (0..side).map(|k| lo + (hi - lo) * if row.flat { (k as f64 + 0.5) / side as f64 } else { k as f64 / (side - 1) as f64 }).collect() };
    let (us, vs) = (spots(x0, x1), spots(y0, y1));
    let back = |i: usize, v: &[f64]| -> Vec<f64> { v.iter().map(|v| (v - inputs[i].rest) / inputs[i].slope).collect() };
    let (xs, ys) = (back(a, &us), back(b, &vs));
    let still: Vec<f64> = inputs.iter().map(|i| moments(&i.node).and_then(|(m, _)| constant(&m, row.params)).unwrap_or(0.0)).collect();
    let mut g: BTreeMap<usize, Vec<f64>> = BTreeMap::new();
    let need: Vec<usize> = match asked.stage {
        Stage::Whole => vec![(1 << d) - 1],
        Stage::Term => vec![chosen],
        _ => parts.masks[..asked.n].to_vec(),
    };
    let job = timing::job();
    for &m in need.iter().chain([&((1 << d) - 1)]) {
        // 項 m に要る組は、m の部分の全部
        let mut sub = m;
        loop {
            if !g.contains_key(&sub) && (sub == (1 << d) - 1 || need.contains(&m)) {
                if job.out_of_time() && !g.is_empty() {
                    timing::note_unfinished("項の計算の途中まで");
                    s.note("時間の中で計算が終わりませんでした（図は出していません）");
                    return Ok(s);
                }
                g.insert(sub, conditional(&prog, &rules(coarse)?, sub, (a, &xs), (b, &ys), &still)?);
            }
            if sub == 0 || asked.stage == Stage::Whole || m == (1 << d) - 1 && !need.contains(&m) {
                break;
            }
            sub = (sub - 1) & m;
        }
    }
    let full = g[&((1 << d) - 1)].clone();
    let term = |g: &BTreeMap<usize, Vec<f64>>, m: usize| -> Vec<f64> {
        let mut out = vec![0.0; full.len()];
        let mut sub = m;
        loop {
            let sign = if (m.count_ones() - sub.count_ones()) % 2 == 0 { 1.0 } else { -1.0 };
            out.iter_mut().zip(&g[&sub]).for_each(|(o, v)| *o += sign * v);
            if sub == 0 {
                break;
            }
            sub = (sub - 1) & m;
        }
        out
    };
    let sum = || need.iter().fold(vec![0.0; full.len()], |mut s, m| {
        s.iter_mut().zip(term(&g, *m)).for_each(|(s, v)| *s += v);
        s
    });
    let shown = match asked.stage {
        Stage::Whole => full.clone(),
        Stage::Term => term(&g, chosen),
        Stage::Sum => sum(),
        Stage::Rest => full.iter().zip(sum()).map(|(f, s)| f - s).collect(),
    };
    let wide = |(l, h): (f64, f64), v: &[f64]| v.iter().fold((l, h), |(l, h), v| (l.min(*v), h.max(*v)));
    let (lo, hi) = wide((f64::INFINITY, f64::NEG_INFINITY), &full);
    // 途中までの和は元の式の値の外へ出ることがある。入力が少なければ、どの段の和も入る幅にする
    let mut ends = (lo, hi);
    if d <= 3 {
        let coarse = rules(coarse)?;
        for m in 0..1usize << d {
            if !g.contains_key(&m) {
                g.insert(m, conditional(&prog, &coarse, m, (a, &xs), (b, &ys), &still)?);
            }
        }
        let mut so_far = vec![0.0; full.len()];
        for &m in &parts.masks {
            so_far.iter_mut().zip(term(&g, m)).for_each(|(s, v)| *s += v);
            ends = wide(ends, &so_far);
        }
    }
    // 項・差は 0 の近くなので、色の幅はそのままで平均の分だけずらす
    let shift = if asked.stage == Stage::Rest || asked.stage == Stage::Term && chosen != 0 { parts.mean } else { 0.0 };
    let colors = (ends.0 - shift, if ends.1 > ends.0 { ends.1 } else { ends.0 + 1.0 } - shift);
    if row.flat {
        let mut r = Raster::new(RasterKind::Value, [x0, x1, y0, y1], side, side, 1);
        r.data = shown.iter().map(|v| *v as f32).collect();
        s.cells = Some(Cells { raster: r, numbers: false, texts: Vec::new(), index: None });
        s.cell_style.range = Some(colors);
    } else {
        let points: Vec<P3> = (0..side * side).map(|k| row.place(&[us[k % side], vs[k / side], shown[k]])).collect();
        let mut l = Layer::new(Role::Main, &points).colored(shown.iter().map(|v| *v as f32).collect(), Palette::Value);
        l.grid = Some([side, side]);
        l.range = Some(colors);
        s.fill(l);
    }
    let gap = full.iter().zip(&shown).map(|(f, v)| if asked.stage == Stage::Rest { v.abs() } else { (f - v).abs() }).fold(0.0f64, f64::max);
    if matches!(asked.stage, Stage::Sum | Stage::Rest) {
        let gap = if gap <= 1e-12 * (hi - lo).abs().max(hi.abs()) { 0.0 } else { gap };
        s.note(format!("図の {side} × {side} の点で見た、元の式と {} 項の和の差の最大は {}（点で見た値で、範囲全体での上限ではありません）", asked.n, short(gap)));
    }
    let others: Vec<String> = (0..d).filter(|i| *i != a && *i != b).map(|i| format!("{} = {}", inputs[i].name, short(inputs[i].rest + inputs[i].slope * still[i]))).collect();
    s.note(format!("図は横が {}、{}が {}{}。色は {} から {} まで（幅は、どの段でも同じ）", inputs[a].name, if row.flat { "縦" } else { "奥" }, inputs[b].name, if others.is_empty() { String::new() } else { format!("、ほかの入力は {} に止めた断面", others.join("・")) }, short(colors.0), short(colors.1)));
    if whole > 0.0 {
        s.graphs.push(MiniSeries {
            title: "項の番号ごとの、分散の割合".into(),
            xs: (1..=parts.masks.len()).map(|k| k as f64).collect(),
            series: vec![Series { name: "その項".into(), ys: parts.shares.iter().map(|v| v / whole).collect() }, Series {
                name: "足した所まで".into(),
                ys: parts.shares.iter().scan(0.0, |t, v| {
                    *t += v / whole;
                    Some(*t)
                }).collect(),
            }],
            log: [false, false],
            follow: Follow::At(asked.n as f64),
        });
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit(m: usize) -> Rule {
        fieldnum::orthogonal::legendre(m).gauss(m).into_iter().map(|(x, w)| (0.5 + 0.5 * x, w)).collect()
    }

    #[test]
    fn the_product_on_the_unit_square() {
        // f = xy: f₀ = 1/4、f₁ = (x − 1/2)/2 → 1/48 ずつ、f₁₂ = (x − 1/2)(y − 1/2) → 1/144
        let r = [unit(6), unit(5)];
        let v: Vec<f64> = r[1].iter().flat_map(|y| r[0].iter().map(move |x| x.0 * y.0)).collect();
        let p = divide(&r, v);
        assert_eq!(p.masks, [0, 1, 2, 3]);
        let want = [0.0, 1.0 / 48.0, 1.0 / 48.0, 1.0 / 144.0];
        assert!((p.mean - 0.25).abs() < 1e-14 && p.shares.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-14));
    }

    #[test]
    fn three_inputs_with_one_interaction() {
        // f = x + yz（[0,1]³）: 1/12・主効果 y, z は 1/48 ずつ・y×z は 1/144
        let r = [unit(3), unit(4), unit(5)];
        let v: Vec<f64> = r[2].iter().flat_map(|z| r[1].iter().flat_map({ let r = &r; move |y| r[0].iter().map(move |x| x.0 + y.0 * z.0) })).collect();
        let p = divide(&r, v);
        let at = |m: usize| p.shares[p.masks.iter().position(|k| *k == m).unwrap()];
        assert_eq!(p.masks, [0, 1, 2, 4, 3, 5, 6, 7]);
        for (m, want) in [(1, 1.0 / 12.0), (2, 1.0 / 48.0), (4, 1.0 / 48.0), (3, 0.0), (5, 0.0), (6, 1.0 / 144.0), (7, 0.0)] {
            assert!((at(m) - want).abs() < 1e-14, "{m}: {}", at(m));
        }
    }
}
