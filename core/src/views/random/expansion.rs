//! 乱数の行の ⚙「展開」（鍵 `expand`）: 量を有限個の項に分けて、項ごと・足した所まで・元との差を同じ位置で切り替える。
//!
//! | `expand` | 使える行 | 項 |
//! |---|---|---|
//! | `kappa` | 量 1 つ（$X\sim\dots$・$Z=X+Y$） | $\ln E[e^{tZ}]$ の $\kappa_kt^k/k!$ |
//! | `poly` | 乱数 1 つの量 $g(X)$ | 分布の直交多項式 $c_kp_k(x)$ |
//! | `effects` | 独立な乱数の量 $f(X_1,X_2,\dots)$ | 主効果と交互作用（[`super::effects`]） |
//! | `pairs` | 積の平均 $E[X_1X_2X_3X_4]$ | 組み分けごとのキュムラントの積（[`super::pairing`]） |
//!
//! 見せる段は `exstage`: `whole`（元の式）・`term`（選んだ 1 項）・`sum`（足した所まで。既定）・`rest`（元 − 足した所まで）。
//! 項の番号・数は `exn`（1 から。`term` では、その番号の項）。数のほか、スライダーの式でもよい。
//!
//! **有限個の項の和と、無限に足したときの収束は別のこと**: 図と文は有限個の和だけを言い、収束する範囲は判定しない。
//! 「見えている点での最大の差」は、点を並べて見た値で、範囲の全部での上限ではない（文にもそう書く）

use super::expect::{Failure, Terms};
use super::moments::{reached, Reached};
use super::*;
use fieldnum::orthogonal::{charlier, discrete, hermite, laguerre, legendre, Recurrence};

/// 曲線の点の数（1 つ目の端から等間隔）
const FINE: usize = 400;

/// 見せる段
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Stage {
    Whole,
    Term,
    Sum,
    Rest,
}

/// ⚙ の読み取り
pub(super) struct Asked {
    pub stage: Stage,
    /// 項の番号・数（1 から）
    pub n: usize,
}

impl Asked {
    pub(super) fn read(row: &Row, most: Option<usize>, start: usize) -> Result<Asked, String> {
        let stage = match row.settings.text("exstage").map(str::trim) {
            Some("whole") => Stage::Whole,
            Some("term") => Stage::Term,
            Some("rest") => Stage::Rest,
            _ => Stage::Sum,
        };
        let text = row.settings.text("exn").map(str::trim).filter(|t| !t.is_empty());
        let n = match text {
            Some(t) => row.number(t, "項の数")?,
            None => start as f64,
        };
        let n = n.round().max(1.0) as usize;
        Ok(Asked { stage, n: most.map_or(n, |m| n.min(m)) })
    }

    /// 図の見出しの後ろ（項の名前は `term`）
    pub(super) fn title(&self, term: &str, last: bool) -> String {
        match self.stage {
            Stage::Whole => "元の式".into(),
            Stage::Term => format!("{} 番目の項 {term} だけ", self.n),
            Stage::Sum => format!("{} 項を足した所まで{}", self.n, if last { "（すべての項）" } else { "" }),
            Stage::Rest => format!("元の式 − {} 項の和", self.n),
        }
    }
}

/// ⚙ を入れた行の絵。入れていなければ `None`
pub(super) fn row(row: &Row) -> Result<Option<Scene>, String> {
    let kind = match row.settings.text("expand").map(str::trim) {
        Some(k @ ("kappa" | "poly" | "effects" | "pairs")) => k,
        _ => return Ok(None),
    };
    if kind == "pairs" {
        return match super::pairing::row(row)? {
            Some(s) => Ok(Some(s)),
            None => Err("⚙「展開」の「組み分け」は、平均だけの行 E[XYZW]・E[X⁴] で使えます（⚙ で「しない」に戻せます）".into()),
        };
    }
    let Some(e) = subject(row)? else {
        return Err("⚙「展開」のこの選び方は、乱数 1 つの宣言 X ∼ … か、量だけの行（X + Y・Z = f(X, Y)）で使えます（⚙ で「しない」に戻せます）".into());
    };
    let mut s = match kind {
        "kappa" => generating(row, &e),
        "poly" => orthogonal(row, &e),
        _ => super::effects::row(row, &e.0, &e.1),
    }?;
    // 続いた値の量の分布の図には塗りがある。展開の図にも空の塗りを置いて、⚙ の「面の濃さ」の欄を同じ所に残す（選んでも下の欄が動かない）
    let smooth = super::expect::nodes(&e.0).is_some_and(|n| n.iter().any(|n| super::expect::atoms_of(n).is_none()));
    if s.fills.is_empty() && smooth && row.draw {
        s.fill(Layer::new(Role::Faint, &[]));
    }
    Ok(Some(s))
}

/// 行の量: 宣言の行なら 1 つ目の名前、量だけの行・`Z = 式` ならその式（展開した式と、展開する前の式）。値の行・曲線の行なら `None`
fn subject(row: &Row) -> Result<Option<(Expr, Expr)>, String> {
    let defs = current_defs();
    let source = row.source;
    let written = if let Some((left, _)) = sides(source).filter(|_| source.contains('∼')) {
        match left_names(left) {
            Some((names, index)) if index.is_empty() => Expr::Var(names[0].clone()),
            Some((names, index)) => Expr::Index { name: names[0].clone(), index: Box::new(if index.len() == 1 { num(1.0) } else { Expr::Tuple(vec![num(1.0); index.len()]) }) },
            None => return Ok(None),
        }
    } else {
        if source.contains('∼') || !mentions(source, &defs.views) {
            return Ok(None);
        }
        let taken = |n: &str| defs.get(n).is_some() || words::taken(n, source, row.params, &defs.views, &defs.views.lines());
        let text = words::rewritten_row(source, &defs.views, &taken);
        match quantity(text.as_deref().unwrap_or(source), &defs.views, row) {
            Some(e) => e,
            None => return Ok(None),
        }
    };
    let e = all(|| crate::expand::expand(&written, row.params)).map_err(explain)?;
    // E[X] だけの行・座標の入った行は、今までの絵のまま
    if !random(&e) || !free_vars(&e, row.params).is_empty() {
        return Ok(None);
    }
    if matches!(e, Expr::Tuple(_) | Expr::List(..)) {
        return Err("展開は、数 1 つの量の行で使えます（組なら成分ごとに書く）".into());
    }
    Ok(Some((e, written)))
}

/// 横の値 `xs` での、段ごとの曲線を描く。`whole`・`terms`（項ごと）は、値の無い所を `NaN` に
fn curves(row: &Row, s: &mut Scene, asked: &Asked, xs: &[f64], whole: &[f64], terms: &[Vec<f64>], dots: bool) {
    let sum: Vec<f64> = (0..xs.len()).map(|j| terms.iter().take(asked.n).map(|t| t[j]).sum()).collect();
    let rest: Vec<f64> = whole.iter().zip(&sum).map(|(w, s)| w - s).collect();
    let line = |ys: &[f64]| -> Vec<P3> { xs.iter().zip(ys).map(|(x, y)| if y.is_finite() { row.place(&[*x, *y]) } else { BREAK }).collect() };
    let mut draw = |role: Role, ys: &[f64], name: &str| {
        if dots {
            let points: Vec<P3> = xs.iter().zip(ys).filter(|p| p.1.is_finite()).map(|(x, y)| row.place(&[*x, *y])).collect();
            s.point(Layer::new(role, &points).named(name));
        } else {
            s.line(Layer::new(role, &line(ys)).named(name));
        }
    };
    if asked.stage != Stage::Whole && asked.stage != Stage::Rest {
        draw(Role::Aux, whole, "元の式");
    }
    match asked.stage {
        Stage::Whole => draw(Role::Main, whole, "元の式"),
        Stage::Term => {
            if let Some(t) = terms.get(asked.n - 1) {
                draw(Role::Main, t, "選んだ項");
            }
        }
        Stage::Sum => draw(Role::Main, &sum, "足した所まで"),
        Stage::Rest => draw(Role::Main, &rest, "元との差"),
    }
    let gap = rest.iter().filter(|v| v.is_finite()).fold(0.0f64, |m, v| m.max(v.abs()));
    if rest.iter().any(|v| v.is_finite()) {
        let scale = whole.iter().filter(|v| v.is_finite()).fold(0.0f64, |m, v| m.max(v.abs()));
        let gap = if gap <= 1e-11 * scale { 0.0 } else { gap };
        s.note(format!("図の {} 点で見た、元の式と {} 項の和の差の最大は {}（点で見た値で、範囲全体での上限ではありません）", rest.iter().filter(|v| v.is_finite()).count(), asked.n, short(gap)));
    }
}

fn numbered(name: &str, k: usize) -> String {
    let low: String = k.to_string().chars().map(|c| char::from_u32('₀' as u32 + c.to_digit(10).unwrap_or(0)).unwrap_or('?')).collect();
    format!("{name}{low}")
}

/// 値の並びの文 `κ₁ = 1、κ₂ = 2`（多ければ終わりを省く）
fn list(name: &str, from: usize, v: &[f64]) -> String {
    let shown: Vec<String> = v.iter().take(8).enumerate().map(|(k, v)| format!("{} = {}", numbered(name, from + k), short(*v))).collect();
    format!("{}{}", shown.join("、"), if v.len() > 8 { "、…" } else { "" })
}

// ---------------------------------------------------------------------------
// ln E[e^{tZ}]
// ---------------------------------------------------------------------------

/// $E[e^{tZ}]$ の、`ts` での値（有限でない所・求められない所は `NaN`）。2 つ目は、式で書けたか
fn mgf(x: &mut Expander, e: &Expr, ts: &[f64]) -> (Vec<f64>, bool) {
    const T: &str = "#expand";
    let power = bin(BinOp::Pow, Expr::Const(Constant::E), mul(Expr::Var(T.into()), e.clone()));
    let form = given::lettered(x, &power, None, false).map(|f| f.0).or_else(|| generating::exponential(&power));
    if let Some(prog) = form.and_then(|f| Program::compile_with(&f, &[T], x.params).ok()) {
        let mut out = vec![0.0; ts.len()];
        prog.eval_batch_real(&[ts], &mut out);
        return (out, true);
    }
    // 式にできない量は、t ごとに積分で（分からない所は描かない）
    let at = |t: f64| match reached(&bin(BinOp::Pow, Expr::Const(Constant::E), mul(num(t), e.clone())), None, Statistic::Mean, x.params) {
        Ok(Reached::Value(v, _)) => v,
        _ => f64::NAN,
    };
    let job = timing::job();
    let mut done = 0;
    let out = ts
        .iter()
        .map(|t| {
            if job.out_of_time() {
                return f64::NAN;
            }
            done += 1;
            if *t == 0.0 { 1.0 } else { at(*t) }
        })
        .collect();
    if done < ts.len() {
        timing::note_unfinished(&format!("曲線の点 {done} 個まで"));
    }
    (out, false)
}

fn generating(row: &Row, (e, _): &(Expr, Expr)) -> Result<Scene, String> {
    let asked = Asked::read(row, None, 3)?;
    let mut kappa = Vec::new();
    let mut stopped = None;
    for k in 1..=asked.n {
        match cumulant::exact(&vec![e.clone(); k], row.params)? {
            Reached::Value(v, _) => kappa.push(v),
            Reached::Endless => {
                stopped = Some(format!("{} から先はありません（{k} 次のモーメントが有限でない）", numbered("κ", k)));
                break;
            }
            Reached::No => {
                stopped = Some(format!("{} は、分布の式・和・積分では求められませんでした（標本の値では展開しません）", numbered("κ", k)));
                break;
            }
        }
    }
    if kappa.is_empty() {
        return Err(format!("この量は、キュムラントで展開できません: {}", stopped.unwrap_or_default()));
    }
    let term = format!("{}t{}/{}!", numbered("κ", asked.n), if asked.n == 1 { String::new() } else { format!("^{}", asked.n) }, asked.n);
    let mut s = Scene::new(format!("ln E[e^(tZ)] の展開: {}", asked.title(&term, false)));
    s.note(list("κ", 1, &kappa));
    if let Some(t) = stopped {
        s.note(t);
        if asked.stage != Stage::Whole {
            s.problem = Some(format!("{} 項の和は作れません（使えるのは {} 項まで）", asked.n, kappa.len()));
            return Ok(s);
        }
    }
    s.note("横が t。項は κ_k t^k/k!（κ₁ は平均、κ₂ は分散）");
    if !row.draw {
        return Ok(s);
    }
    let defs = current_defs();
    let mut x = Expander::new(&defs, row.params);
    // 式にできない量は積分を何度もするので、点を減らす
    let linear = parts_known(e, row.params);
    let fine = if linear && !row.coarse { FINE } else { 80 };
    let xs: Vec<f64> = (0..=fine).map(|k| row.view[0] + (row.view[1] - row.view[0]) * k as f64 / fine as f64).collect();
    let (m, _) = mgf(&mut x, e, &xs);
    let whole: Vec<f64> = m.iter().map(|v| if *v > 0.0 && v.is_finite() { v.ln() } else { f64::NAN }).collect();
    let missing = whole.iter().filter(|v| v.is_nan()).count();
    {
        s.note(if missing == 0 {
            "元の曲線は、見えているどの t にもあります"
        } else if missing == whole.len() {
            "E[e^(tZ)] は、見えているどの t でも有限にならない（か、求められない）ので、元の曲線はありません"
        } else {
            "曲線の切れている t では、E[e^(tZ)] が有限にならないか、求められません"
        });
    }
    let mut factorial = 1.0;
    let terms: Vec<Vec<f64>> = kappa
        .iter()
        .enumerate()
        .map(|(j, k)| {
            factorial *= (j + 1) as f64;
            xs.iter().map(|x| k * x.powi(j as i32 + 1) / factorial).collect()
        })
        .collect();
    curves(row, &mut s, &asked, &xs, &whole, &terms, false);
    s.note("足した所までは t の多項式で、どの t にも値があります。無限に足した級数がどの t で収束するかは、ここでは判定していません");
    Ok(s)
}

/// 名前のある分布・値の表の 1 次式か（式から早く計算できる）
fn parts_known(e: &Expr, params: &Params) -> bool {
    super::expect::parts_of(e, params).is_some()
}

// ---------------------------------------------------------------------------
// 直交多項式
// ---------------------------------------------------------------------------

/// 分布 1 つの直交多項式。横の値は $\xi=(x-m)/s$、`lead[k]` は教科書の書き方の先頭の係数（$P_k=\text{lead}_k\,p_k$）
pub(super) struct Family {
    pub name: &'static str,
    /// 多項式の文字
    pub letter: &'static str,
    pub middle: f64,
    pub scale: f64,
    pub rule: Recurrence,
    pub lead: Vec<f64>,
}

impl Family {
    /// 分布の節 `node` の、`n` 個の多項式（$k=0,\dots,n-1$）
    pub(super) fn of(node: &Expr, n: usize, params: &Params) -> Result<Family, String> {
        let ones = |r: Recurrence| (vec![1.0; r.len()], r);
        let plain = "先頭の係数が 1 の、この分布の直交多項式";
        if let Some((law, mean)) = law_of_node(node) {
            let family = |name, letter, middle, scale, (lead, rule): (Vec<f64>, Recurrence)| Ok(Family { name, letter, middle, scale, rule, lead });
            match law {
                Dist::Normal { mean, var } if var > 0.0 => return family("エルミート多項式 He_k", "He", mean, var.sqrt(), ones(hermite(n))),
                Dist::Uniform { a, b } if b > a => {
                    // P_k の先頭の係数 (2k)!/(2^k k!²)
                    let mut lead = vec![1.0];
                    (1..n).for_each(|k| lead.push(lead[k - 1] * (2 * k - 1) as f64 / k as f64));
                    return family("ルジャンドル多項式 P_k", "P", 0.5 * (a + b), 0.5 * (b - a), (lead, legendre(n)));
                }
                Dist::Exp { rate } => return family("ラゲールの多項式（先頭の係数 1）", "p", 0.0, 1.0 / rate, ones(laguerre(1.0, n))),
                Dist::Gamma { k, theta } => return family("ラゲールの陪多項式（先頭の係数 1）", "p", 0.0, theta, ones(laguerre(k, n))),
                Dist::Poisson { rate } => return family("シャリエの多項式（先頭の係数 1）", "p", 0.0, 1.0, ones(charlier(rate, n))),
                _ if !mean.is_finite() => return Err("この分布には平均もないので、直交多項式がありません".into()),
                Dist::StudentT { .. } | Dist::FRatio { .. } | Dist::Cauchy { .. } => return Err("この分布は裾が重く、高い次数のモーメントが有限でないので、直交多項式の並びが途中で終わります。この展開は使えません".into()),
                Dist::LogNormal { .. } => return Err("対数正規分布は、モーメントがすべて有限でも、多項式の和で近づけない量があるので、この展開は使えません（X = e^Z と書いて、正規分布の Z の量にしてください）".into()),
                _ => {}
            }
        }
        if let Some(atoms) = super::expect::atoms_of(node) {
            let rule = discrete(&atoms, n);
            return Ok(Family { name: plain, letter: "p", middle: 0.0, scale: 1.0, lead: vec![1.0; rule.len()], rule });
        }
        // ほかの続いた値の分布: 細かい点と重さに分けてから、有限個の値の手順で
        let (Expr::Num(m), Expr::Num(v)) = moments(node).ok_or("この分布の直交多項式は求められません")? else { return Err("この分布の平均と分散が決まりません".into()) };
        if !(m.is_finite() && v.is_finite() && v > 0.0) {
            return Err("この分布の分散が有限でないので、直交多項式で展開できません".into());
        }
        let s = v.sqrt();
        let atoms: Vec<(f64, f64)> = fine(node, params, None, 20).ok_or("この分布の直交多項式は求められません")?.into_iter().map(|(x, w)| ((x - m) / s, w)).collect();
        // 点に分けた分布の全体・平均・分散が、もとの分布と合うか
        let sum = |f: &dyn Fn(f64) -> f64| atoms.iter().map(|(x, w)| w * f(*x)).sum::<f64>();
        if (sum(&|_| 1.0) - 1.0).abs() > 1e-8 || sum(&|x| x).abs() > 1e-7 || (sum(&|x| x * x) - 1.0).abs() > 1e-6 {
            return Err("この分布は端で急に大きくなるか裾が長く、直交多項式を確かな桁で求められませんでした".into());
        }
        let rule = discrete(&atoms, n);
        Ok(Family { name: plain, letter: "p", middle: m, scale: s, lead: vec![1.0; n], rule })
    }

    /// 多項式の変数 $\xi$ の、節 `node` の式
    fn variable(&self, node: &Expr) -> Expr {
        let off = if self.middle == 0.0 { node.clone() } else { sub(node.clone(), num(self.middle)) };
        if self.scale == 1.0 { off } else { div(off, num(self.scale)) }
    }
}

/// 続いた値の分布の $E[g\,p_k]$（$k<n$）を、1 組の細かい点でまとめて。点の数を変えて合わなければ `None`（1 つずつの積分に任せる）
fn together(e: &Expr, node: &Expr, family: &Family, n: usize, params: &Params) -> Option<Vec<f64>> {
    const X: &str = "#expand";
    let g = e.rewrite(&|m: &Expr| (m == node).then(|| Expr::Var(X.into())));
    let prog = Program::compile_with(&g, &[X], params).ok()?;
    let run = |points: usize| -> Option<Vec<f64>> {
        let atoms = fine(node, params, Some(&g), points)?;
        let xs: Vec<f64> = atoms.iter().map(|a| a.0).collect();
        let mut ys = vec![0.0; xs.len()];
        prog.eval_batch_real(&[&xs], &mut ys);
        let mut out = vec![0.0; n];
        for ((x, w), y) in atoms.iter().zip(&ys).filter(|p| p.0 .1 > 0.0) {
            if !y.is_finite() {
                return None;
            }
            let p = family.rule.values(n - 1, (x - family.middle) / family.scale);
            out.iter_mut().zip(p).for_each(|(o, p)| *o += w * y * p);
        }
        Some(out)
    };
    let (rough, sharp) = (run(14)?, run(20)?);
    let size = |v: &[f64]| v.iter().enumerate().map(|(k, c)| c.abs() / family.rule.size(k).sqrt()).fold(0.0, f64::max);
    let gap: Vec<f64> = rough.iter().zip(&sharp).map(|(a, b)| a - b).collect();
    (size(&gap) <= 1e-11 * size(&sharp)).then_some(sharp)
}

/// 続いた値の分布を、細かい点と重さに分ける（累積の割合で区切った区間ごとに、`points` 点のガウスの公式）。`g` の折れ目・特異点でも分ける
fn fine(node: &Expr, params: &Params, g: Option<&Expr>, points: usize) -> Option<Vec<(f64, f64)>> {
    let mut shares = vec![1e-13, 1e-10, 1e-7, 1e-5, 1e-3];
    shares.extend((1..50).map(|k| 0.02 * f64::from(k)));
    let ends: Vec<f64> = shares[..5].iter().rev().map(|p| 1.0 - p).collect();
    shares.extend(ends);
    let (mut cuts, density): (Vec<f64>, Box<dyn Fn(&[f64]) -> Vec<f64>>) = if let Some((d, _)) = law_of_node(node) {
        // とびとびの値は積分しない（呼ぶ側が和で求める）
        if d.discrete() {
            return None;
        }
        let mut cuts: Vec<f64> = shares.iter().map(|p| d.quantile(&|x| crate::views::spread::below(&d, x), *p)).collect();
        let (a, b) = d.support();
        cuts.extend([a, b].into_iter().filter(|v| v.is_finite()));
        // 高い次数の多項式では、密度の小さい裾も効く
        let (m, sd) = d.middle();
        cuts.extend([9.0, 12.0, 16.0, 22.0, 30.0, 40.0].iter().flat_map(|k| [m - k * sd, m + k * sd]).filter(|x| (a..=b).contains(x)));
        (cuts, Box::new(move |xs| xs.iter().map(|x| d.pdf(*x)).collect()))
    } else {
        let Expr::Call(_, args) = node else { return None };
        let (Expr::Num(kind), Expr::Num(id)) = (&args[0], &args[1]) else { return None };
        let t = table(*id as u64).filter(|_| *kind as usize == FROM_TABLE)?;
        let Table::Density(d, own) = &*t else { return None };
        let mut cuts: Vec<f64> = [0.0].iter().chain(&shares).chain(&[1.0]).map(|p| d.quantile(*p)).collect();
        let (lo, hi) = (cuts[0], *cuts.last()?);
        cuts.extend(crate::breakpoints::find(&own.body, SAMPLE, params, lo, hi).points.into_iter().filter(|c| (lo..=hi).contains(c)));
        let t = t.clone();
        (cuts, Box::new(move |xs| {
            let Table::Density(d, own) = &*t else { return vec![0.0; xs.len()] };
            let mut out = vec![0.0; xs.len()];
            own.prog.eval_batch_real(&[xs], &mut out);
            out.iter().map(|v| if v.is_finite() { v / d.total } else { 0.0 }).collect()
        }))
    };
    cuts.retain(|c| c.is_finite());
    cuts.sort_by(f64::total_cmp);
    if let (Some(g), Some(lo), Some(hi)) = (g, cuts.first().copied(), cuts.last().copied()) {
        cuts.extend(crate::breakpoints::find(g, "#expand", params, lo, hi).points.into_iter().filter(|c| (lo..=hi).contains(c)));
        cuts.sort_by(f64::total_cmp);
    }
    cuts.dedup();
    let rule = legendre(points).gauss(points);
    let mut out = Vec::new();
    for w in cuts.windows(2) {
        let (c, h) = (0.5 * (w[0] + w[1]), 0.5 * (w[1] - w[0]));
        let xs: Vec<f64> = rule.iter().map(|(x, _)| c + h * x).collect();
        out.extend(density(&xs).iter().zip(&rule).zip(&xs).map(|((p, r), x)| (*x, p * r.1 * 2.0 * h)));
    }
    Some(out)
}

/// 係数（低い次数から）の多項式を、ホーナーの形の式に
fn polynomial(c: &[f64], at: &Expr) -> Expr {
    c.iter().rev().fold(None, |out: Option<Expr>, c| Some(match out {
        None => num(*c),
        Some(e) => {
            let t = if e == num(1.0) { at.clone() } else { mul(at.clone(), e) };
            if *c == 0.0 { t } else { add(t, num(*c)) }
        }
    })).unwrap_or(num(0.0))
}

/// 値の行の終わりに出す、照合の文
fn compared(name: &str, sum: f64, true_: &Reached) -> String {
    match true_ {
        Reached::Value(v, how) => {
            let near = (sum - v).abs() <= 1e-9 * v.abs().max(1e-3);
            format!("{name}: 展開から {}、{} {}{}", short(sum), if *how == expect::How::Sum { "分布の式から" } else { "密度の積分から" }, short(*v), if near { "（丸めの範囲で同じ）".to_string() } else { format!("（差 {}）", short(sum - v)) })
        }
        Reached::Endless => format!("{name}は有限ではありません"),
        Reached::No => format!("{name}: 展開から {}（ほかの方法では求められませんでした）", short(sum)),
    }
}

fn orthogonal(row: &Row, (e, _): &(Expr, Expr)) -> Result<Scene, String> {
    let nodes = super::expect::nodes(e).ok_or("直交多項式の展開は、宣言した乱数 1 つの量 g(X) で使えます（確率過程や同時密度の成分では使えません）")?;
    let [node] = nodes.as_slice() else {
        return Err(format!("直交多項式の展開は、乱数 1 つの量 g(X) で使えます（この量は、もとの乱数 {} 個から決まります。独立な乱数の量なら「主効果と交互作用」が使えます）", nodes.len()));
    };
    let asked = Asked::read(row, None, 4)?;
    let family = Family::of(node, asked.n, row.params)?;
    let n = asked.n.min(family.rule.len());
    let asked = Asked { n, ..asked };
    let ends = family.rule.len() < Asked::read(row, None, 4)?.n || super::expect::atoms_of(node).is_some_and(|a| a.len() == n);
    // 2 乗の平均が有限でない量は、係数があっても和が量に近づかない
    let square = reached(&bin(BinOp::Pow, e.clone(), num(2.0)), None, Statistic::Mean, row.params)?;
    if matches!(square, Reached::Endless) || endless_moment(e, 2, row.params) {
        return Err("この量は 2 乗の平均が有限でないので、直交多項式で展開できません".into());
    }
    if matches!(square, Reached::No) {
        return Err("この量の 2 乗の平均を、和・積分で求められなかったので、展開できるかを決められません".into());
    }
    let at = family.variable(node);
    let polys = family.rule.coefficients(n - 1);
    let mut coefficients = Vec::new();
    let mut t = Terms::new(None, row.params);
    let quick = together(e, node, &family, n, row.params);
    for (k, p) in polys.iter().enumerate() {
        if let Some(q) = &quick {
            coefficients.push(q[k] / family.rule.size(k) / family.lead[k]);
            continue;
        }
        let product = if k == 0 { e.clone() } else { mul(e.clone(), polynomial(p, &at)) };
        let v = match t.total(&product) {
            Ok(v) => v,
            Err(Failure::Endless) => return Err(format!("{} を決める平均が有限でないので、展開できません", numbered("c", k))),
            Err(Failure::Unknown) => return Err(format!("{} を、和・積分で求められませんでした（標本の値では展開しません）", numbered("c", k))),
        };
        let own = if k == 0 { v } else { v / family.rule.size(k) };
        coefficients.push(own / family.lead[k]);
    }
    let size = coefficients.iter().zip(0..).map(|(c, k)| (c * family.lead[k]).abs() * family.rule.size(k).sqrt()).fold(0.0, f64::max);
    coefficients.iter_mut().enumerate().for_each(|(k, c)| {
        // 打ち消し合って残った丸めだけの係数は 0
        if (*c * family.lead[k]).abs() * family.rule.size(k).sqrt() <= 1e-11 * size {
            *c = 0.0;
        }
    });
    let shares: Vec<f64> = coefficients.iter().enumerate().map(|(k, c)| (c * family.lead[k]).powi(2) * family.rule.size(k)).collect();
    let term = format!("{}·{}", numbered("c", n - 1), numbered(family.letter, n - 1));
    let mut s = Scene::new(format!("直交多項式での展開: {}", asked.title(&term, ends && asked.stage == Stage::Sum)));
    let variable = if family.middle == 0.0 && family.scale == 1.0 { "ξ = x".into() } else { format!("ξ = (x − {})/{}", short(family.middle), short(family.scale)).replace("(x − −", "(x + ").replace("(x − 0)", "x") };
    s.note(format!("使う多項式は {}、中の変数は {variable}", family.name));
    s.note(list("c", 0, &coefficients));
    let mean = reached(e, None, Statistic::Mean, row.params)?;
    let var = reached(e, None, Statistic::Var, row.params)?;
    s.note(compared("平均 c₀", coefficients[0], &mean));
    let sum: f64 = shares[1..].iter().sum();
    s.note(match &var {
        Reached::Value(v, _) if *v > 0.0 => {
            let left = 1.0 - sum / v;
            let part = if left <= 1e-10 { "100 %（丸めの範囲で全部）".to_string() } else if left < 1e-4 { format!("ほとんど（足りない割合 {}）", short(left)) } else { format!("{} %", short(100.0 * (1.0 - left))) };
            format!("{}。{n} 項で分散の {part}", compared("分散 Σ c_k² E[p_k²]", sum, &var))
        }
        _ => compared("分散 Σ c_k² E[p_k²]", sum, &var),
    });
    if ends {
        s.note(format!("値が {} 個の分布なので、{} 項で終わり、値の所では元と同じです", family.rule.len(), family.rule.len()));
    }
    if !row.draw {
        return Ok(s);
    }
    // 横の範囲: 見えている所と、分布の値のある所の重なり
    let (lo, hi) = law_of_node(node).filter(|(d, _)| !d.discrete()).map_or((f64::NEG_INFINITY, f64::INFINITY), |(d, _)| d.support());
    let atoms = super::expect::atoms_of(node);
    let xs: Vec<f64> = match &atoms {
        Some(a) => {
            let mut v: Vec<f64> = a.iter().map(|p| p.0).filter(|x| (row.view[0]..=row.view[1]).contains(x)).collect();
            v.sort_by(f64::total_cmp);
            v.dedup();
            v
        }
        None => {
            let (a, b) = (row.view[0].max(lo), row.view[1].min(hi));
            if a >= b {
                Vec::new()
            } else {
                (0..=FINE).map(|k| a + (b - a) * k as f64 / FINE as f64).collect()
            }
        }
    };
    if xs.is_empty() {
        s.note("今の表示範囲には、この乱数の値がありません");
        return Ok(s);
    }
    const X: &str = "#expand";
    let prog = row.compile(&e.rewrite(&|m: &Expr| (m == node).then(|| Expr::Var(X.into()))), &[X])?;
    let mut whole = vec![0.0; xs.len()];
    prog.eval_batch_real(&[&xs], &mut whole);
    let values: Vec<Vec<f64>> = xs.iter().map(|x| family.rule.values(n - 1, (x - family.middle) / family.scale)).collect();
    let terms: Vec<Vec<f64>> = (0..n).map(|k| values.iter().map(|v| coefficients[k] * family.lead[k] * v[k]).collect()).collect();
    curves(row, &mut s, &asked, &xs, &whole, &terms, atoms.is_some());
    s.note("横が x、縦が値。有限個の項の多項式の図で、項を増やしたときに点ごとに近づくかは、ここでは判定していません");
    if n > 1 {
        let mut so_far = 0.0;
        let ys: Vec<f64> = shares[1..].iter().map(|v| {
            so_far += v;
            so_far
        }).collect();
        let mut series = vec![Series { name: "足した所までの分散".into(), ys }];
        if let Reached::Value(v, _) = var {
            series.push(Series { name: "元の分散".into(), ys: vec![v; n - 1] });
        }
        s.graphs.push(MiniSeries { title: "k 次までの分散".into(), xs: (1..n).map(|k| k as f64).collect(), series, log: [false, false], follow: Follow::None });
    }
    Ok(s)
}
