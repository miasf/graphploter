//! 対称行列の関数を $I,S,\dots,S^{n-1}$ で書く: $F(S)=a_0I+a_1S+\cdots+a_{n-1}S^{n-1}$。
//!
//! - 係数は、固有多項式で割った余り（ケーリー・ハミルトン）。多項式でない F は、固有値での値（重なる固有値では微分も）を通る多項式で、
//!   F が多項式なら同じもの。微分が決まらないときは、違う固有値だけを通る次数の低い多項式にする
//! - 固有値が重なると係数は 1 つに決まらない（最小多項式の倍を足しても同じ）。F(S) は決まる
//! - $S$ の向きを選ぶ関数（$E_{11}S$ など）は、この形に書けないので断る
//! - 図: 主軸ごとに、項 $a_k\lambda^k$ を 1 つずつ足した道と、選んだ行列の矢印・単位円の像

use super::{above, below, grid, image, line, padded, plain, single, sized, square, Choice, Made, Row, Show};
use crate::expand::linalg::Mat;
use crate::expand::Expander;
use crate::parser::Expr;
use crate::scene::{Act, Action, Arrow, Follow, Knob, MiniSeries, Role, Scene, Series, BREAK, P3};
use fieldnum::expansion::{characteristic, confluent, identity, size, symmetric_eigen, through_points, times};

/// 同じとみなす固有値の差（大きさに対して）
const SAME: f64 = 1e-9;

/// 式に出てくる行列（名前か、書いた行列）が 1 つだけなら、それ
fn only_matrix(e: &Expr, row: &Row) -> Option<Expr> {
    let found = std::cell::RefCell::new(Vec::<Expr>::new());
    e.rewrite(&|x| {
        let own = match x {
            Expr::Matrix { .. } => true,
            Expr::Var(n) => !row.params.contains_key(n) && crate::expand::is_defined(n) && square(x, row).is_some(),
            _ => false,
        };
        if own && !found.borrow().contains(x) {
            found.borrow_mut().push(x.clone());
        }
        own.then(|| x.clone())
    });
    let mut all = found.into_inner();
    (all.len() == 1).then(|| all.remove(0))
}

/// 行列の所に数の文字 x を入れた式（値が固有値での F と合うかは、呼ぶ側が確かめる）
fn in_number(e: &Expr, s: &Expr, traces: &[(&str, f64)], row: &Row) -> Option<Expr> {
    let put = e.rewrite(&|x| match x {
        Expr::Op { op, args } if args.as_slice() == std::slice::from_ref(s) => traces.iter().find(|t| t.0 == op).map(|t| Expr::Num(t.1)),
        x if x == s => Some(Expr::Var("x".into())),
        Expr::Var(n) if n == "I" && !row.params.contains_key(n) && !crate::expand::is_defined(n) => Some(Expr::Num(1.0)),
        _ => None,
    });
    let defs = crate::expand::current_defs();
    let v = crate::expand::isolated(|| Expander::new(&defs, row.params).scalar(&put)).ok()?;
    Mat::of(&v).is_none().then_some(v)
}

fn number_at(e: &Expr, x: f64, row: &Row) -> Option<f64> {
    let p = row.compile(e, &["x"]).ok()?;
    let mut out = [0.0];
    p.eval_batch_real(&[&[x]], &mut out);
    out[0].is_finite().then_some(out[0])
}

/// 展開したもの
struct Split {
    n: usize,
    a: Vec<f64>,
    f: Vec<f64>,
    lambda: Vec<f64>,
    axes: Vec<Vec<f64>>,
    coefs: Vec<f64>,
    chi: Vec<f64>,
    /// 固有多項式の余りか（偽なら、違う固有値だけを通る多項式）
    whole: bool,
}

impl Split {
    fn repeated(&self) -> bool {
        self.lambda.windows(2).any(|w| w[0] == w[1])
    }

    /// 主軸 i の、k 番目の項まで足した値
    fn reached(&self, i: usize, k: usize) -> f64 {
        (0..=k).map(|j| self.coefs[j] * self.lambda[i].powi(j as i32)).sum()
    }

    /// 最小多項式の文 $(S-I)(S-4I)$
    fn minimal(&self) -> String {
        let mut xs = self.lambda.clone();
        xs.dedup();
        xs.iter().map(|x| if *x < 0.0 { format!("(S + {}I)", plain(-x)) } else { format!("(S − {}I)", plain(*x)) }).collect()
    }
}

pub(super) fn made(row: &Row) -> Result<Option<Made>, String> {
    let Some(e) = single(row) else { return Ok(None) };
    let Some(s) = only_matrix(&e, row).filter(|s| *s != e) else { return Ok(None) };
    let open = crate::views::matrix_rows::opened(&e, row.params).unwrap_or_else(|| e.clone());
    let (Some((n, own)), Some((m, value))) = (square(&s, row), square(&open, row)) else { return Ok(None) };
    let (Some(a), Some(f)) = (crate::expand::numbers(&own, row.params), crate::expand::numbers(&value, row.params)) else { return Ok(None) };
    if n != m {
        return Ok(None);
    }
    if (0..n * n).any(|k| (a[k] - a[k % n * n + k / n]).abs() > 1e-12 * size(&a)) {
        return Err("I, S, S² で書く展開は、対称行列 S（Sᵀ = S）の関数で使えます".into());
    }
    let (mut lambda, axes) = symmetric_eigen(n, &a);
    let near = SAME * size(&a).max(f64::MIN_POSITIVE);
    for k in 1..n {
        if (lambda[k] - lambda[k - 1]).abs() <= near {
            lambda[k] = lambda[k - 1];
        }
    }
    let big = size(&f).max(1e-300);
    // 主軸で見て対角で、同じ固有値には同じ値か
    let turned: Vec<f64> = (0..n * n).map(|k| image(n, &f, &axes[k % n]).iter().zip(&axes[k / n]).map(|(x, y)| x * y).sum()).collect();
    let values: Vec<f64> = (0..n).map(|k| turned[k * n + k]).collect();
    let bent = (0..n * n).any(|k| k / n != k % n && turned[k].abs() > 1e-9 * big);
    if bent || (1..n).any(|k| lambda[k] == lambda[k - 1] && (values[k] - values[k - 1]).abs() > 1e-9 * big) {
        return Err("この関数は a₀I + a₁S + a₂S² の形に書けません（S の主軸と違う向きを選んでいます。直交するどの Q でも F(QSQᵀ) = QF(S)Qᵀ になる関数だけが、この形になります）".into());
    }
    let chi = characteristic(n, &a);
    let trace: f64 = (0..n).map(|k| a[k * n + k]).sum();
    let det = if n % 2 == 0 { chi[0] } else { -chi[0] };
    let mut slopes: Vec<Expr> = in_number(&e, &s, &[("tr", trace), ("det", det)], row).into_iter().collect();
    let fits = slopes.first().is_some_and(|g| (0..n).all(|k| number_at(g, lambda[k], row).is_some_and(|v| (v - values[k]).abs() <= 1e-8 * big)));
    let at = |x: f64| lambda.iter().position(|l| *l == x).map(|k| values[k]);
    let mut coefs = None;
    if fits {
        while slopes.len() < n {
            match crate::diff::diff(&slopes[slopes.len() - 1], "x") {
                Ok(d) => slopes.push(d),
                Err(_) => break,
            }
        }
        coefs = confluent(&lambda, &|j, x| if j == 0 { at(x) } else { number_at(slopes.get(j)?, x, row) });
    }
    let whole = coefs.is_some();
    let coefs = coefs.unwrap_or_else(|| {
        let mut xs = lambda.clone();
        xs.dedup();
        let ys: Vec<f64> = xs.iter().map(|x| at(*x).unwrap_or(f64::NAN)).collect();
        let mut c = through_points(&xs, &ys);
        c.resize(n, 0.0);
        c
    });
    crate::expand::note_names(&own);
    Ok(Some(Made { scene: scene(row, &Split { n, a, f, lambda, axes, coefs, chi, whole }), name: None }))
}

fn power(k: usize) -> String {
    match k {
        0 => "I".into(),
        1 => "S".into(),
        k => format!("S{}", above(k)),
    }
}

fn scene(row: &Row, m: &Split) -> Scene {
    let n = m.n;
    let choice = Choice::of(row, 0, n - 1, n - 1);
    let mut powers = vec![identity::<f64>(n)];
    for k in 1..n {
        powers.push(times(n, &powers[k - 1], &m.a));
    }
    let term = |k: usize| -> Vec<f64> { powers[k].iter().map(|x| x * m.coefs[k]).collect() };
    let sum = |k: usize| -> Vec<f64> { (0..=k).fold(vec![0.0; n * n], |s, j| s.iter().zip(term(j)).map(|(x, y)| x + y).collect()) };
    let shape = (0..n).map(|k| format!("a{}{}", below(k), power(k))).collect::<Vec<_>>().join(" + ");
    let (picked, words) = match choice.show {
        Show::Whole => (m.f.clone(), "元の式 F(S)".to_string()),
        Show::Term => (term(choice.k), format!("項 a{}{}", below(choice.k), power(choice.k))),
        Show::Sum => (sum(choice.k), format!("{} の項まで足した所", power(choice.k))),
        Show::Rest => (super::minus(&m.f, &sum(choice.k)), format!("F(S) と、{} の項まで足した所の差", power(choice.k))),
    };
    let mut s = Scene::new(format!("対称行列の関数 F(S) = {shape}"));
    s.knobs = (0..n).map(|k| Knob { key: "exterm", name: format!("a{}{}", below(k), power(k)), value: k as f64, slider: None }).collect();
    s.note(format!("{words} ≈ {}", grid(n, &picked)));
    s.note(format!("係数 ({}) ≈ ({})", (0..n).map(|k| format!("a{}", below(k))).collect::<Vec<_>>().join(", "), m.coefs.iter().map(|c| padded(*c)).collect::<Vec<_>>().join(", ")));
    let lower: Vec<String> = (0..n).rev().map(|k| format!("{}{}", plain(-m.chi[k]), power(k))).collect();
    s.note(format!("ケーリー・ハミルトンの式 {} ≈ {} で、高いべきを下げられます", power(n), lower.join(" + ").replace("+ −", "− ")));
    s.note(if m.repeated() {
        let how = if m.whole { "固有多項式で割った余り" } else { "違う固有値を通る、次数の低い多項式" };
        format!("固有値が重なるので、係数は 1 通りに決まりません（{} = 0 の左辺の倍を足しても同じ行列）。F(S) は 1 つに決まります。ここの係数は、{how}です", m.minimal())
    } else {
        "固有値が全部違うので、係数は 1 通りに決まります".into()
    });
    s.note(format!("{n} つの項を全部足すと、F(S) とちょうど等しくなります（計算した差は {}）", sized(size(&super::minus(&m.f, &sum(n - 1))))));
    s.graphs.push(MiniSeries {
        title: "主軸ごとの、k 番目の項まで足した値".into(),
        xs: (0..n).map(|k| k as f64).collect(),
        series: (0..n).map(|i| Series { name: format!("λ{} ≈ {}", below(i + 1), plain(m.lambda[i])), ys: (0..n).map(|k| m.reached(i, k)).collect() }).collect(),
        log: [false, false],
        follow: Follow::At(choice.k as f64),
    });
    if n > 3 {
        s.note("図は 2 次・3 次の行列で描きます");
    } else if row.draw {
        picture(row, m, &picked, &mut s);
    }
    s
}

fn picture(row: &Row, m: &Split, picked: &[f64], s: &mut Scene) {
    let n = m.n;
    let far = std::cell::Cell::new(1.0f64);
    let put = |v: &[f64]| -> P3 {
        far.set(v.iter().fold(far.get(), |m, x| m.max(x.abs())));
        row.place(v)
    };
    let along = |i: usize, v: f64| -> Vec<f64> { m.axes[i].iter().map(|x| x * v).collect() };
    // 単位円の像
    let rings = |matrix: &[f64]| -> Vec<P3> {
        let mut out = Vec::new();
        for i in 0..n {
            for j in i + 1..n {
                for t in 0..=96 {
                    let (sin, cos) = (std::f64::consts::TAU * f64::from(t) / 96.0).sin_cos();
                    let p: Vec<f64> = m.axes[i].iter().zip(&m.axes[j]).map(|(x, y)| x * cos + y * sin).collect();
                    out.push(put(&image(n, matrix, &p)));
                }
                out.push(BREAK);
            }
        }
        out
    };
    line(s, Role::Faint, 0, "元の F(S) が写す単位円", &rings(&m.f));
    line(s, Role::Main, 0, "選んだ行列が写す単位円", &rings(picked));
    // 主軸ごとに、項を 1 つずつ足した道。重なって見えないように、1 項ごとに隣の軸の向きへ少しずらす
    let reach = (0..n * n).map(|k| m.reached(k / n, k % n).abs()).fold(1.0, f64::max);
    for k in 0..n {
        let mut way = Vec::new();
        for i in 0..n {
            let aside = along((i + 1) % n, reach * 0.035 * (k + 1) as f64);
            for v in [if k == 0 { 0.0 } else { m.reached(i, k - 1) }, m.reached(i, k)] {
                way.push(put(&along(i, v).iter().zip(&aside).map(|(x, y)| x + y).collect::<Vec<_>>()));
            }
            way.push(BREAK);
        }
        line(s, Role::Main, k as u8 + 1, &format!("主軸の上の a{}{}", below(k), power(k)), &way);
    }
    for i in 0..n {
        let v: f64 = image(n, picked, &m.axes[i]).iter().zip(&m.axes[i]).map(|(x, y)| x * y).sum();
        s.arrows.push(Arrow { role: Role::Main, tone: 0, from: put(&vec![0.0; n]), to: put(&along(i, v)), tag: format!("主軸 {}", i + 1) });
    }
    s.actions.push(Action { label: "図に合わせる".into(), what: Act::Zoom([0.0, 0.0, 0.0, far.get() * 1.15]) });
}
