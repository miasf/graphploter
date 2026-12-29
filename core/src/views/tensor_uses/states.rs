//! 量子の状態 $\psi_{ij\dots}$ を 2 つの部分に分けたときの、シュミットの係数・部分トレース・エントロピー
//!
//! 軸の集まり $A$ と残り $B$ に分けて、$\psi$ を行の番号が $A$・列の番号が $B$ の行列 $M$ とみる。
//! $\rho_A=MM^*$（成分は $\rho_{ii'}=\sum_j\psi_{ij}\overline{\psi_{i'j}}$）の固有値は、$M$ の特異値（シュミットの係数）の 2 乗。
//! エントロピーは $-\sum\lambda\log_2\lambda$（ビット。$0\log0=0$ と約束）。$\sum\lvert\psi\rvert^2\ne1$ の状態は、そう言ってから割る

use super::entropy::{conj, exact_bits, exact_values, number, numeric_bits, numeric_values};
use super::{number_text, short};
use crate::exact::matrix::{is_zero, EMat};
use crate::exact::term::{add, mul, pow, sub, Term};
use crate::scene::{Act, Action, Layer, Role, Scene};
use crate::views::walsh::draw::{bar, mark, place_at};
use crate::views::{Row, Shaped};

/// 2 つの部分に分けた結果
#[derive(Debug, Clone)]
pub struct Split {
    /// $\sum\lvert\psi\rvert^2$（1 なら規格化されている）
    pub norm: Term,
    /// 規格化した状態の、部分 A の密度行列（行優先）と大きさ
    pub rho: Vec<Term>,
    pub size: usize,
    /// ρ_A の固有値（大きい順）。式で書けなければ None
    pub values: Option<Vec<Term>>,
    /// 同じ固有値の小数
    pub numbers: Vec<f64>,
    /// エントロピー（ビット）
    pub bits: Option<Term>,
    pub bits_value: f64,
}

/// 形 `shape`（行優先の成分 `a`）を、1 始まりの軸 `left` を行に、残りを列にした行列に
fn matricized(shape: &[usize], a: &[Term], left: &[usize]) -> Result<EMat, String> {
    let n = shape.len();
    if n < 2 || shape.iter().product::<usize>() != a.len() {
        return Err("状態は、番号が 2 つ以上のテンソルにしてください（ψ_{ij}・e_1 ⊗ e_1 の和）".into());
    }
    if left.is_empty() || left.len() >= n || left.iter().enumerate().any(|(k, v)| *v == 0 || *v > n || left[..k].contains(v)) {
        return Err(format!("分ける部分の番号は、1 から {n} までの一部にしてください（全部と空は除く）"));
    }
    let right: Vec<usize> = (1..=n).filter(|k| !left.contains(k)).collect();
    let count = |axes: &[usize]| axes.iter().map(|k| shape[k - 1]).product::<usize>();
    let (rows, cols) = (count(left), count(&right));
    let mut out = vec![Term::zero(); a.len()];
    for (at, v) in a.iter().enumerate() {
        // 行優先の番号を、軸ごとの番号に
        let mut index = vec![0; n];
        let mut rest = at;
        for k in (0..n).rev() {
            index[k] = rest % shape[k];
            rest /= shape[k];
        }
        let place = |axes: &[usize]| axes.iter().fold(0, |m, k| m * shape[k - 1] + index[k - 1]);
        out[place(left) * cols + place(&right)] = v.clone();
    }
    Ok(EMat { rows, cols, a: out })
}

/// 状態（形と、行優先に並べた成分）を、1 始まりの軸 `left` と残りに分ける
pub fn split(shape: &[usize], a: &[Term], left: &[usize]) -> Result<Split, String> {
    let m = matricized(shape, a, left)?;
    let tidy = |t: Term| crate::exact::commands::expand(&t);
    let inner = |i: usize, j: usize| tidy(add((0..m.cols).map(|k| mul(vec![m.at(i, k).clone(), conj(m.at(j, k))])).collect()));
    let raw: Vec<Term> = (0..m.rows * m.rows).map(|k| inner(k / m.rows, k % m.rows)).collect();
    let norm = tidy(add((0..m.rows).map(|i| raw[i * m.rows + i].clone()).collect()));
    if is_zero(&norm) {
        return Err("成分がすべて 0 なので、状態ではありません".into());
    }
    let back = pow(norm.clone(), Term::int(-1));
    let rho: Vec<Term> = raw.into_iter().map(|t| tidy(mul(vec![back.clone(), t]))).collect();
    let whole = EMat { rows: m.rows, cols: m.rows, a: rho };
    let floats = whole.a.iter().map(number).collect::<Option<Vec<_>>>().ok_or("状態の成分は、数とスライダーだけで書いてください")?;
    let values = exact_values(&whole);
    let numbers = match &values {
        Some(v) => v.iter().map(|t| number(t).map_or(f64::NAN, |v| v.0)).collect(),
        None => numeric_values(whole.rows, &floats).ok_or("固有値を計算できませんでした")?.into_iter().map(|v| if v.abs() < 1e-12 { 0.0 } else { v }).collect::<Vec<f64>>(),
    };
    let bits = values.as_ref().and_then(|v| exact_bits(v));
    Ok(Split { norm, rho: whole.a, size: whole.rows, bits_value: bits.as_ref().and_then(number).map_or_else(|| numeric_bits(&numbers), |v| v.0), values, numbers, bits })
}

impl Split {
    fn value(&self, k: usize, exact: bool) -> String {
        match &self.values {
            Some(v) if exact => number_text(&v[k]),
            _ => short(self.numbers[k]),
        }
    }

    fn coefficient(&self, k: usize, exact: bool) -> String {
        match &self.values {
            Some(v) if exact => number_text(&pow(v[k].clone(), Term::rat(1, 2))),
            _ => short(self.numbers[k].max(0.0).sqrt()),
        }
    }

    fn bits_text(&self, exact: bool) -> String {
        match &self.bits {
            Some(t) if exact => number_text(t),
            _ => short(self.bits_value),
        }
    }

    /// 0 でない固有値の数（階数）。小数では、決められるものだけ
    fn rank(&self) -> usize {
        self.numbers.iter().filter(|v| **v > 1e-12).count()
    }
}

/// 軸の集まりの文「1」「12」
fn axes(list: &[usize]) -> String {
    list.iter().map(usize::to_string).collect::<Vec<_>>().join(if list.iter().any(|k| *k > 9) { "," } else { "" })
}

/// 分ける部分 `{1,2}`・`1` の番号
fn chosen(text: &str) -> Option<Vec<usize>> {
    let inner = text.trim().trim_start_matches(['⦃', '(', '[', '{']).trim_end_matches(['⦄', ')', ']', '}']);
    inner.split(',').map(|t| t.trim().parse().ok()).collect()
}

pub fn row(row: &Row) -> Result<Shaped, String> {
    let args = row.args();
    let (a, part) = match args.as_slice() {
        [a] => (a, None),
        [a, p] => (a, Some(p)),
        _ => return Err("schmidt(ψ) か schmidt(ψ, {1, 2})（1 つ目の部分に入れる番号）の形で書いてください".into()),
    };
    let state = super::components::read(row, &a.text)?;
    let n = state.shape.len();
    let left = match part {
        None => vec![1],
        Some(p) => chosen(&p.text).ok_or("分ける部分は、{1, 2} のように番号を並べてください")?,
    };
    let main = split(&state.shape, &state.terms, &left)?;
    let exact = !state.slides;
    let rest: Vec<usize> = (1..=n).filter(|k| !left.contains(k)).collect();
    let name = format!("{} ∣ {}", axes(&left), axes(&rest));
    let mut s = Scene::new(format!("{name} に分けた状態（棒は ρ の固有値 λ）"));
    let one = is_zero(&sub(main.norm.clone(), Term::one()));
    let norm = if exact { number_text(&main.norm) } else { short(number(&main.norm).map_or(f64::NAN, |v| v.0)) };
    s.note(if one { "規格化されています（Σ|ψ|² = 1）".into() } else { format!("規格化されていません（Σ|ψ|² = {norm}）。長さ √(Σ|ψ|²) で割った状態で計算しました") });
    let count = main.numbers.len();
    let listed = |f: &dyn Fn(usize) -> String| (0..count.min(8)).map(f).collect::<Vec<_>>().join(", ") + if count > 8 { ", …" } else { "" };
    s.note(format!("シュミットの係数（ψ を行列とみた特異値）: {}", listed(&|k| main.coefficient(k, exact))));
    s.note(format!("ρ の固有値（係数の 2 乗）: {}", listed(&|k| main.value(k, exact))));
    s.note(format!("エントロピー −Σ λ log₂ λ = {} ビット{}", main.bits_text(exact), if main.rank() == 1 { "（2 つの部分の積 φ ⊗ χ に書ける）" } else { "（積には書けない）" }));
    // 番号が 3 つ以上なら、1 つずつ分けたときも
    if n > 2 {
        let each = (1..=n).map(|k| split(&state.shape, &state.terms, &[k]).map(|p| format!("{k}: {}", p.bits_text(exact)))).collect::<Result<Vec<_>, _>>()?;
        s.note(format!("番号を 1 つだけ分けたときのエントロピー（ビット） {}", each.join("、")));
    }
    if row.draw {
        draw(row, &mut s, &main, exact);
    }
    Ok(Shaped::Scene(s))
}

/// 棒の間隔
const STEP: f64 = 0.8;

fn draw(row: &Row, s: &mut Scene, p: &Split, exact: bool) {
    let n = p.numbers.len();
    let right = STEP * n as f64;
    let place = |k: usize| STEP * (k as f64 + 0.5);
    s.line(Layer::new(Role::Aux, &[place_at(row, 0.0, 0.0), place_at(row, right, 0.0)]));
    s.line(Layer::new(Role::Faint, &[place_at(row, 0.0, 1.0), place_at(row, right, 1.0)]));
    let bars: Vec<_> = p.numbers.iter().enumerate().flat_map(|(k, v)| bar(row, place(k), 0.3, 0.0, *v)).collect();
    s.fill(Layer {
        pieces: (0..n as u32).map(|k| 6 * k).collect(),
        tags: (0..n).map(|k| format!("{} 番目の固有値 {}（係数 {}）", k + 1, p.value(k, exact), p.coefficient(k, exact))).collect(),
        ..Layer::new(Role::Main, &bars)
    });
    if n <= 8 {
        for k in 0..n {
            mark(row, s, place_at(row, place(k), p.numbers[k]), true, p.value(k, exact));
        }
    }
    let half = 0.75 * right.max(1.4);
    s.actions.push(Action { label: "図に合わせて拡大".into(), what: Act::Zoom(if row.flat { [0.5 * right, 0.45, 0.0, half] } else { [0.5 * right, 0.0, 0.45, half] }) });
}
