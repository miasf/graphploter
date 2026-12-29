//! 注意の重みの図 `attention(Q,K,V)`・`attention(Q,K,V,i)`: i 番目の出力 $\sum_jW_{ij}V_j$（$W=\operatorname{softmax}(QK^{\mathsf T}/\sqrt d)$）への、
//! $j$ ごとの寄与の棒。値は、定義の和で書いた行・`softmax` の行と同じ

use super::{number_text, short, Read};
use crate::exact::term::{add, mul, pow, Term};
use crate::scene::{Act, Action, Layer, Role, Scene};
use crate::views::walsh::draw::{bar, mark, place_at};
use crate::views::{Row, Shaped};

/// 重みと出力（行優先）
#[derive(Debug, Clone)]
pub struct Attention {
    /// $W$: (Q の行の数) × (K の行の数)
    pub weights: Vec<Term>,
    /// $WV$: (Q の行の数) × (V の列の数)
    pub output: Vec<Term>,
}

/// $W=\operatorname{softmax}(QK^{\mathsf T}/\sqrt d)$ と $WV$。形はどれも (行, 列)、d は K の列の数
pub fn attention(q: ([usize; 2], &[Term]), k: ([usize; 2], &[Term]), v: ([usize; 2], &[Term])) -> Result<Attention, String> {
    if q.0[1] != k.0[1] {
        return Err(format!("Q と K の列の数（{} と {}）をそろえてください", q.0[1], k.0[1]));
    }
    if k.0[0] != v.0[0] {
        return Err(format!("K と V の行の数（{} と {}）をそろえてください", k.0[0], v.0[0]));
    }
    let d = q.0[1];
    let back = pow(Term::int(d as i64), Term::rat(-1, 2));
    let product = |a: &[Term], b: &dyn Fn(usize) -> Term| add(a.iter().enumerate().map(|(k, x)| mul(vec![x.clone(), b(k)])).collect());
    let mut weights = Vec::new();
    let mut output = Vec::new();
    for row in q.1.chunks(d) {
        let scores: Vec<Term> = k.1.chunks(d).map(|key| crate::exact::commands::expand(&mul(vec![back.clone(), product(row, &|i| key[i].clone())]))).collect();
        let w = super::weights::exact_row(&scores);
        output.extend((0..v.0[1]).map(|c| product(&w, &|j| v.1[j * v.0[1] + c].clone())));
        weights.extend(w);
    }
    Ok(Attention { weights, output })
}

fn matrix(row: &Row, text: &str, name: &str) -> Result<Read, String> {
    let r = Read::of(row, text, name)?;
    if r.values.iter().any(|v| v.1 != 0.0) {
        return Err(format!("{name} の成分は、実数にしてください"));
    }
    Ok(r)
}

/// 小数の重み（1 行）。いちばん大きい点数を引いてから指数にするので、溢れない
fn numeric_row(scores: &[f64]) -> Vec<f64> {
    let most = scores.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let e: Vec<f64> = scores.iter().map(|s| (s - most).exp()).collect();
    let sum: f64 = e.iter().sum();
    e.into_iter().map(|v| v / sum).collect()
}

pub fn row(row: &Row) -> Result<Shaped, String> {
    let args = row.args();
    let (three, at) = match args.as_slice() {
        [q, k, v] => ([q, k, v], None),
        [q, k, v, i] => ([q, k, v], Some(i)),
        _ => return Err("注意の重みは attention(Q, K, V) か attention(Q, K, V, i)（i 番目の出力）の形で書いてください".into()),
    };
    let [q, k, v] = [matrix(row, &three[0].text, "Q")?, matrix(row, &three[1].text, "K")?, matrix(row, &three[2].text, "V")?];
    // 1 つのベクトルの V は、1 列の行列
    let shape = |r: &Read| [r.rows, r.cols];
    let i = match at {
        None => 1,
        Some(i) => {
            let n = row.number(&i.text, "出力の番号")?;
            if n.fract() != 0.0 || n < 1.0 || n > q.rows as f64 {
                return Err(format!("出力の番号は、1 から {} までの整数にしてください", q.rows));
            }
            n as usize
        }
    };
    if q.cols != k.cols || k.rows != v.rows {
        attention((shape(&q), &[]), (shape(&k), &[]), (shape(&v), &[]))?;
    }
    let exact = match (&q.terms, &k.terms, &v.terms) {
        (Some(a), Some(b), Some(c)) => Some(attention((shape(&q), a), (shape(&k), b), (shape(&v), c))?),
        _ => None,
    };
    let d = q.cols;
    let real = |r: &Read, a: usize, b: usize| r.values[a * r.cols + b].0;
    let scores: Vec<f64> = (0..k.rows).map(|j| (0..d).map(|c| real(&q, i - 1, c) * real(&k, j, c)).sum::<f64>() / (d as f64).sqrt()).collect();
    let w = numeric_row(&scores);
    let (n, m) = (k.rows, v.cols);
    let total: Vec<f64> = (0..m).map(|c| (0..n).map(|j| w[j] * real(&v, j, c)).sum()).collect();
    let weight = |j: usize| exact.as_ref().map_or_else(|| short(w[j]), |a| number_text(&a.weights[(i - 1) * n + j]));
    let value = |c: usize| exact.as_ref().map_or_else(|| short(total[c]), |a| number_text(&a.output[(i - 1) * m + c]));

    let mut s = Scene::new(format!("{i} 番目の出力への寄与（棒は W_{{{i}j}}V_{{j}}）"));
    let list = |n: usize, f: &dyn Fn(usize) -> String| (0..n.min(8)).map(f).collect::<Vec<_>>().join(", ") + if n > 8 { ", …" } else { "" };
    s.note(format!("W = softmax(QKᵀ/√d)、d = K の列の数 = {d}。行ごとに足すと 1"));
    s.note(format!("{i} 行目の重み: {}", list(n, &weight)));
    s.note(format!("出力 Σ_{{j}} W_{{{i}j}}V_{{j}} = ({})", list(m, &value)));
    if row.draw {
        draw(row, &mut s, &w, &total, &|j, c| real(&v, j, c), &weight);
    }
    Ok(Shaped::Scene(s))
}

fn draw(row: &Row, s: &mut Scene, w: &[f64], total: &[f64], v: &dyn Fn(usize, usize) -> f64, weight: &dyn Fn(usize) -> String) {
    let (n, m) = (w.len(), total.len());
    // 成分ごとに、寄与の棒 n 本と、和の棒
    let wide = 0.4;
    let group = wide * (n as f64 + 2.0);
    let right = group * m as f64;
    s.line(Layer::new(Role::Aux, &[place_at(row, 0.0, 0.0), place_at(row, right, 0.0)]));
    let x = |j: usize, c: usize| group * c as f64 + wide * (j as f64 + 0.75);
    let mut reach = 0.0f64;
    let mut low = 0.0f64;
    for j in 0..n {
        let bars: Vec<_> = (0..m).flat_map(|c| bar(row, x(j, c), 0.42 * wide, 0.0, w[j] * v(j, c))).collect();
        (0..m).for_each(|c| {
            reach = reach.max(w[j] * v(j, c));
            low = low.min(w[j] * v(j, c));
        });
        s.fill(Layer {
            name: format!("j = {}（重み {}）", j + 1, weight(j)),
            tone: (j % 6) as u8 + 1,
            pieces: (0..m as u32).map(|c| 6 * c).collect(),
            tags: (0..m).map(|c| format!("j = {}: {} × {} = {}", j + 1, short(w[j]), short(v(j, c)), short(w[j] * v(j, c)))).collect(),
            ..Layer::new(Role::Main, &bars)
        });
    }
    let sums: Vec<_> = (0..m).flat_map(|c| bar(row, x(n, c), 0.42 * wide, 0.0, total[c])).collect();
    s.fill(Layer { name: "和（出力）".into(), pieces: (0..m as u32).map(|c| 6 * c).collect(), tags: (0..m).map(|c| format!("{} 番目の成分の和 {}", c + 1, short(total[c]))).collect(), ..Layer::new(Role::Result, &sums) });
    for (c, t) in total.iter().enumerate() {
        reach = reach.max(*t);
        low = low.min(*t);
        if m <= 8 {
            mark(row, s, place_at(row, x(n, c), *t), *t >= 0.0, short(*t));
        }
    }
    let (middle, half) = (0.5 * (reach + low), 0.6 * right.max(1.3 * (reach - low)).max(1.0));
    s.actions.push(Action { label: "図に合わせて拡大".into(), what: Act::Zoom(if row.flat { [0.5 * right, middle, 0.0, half] } else { [0.5 * right, 0.0, middle, half] }) });
}
