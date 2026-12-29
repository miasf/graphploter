//! 小さなグラフのある答え: 特異値と HOSVD・低い展開の階数の近似・階数 2 で近づく列・TT 分解・数値で探した CP 分解。
//!
//! 小数で計算した答えには「約」と残差を付け、階数の証明に使わない

use fieldnum::decompose::C;
use fieldnum::tensor_ranks::{self as core, numeric, two, Over, Simple};

use super::answers::{self, field, list, natural, size};
use super::surds::{approx, Surds};
use super::Given;
use crate::exact::radical_field::Rad;
use crate::limit::number_text;
use crate::scene::{Follow, MiniSeries, Scene, Series};

const FAILED: &str = "特異値分解が、大きすぎる成分のせいで計算できませんでした";

/// 残差の文。丸めの大きさなら、そう書く
fn left_text(left: f64, whole: f64) -> String {
    if left <= 1e-12 * whole { "丸めの大きさ（‖T‖ の 10⁻¹² 倍以下）".into() } else { format!("約 {}", number_text(left)) }
}

fn bars(title: &str, columns: Vec<(String, Vec<f64>)>, log: bool) -> MiniSeries {
    let n = columns.iter().map(|c| c.1.len()).max().unwrap_or(0);
    let series = columns.into_iter().map(|(name, ys)| Series { name, ys: (0..n).map(|k| ys.get(k).copied().unwrap_or(f64::NAN)).collect() }).collect();
    MiniSeries { title: title.into(), xs: (1..=n).map(|k| k as f64).collect(), series, log: [false, log], follow: Follow::None }
}

fn drawn(t: &Given, out: &mut Scene) -> Result<Vec<fieldnum::decompose::Svd>, String> {
    let s = numeric::singular(&t.shape, &t.floats()).ok_or(FAILED)?;
    out.graphs.push(bars("展開ごとの特異値（大きい順）", s.iter().enumerate().map(|(k, s)| (format!("軸 {}", k + 1), s.s.clone())).collect(), false));
    Ok(s)
}

/// HOSVD $T=G\times_1U_1\times_2U_2\cdots$: 特異値・芯の形
pub(crate) fn hosvd(t: &Given) -> Result<Scene, String> {
    let ranks = answers::multilinear(t)?;
    let x = t.floats();
    let whole = numeric::norm(&x);
    let k = numeric::hosvd(&t.shape, &x, &ranks).ok_or(FAILED)?;
    let (values, repeated) = answers::singular_text(t)?;
    let mut out = Scene::new(format!("HOSVD（直交する因子と、形 {} のコアテンソル）。特異値 {values}", size(&ranks)));
    out.note(repeated);
    out.note(format!("コアテンソルの形は展開の階数 {}。因子を掛け戻すと、もとのテンソルとの差は{}", list(&ranks), left_text(k.residual, whole)));
    drawn(t, &mut out)?;
    Ok(out)
}

/// 展開の階数が `ranks` 以下の、近いテンソル
pub(crate) fn nearer(t: &Given, ranks: &[usize]) -> Result<Scene, String> {
    if ranks.len() != t.shape.len() {
        return Err(format!("展開の階数は、軸の数と同じ {} 個を書いてください（例: {}）", t.shape.len(), list(&vec![1; t.shape.len()])));
    }
    if ranks.contains(&0) {
        return Err("展開の階数は 1 以上にしてください（0 なら、近いのは 0 のテンソルだけ）".into());
    }
    let x = t.floats();
    let whole = numeric::norm(&x);
    let first = numeric::hosvd(&t.shape, &x, ranks).ok_or(FAILED)?;
    let best = numeric::nearer(&t.shape, &x, ranks, STARTS, 300).ok_or(FAILED)?;
    let own = answers::multilinear(t)?;
    let mut out = Scene::default();
    let s = drawn(t, &mut out)?;
    let low = numeric::distance_bound(&s, ranks);
    let inside = own.iter().zip(ranks).all(|(a, b)| a <= b);
    out.kind = if inside {
        format!("もとのテンソルの展開の階数 {} が {} 以下なので、最も近いのはもとのテンソル（距離 0）", list(&own), list(ranks))
    } else {
        format!("展開の階数 {} 以下で近いテンソル（近似）。残差 約 {}（‖T‖ の約 {} 倍）", list(ranks), number_text(best.residual), number_text(best.residual / whole))
    };
    // 最も近い、と言えるのは、下界に届いたときだけ
    out.note(if inside {
        format!("因子を掛け戻した差は{}", left_text(best.residual, whole))
    } else if best.residual - low <= 1e-9 * whole {
        format!("捨てた特異値から、どの近似の残差も約 {} 以上。それに届いたので、小数の丸めの範囲で、最も近い", number_text(low))
    } else {
        format!("捨てた特異値から、どの近似の残差も約 {} 以上。ここで見つけたものが、最も近いとは言い切れません", number_text(low))
    });
    out.note(format!("HOSVD を切っただけなら残差 約 {}。そこと乱数の出発点 {STARTS} 個までから、1 軸ずつ取り直した中の最も近いもの", number_text(first.residual)));
    Ok(out)
}

/// 階数 2 のテンソルで近づく列の、誤差と係数
pub(crate) fn approach(t: &Given, over: Over, known: answers::Known) -> Result<Scene, String> {
    let a = answers::border_rank(t, over, known)?;
    let mut out = Scene::new(a.kind);
    a.notes.into_iter().for_each(|n| out.note(n));
    if let Some(m) = answers::border(t, over, known)?.made {
        out.graphs.push(curves(&t.shape, &m));
    }
    Ok(out)
}

/// $h=1,\dots,10^{-4}$ での $\lVert S(h)-T\rVert$ と、項の長さ。誤差は、差をちょうど展開した $hE_1+h^2E_2$ から（桁落ちしない）
fn curves(shape: &[usize], m: &two::Tangent<Rad>) -> MiniSeries {
    let f = Surds::default();
    let float = |v: &[Rad]| v.iter().map(|x| { let z = approx(x); C(z.0, z.1) }).collect::<Vec<C>>();
    let [one, two] = m.error(&f, shape).map(|e| float(&e));
    let base: f64 = m.base.iter().map(|v| numeric::norm(&float(v))).product();
    let xs: Vec<f64> = (0..=32).map(|k| 10f64.powf(-f64::from(k) / 8.0)).collect();
    let error = xs.iter().map(|h| numeric::norm(&one.iter().zip(&two).map(|(a, b)| C(h * a.0 + h * h * b.0, h * a.1 + h * h * b.1)).collect::<Vec<_>>())).collect();
    let size = xs.iter().map(|h| base / h).collect();
    MiniSeries {
        title: "h を 0 に近づけたときの、誤差と係数".into(),
        xs,
        series: vec![Series { name: "誤差 ‖S(h) − T‖".into(), ys: error }, Series { name: "項の長さ ‖a⊗b⊗c‖/|h|".into(), ys: size }],
        log: [true, true],
        follow: Follow::None,
    }
}

/// TT 分解（左から順の特異値分解）
pub(crate) fn train(t: &Given) -> Result<Scene, String> {
    let ranks = answers::train(t)?;
    let x = t.floats();
    let whole = numeric::norm(&x);
    let mut out = Scene::default();
    if whole == 0.0 {
        out.kind = "TT 分解: 0 のテンソル（内部の次元はすべて 0）".into();
        return Ok(out);
    }
    let parts = numeric::train(&t.shape, &x, &ranks).ok_or(FAILED)?;
    let left = numeric::distance(&numeric::joined(&parts), &x);
    out.kind = format!("TT 分解。内部の次元 {}", list(&ranks));
    out.note(format!("部品の形は {}。成分は {} 個から {} 個に", parts.iter().map(|p| size(&p.shape)).collect::<Vec<_>>().join("・"), t.items.len(), parts.iter().map(|p| p.items.len()).sum::<usize>()));
    out.note(format!("内部の次元は、左の軸と残りの軸に分けた行列の、厳密に求めた階数。部品を掛け戻すと、もとのテンソルとの差は{}", left_text(left, whole)));
    let cuts = (1..t.shape.len())
        .map(|k| {
            let rows: Vec<usize> = (0..k).collect();
            let cols: Vec<usize> = (k..t.shape.len()).collect();
            let m = core::matricize(&t.shape, &x, &rows, &cols);
            Some((format!("軸 {k} まで"), fieldnum::decompose::svd(m.rows, m.cols, &m.a)?.s))
        })
        .collect::<Option<Vec<_>>>()
        .ok_or(FAILED)?;
    if !cuts.is_empty() {
        out.graphs.push(bars("切る所ごとの特異値（大きい順）", cuts, false));
    }
    Ok(out)
}

fn float_terms(terms: &[Simple<C>]) -> String {
    let round = |x: f64| if x.abs() < 5e-5 { 0.0 } else { (x * 1e4).round() / 1e4 };
    let number = |z: &C| {
        let (a, b) = (round(z.0), round(z.1));
        match (a, b) {
            (a, 0.0) => number_text(a),
            (0.0, b) => format!("{}i", number_text(b)),
            (a, b) => format!("{}{}{}i", number_text(a), if b < 0.0 { "" } else { "+" }, number_text(b)),
        }
    };
    terms.iter().map(|t| t.iter().map(|v| format!("({})", v.iter().map(number).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join("⊗")).collect::<Vec<_>>().join(" + ")
}

/// 出発点の数と、1 つの出発点からの更新の回数
const STARTS: usize = 6;
const ROUNDS: usize = 1500;

/// `r` 項の CP 分解を数値で探す
pub(crate) fn search(t: &Given, r: usize) -> Result<Scene, String> {
    if r == 0 {
        return Err("項の数は 1 以上にしてください".into());
    }
    let over = natural(t);
    let b = answers::bounds(t, over, None)?;
    let x = t.floats();
    if numeric::norm(&x) == 0.0 {
        return Ok(Scene::new("0 のテンソル（項は要りません。CP 階数 0）"));
    }
    let known = match b.exact() {
        Some(k) => format!("{}の CP 階数はちょうど {k}（別に証明済み）", field(over)),
        None => format!("{}の CP 階数は {} 以上 {} 以下", field(over), b.low, b.high),
    };
    let f = numeric::search(&t.shape, &x, r, STARTS, ROUNDS).ok_or("分解を数値で探せませんでした")?;
    let near = f.relative < 1e-9;
    let mut out = Scene::new(if near {
        format!("{r} 項の分解の候補（数値。残差は{}）", left_text(f.relative, 1.0))
    } else {
        format!("{r} 項では、残差 ‖T‖ の約 {} 倍までしか近づけませんでした（数値）", number_text(f.relative))
    });
    out.note(format!("{known}。残差が小さいことも、見つからないことも、階数の証明ではありません"));
    let escape = if !near && f.largest > 10.0 { "。項が大きくなり続けるのは、階数の低いテンソルで近づいているだけのしるし" } else { "" };
    out.note(format!("{}の係数で、出発点 {} 個・更新 {} 回。最大の項のノルムは ‖T‖ の約 {} 倍{escape}", if over == Over::Real { "実数" } else { "複素数" }, f.starts, f.rounds, number_text(f.largest)));
    out.note(format!("候補（小数 4 桁）: {}", float_terms(&f.terms)));
    Ok(out)
}
