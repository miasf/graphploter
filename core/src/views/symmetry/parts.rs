//! テンソルを、番号の入れ替えと跡で分ける。
//!
//! 番号 2 つ: $T=\frac{\operatorname{tr}T}nI+\frac{T-T^\top}2+\left(\frac{T+T^\top}2-\frac{\operatorname{tr}T}nI\right)$。
//! 番号 3 つ: 全対称 $S_{ijk}$（6 通りの並べ替えの平均）・全交代 $A_{ijk}$（符号つきの平均）と、**どちらでもない残り** $T-S-A$

use super::{exact, tidy, Answer, Board};
use crate::eval::Params;
use crate::exact::latex::{to_latex, Style};
use crate::exact::matrix::EMat;
use crate::exact::term::{add, mul, neg, sub, Term};
use crate::exact::vanish;
use crate::textbook::{entries, index_rows};

fn half(t: Term) -> Term {
    tidy(mul(vec![Term::rat(1, 2), t]))
}

fn squares(v: &[Term]) -> Option<Term> {
    // 複素数の成分は、絶対値の 2 乗。文字の入った複素数は言わない
    let one = |t: &Term| {
        if !crate::exact::term::has_i(t) {
            return Some(mul(vec![t.clone(), t.clone()]));
        }
        crate::exact::term::re_im(t).map(|(a, b)| add(vec![mul(vec![a.clone(), a]), mul(vec![b.clone(), b])]))
    };
    v.iter().map(one).collect::<Option<Vec<_>>>().map(|v| tidy(add(v)))
}

/// 数はそのまま、文字の入った式はスライダーの今の値で（小数。式のままでは長くなる）
fn text(t: &Term, params: &Params) -> String {
    if t.is_number() {
        return crate::textbook::hypercomplex::coefficient(t);
    }
    super::now(t, params).map_or_else(|| crate::textbook::hypercomplex::coefficient(t), |v| crate::limit::number_text((v * 1e4).round() / 1e4 + 0.0))
}

/// 部分ごとの大きさ（成分の 2 乗の和）の注
fn sizes(whole: &[Term], list: &[(&str, &[Term])], params: &Params) -> Option<String> {
    let parts: Vec<String> = list.iter().map(|(n, v)| squares(v).map(|s| format!("{n} {}", text(&s, params)))).collect::<Option<_>>()?;
    let moving = if whole.iter().all(Term::is_number) { "" } else { "スライダーの今の値で、" };
    Some(format!("成分の 2 乗の和は、部分ごとの和になる: {moving}全体 {} = {}", text(&squares(whole)?, params), parts.join(" + ")))
}

pub(super) fn answer(name: &str, params: &Params) -> Result<Answer, String> {
    if let Some(r) = family(name) {
        return three(name, &r, params);
    }
    let t = exact(name, params)?;
    let Term::Matrix(rows, cols, _) = t else { return Err("parts(T) には、正方行列か、番号 3 つの T_{ijk}=… で決めた名前を書いてください".into()) };
    if rows != cols {
        return Err(format!("跡と転置で分けるのは、正方行列です（{rows}×{cols} です）"));
    }
    let Some(m) = EMat::of_term(&t) else { return Err("行列を読めません".into()) };
    let n = rows;
    let trace = tidy(add((0..n).map(|i| m.at(i, i).clone()).collect()));
    let mean = tidy(mul(vec![Term::rat(1, n as u64), trace]));
    let each = |f: &dyn Fn(usize, usize) -> Term| -> Vec<Term> { (0..n * n).map(|p| f(p / n, p % n)).collect() };
    let scalar = each(&|i, j| if i == j { mean.clone() } else { Term::zero() });
    let skew = each(&|i, j| half(sub(m.at(i, j).clone(), m.at(j, i).clone())));
    let rest = each(&|i, j| tidy(sub(half(add(vec![m.at(i, j).clone(), m.at(j, i).clone()])), scalar[i * n + j].clone())));
    let (a, s) = (n * (n - 1) / 2, n * (n + 1) / 2 - 1);
    let zero = |v: &[Term]| v.iter().all(vanish::vanishes);
    let mut out = Answer {
        kind: format!("跡・交代・跡の無い対称への分け方（{n} 次元: {} = 1 + {a} + {s}）", n * n),
        ..Default::default()
    };
    let shown = |v: &[Term]| to_latex(&Term::Matrix(n, n, v.to_vec()), &Style { decimal: false, input: false });
    out.latex = Some(format!("{}+{}+{}", shown(&scalar), shown(&skew), shown(&rest)));
    let gone: Vec<&str> = [("跡の部分", &scalar), ("交代の部分", &skew), ("跡の無い対称の部分", &rest)].iter().filter(|x| zero(x.1)).map(|x| x.0).collect();
    out.notes.push(if gone.is_empty() { "3 つの部分は、どれも 0 でない".into() } else { format!("0 になる部分: {}", gone.join("・")) });
    out.notes.extend(sizes(&m.a, &[("跡", &scalar), ("交代", &skew), ("跡の無い対称", &rest)], params));
    out.notes.push("座標を回しても（T を QTQᵀ に。Q は直交行列）、跡は変わらず、転置と回転は順を入れ替えられるので、3 つの部分はそれぞれの中だけで変わり、混ざらない".into());
    if n == 3 {
        out.notes.push(format!("交代の部分は、ベクトル ω = ({}, {}, {}) を左から外積する写像 x ↦ ω × x と同じ", text(&skew[7], params), text(&skew[2], params), text(&skew[3], params)));
    }
    for (k, (title, v)) in [("T", &m.a), ("= 跡", &scalar), ("+ 交代", &skew), ("+ 跡の無い対称", &rest)].into_iter().enumerate() {
        out.boards.push(Board { title: title.into(), rows: n, cols: n, cells: v.iter().cloned().map(Some).collect(), at: (k * (n + 1), 0) });
    }
    Ok(out)
}

/// 番号 3 つの族の行
fn family(name: &str) -> Option<index_rows::Row> {
    let name = crate::views::unwritten(name);
    let defs = crate::expand::current_defs();
    let found = defs.views.lines().into_iter().filter_map(index_rows::Row::parse).find(|r| r.name == name && r.letters.len() == 3 && r.params.is_empty() && !r.staged);
    found
}

const ORDERS: [([usize; 3], bool); 6] = [([0, 1, 2], false), ([1, 2, 0], false), ([2, 0, 1], false), ([1, 0, 2], true), ([0, 2, 1], true), ([2, 1, 0], true)];

fn three(name: &str, r: &index_rows::Row, params: &Params) -> Result<Answer, String> {
    crate::expand::note_used(&r.name);
    let whole = |t: &str| exact(t, params).ok().and_then(|t| vanish::at_sliders(&t, params)).and_then(|t| t.as_rat().and_then(crate::exact::num::as_int)).and_then(|n| i64::try_from(&n).ok());
    let mut n = None;
    for v in &r.letters {
        let range = r.conditions.iter().filter_map(|c| entries::condition(c)).find(|c| c.0 == *v).and_then(|c| Some((whole(&c.1 .0)?, whole(&c.1 .1)?)));
        let Some((1, m)) = range else { return Err(format!("番号 {v} の範囲を、1 ≤ {v} ≤ 3 のように書いてください")) };
        if *n.get_or_insert(m) != m || m < 1 {
            return Err("番号を入れ替えて分けるのは、3 本の軸の大きさが同じときです".into());
        }
    }
    let n = n.unwrap_or(0) as usize;
    let job = crate::timing::job();
    let mut cells = Vec::with_capacity(n * n * n);
    for p in 0..n * n * n {
        if job.out_of_time() {
            return Err("時間の中で成分を計算し終わりませんでした".into());
        }
        let at = [p / n / n + 1, p / n % n + 1, p % n + 1];
        let text = format!("{}_({},{},{})", crate::views::written(&r.name), at[0], at[1], at[2]);
        cells.push(tidy(exact(&text, params)?));
    }
    let at = |i: [usize; 3]| &cells[(i[0] * n + i[1]) * n + i[2]];
    let place = |p: usize| [p / n / n, p / n % n, p % n];
    let mean = |signed: bool| -> Vec<Term> {
        (0..n * n * n)
            .map(|p| {
                let i = place(p);
                let list = ORDERS.iter().map(|(o, odd)| {
                    let t = at([i[o[0]], i[o[1]], i[o[2]]]).clone();
                    if signed && *odd { neg(t) } else { t }
                });
                tidy(mul(vec![Term::rat(1, 6), add(list.collect())]))
            })
            .collect()
    };
    let (sym, alt) = (mean(false), mean(true));
    let rest: Vec<Term> = (0..n * n * n).map(|p| tidy(sub(cells[p].clone(), add(vec![sym[p].clone(), alt[p].clone()])))).collect();
    let (s, a) = (n * (n + 1) * (n + 2) / 6, if n < 3 { 0 } else { n * (n - 1) * (n - 2) / 6 });
    let shown = crate::expand::screen_name(&r.name);
    let none = rest.iter().all(vanish::vanishes);
    let mut out = Answer {
        kind: format!("{shown} の、全対称・全交代・残りへの分け方（次元 {n}: {} = {s} + {a} + {}）", n * n * n, n * n * n - s - a),
        ..Default::default()
    };
    out.notes.push(if none { format!("この {shown} では残りが 0: 全対称と全交代の和になっている") } else { format!("この {shown} には、全対称でも全交代でもない残りがある（番号が 2 つなら、残りはいつも 0）") });
    out.notes.extend(sizes(&cells, &[("全対称", &sym), ("全交代", &alt), ("残り", &rest)], params));
    out.notes.push("番号の入れ替えと、座標の回転は順を入れ替えられるので、回しても 3 つの部分は混ざらない".into());
    let _ = name;
    if n <= 8 {
        for (j, (title, v)) in [(shown.as_str(), &cells), ("= 全対称", &sym), ("+ 全交代", &alt), ("+ 残り", &rest)].into_iter().enumerate() {
            for k in 0..n {
                let slice = (0..n * n).map(|p| Some(v[(p / n * n + p % n) * n + k].clone())).collect();
                let title = if k == 0 { format!("{title}（k = 1）") } else { format!("k = {}", k + 1) };
                out.boards.push(Board { title, rows: n, cols: n, cells: slice, at: (k * (n + 1), j * (n + 1)) });
            }
        }
        out.notes.push(format!("図は、最後の番号 k の断面を左から並べたもの（行が i、列が j）。上から {shown}・全対称・全交代・残り"));
    } else {
        out.notes.push("図は、次元 8 までのときに描きます".into());
    }
    Ok(out)
}
