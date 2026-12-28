//! 足してしまった番号 $k$ を、もう一度開いて見る: 行列の積 $C=AB$・$C_{ij}=\sum_kA_{ik}B_{kj}$・$\max_kP_kQ_{kj}$・$\min_k(c_k+d_{kj})$・
//! $\bigvee_k(R_{ik}\land S_{kj})$ と、$\sum$・$\prod$ のある行の、番号ごとの項。
//!
//! | ⚙ の鍵 | 中身 |
//! |---|---|
//! | `opensum` | 入り切り（切ってあれば何も見ない） |
//! | `opcell` | 見る成分。行 $i$・列 $j$ を 0 から数えた $i\cdot n+j$（図の成分・終点をたたくと入る） |
//! | `opk` | 止める $k$（0 から数えた番号。図の棒・中間の点をたたくと入る）。無ければ全部を足す |
//! | `opview` | `table`（表 2 枚を掛け算の形に並べる）・`paths`（始点 → 中間の点 → 終点の道）。無ければ、左が 1 行の表なら道、ほかは表 |
//! | `opway` | 足し方と掛け方（[`Way`]）。無ければ、式に書いたまま |
//! | `opn` | 終わりの無い和の、見せる項の数 |
//! | `opscale` | 棒の右の端の値。無ければ、項と途中までの和が全部入る値（2 つの行の棒を同じ目盛りで比べるときや、スライダーで動かすときに決める） |
//! | `opat0`・… | 式に残った変数 $x$ などの値（既定 1） |
//! | `opframe` | 図の置き場所（初めに開いたときの表示範囲から決めて、覚えておく） |
//!
//! - 読むのは、書き直した後の行の式（`textbook/contracted.rs`・`textbook/entries.rs` が、教科書の書き方をこの形にそろえてある）
//! - **見ている成分の項だけ**を計算する。表 2 枚（[`SMALL`] まで）と答えの全部（[`WHOLE`] まで）は、小さいときだけ
//! - 数だけの表からは、もとの $A,B$ を当てない（同じ答えになる $A,B$ はいくらでもある）
//! - 足し方と掛け方の計算は [`ways`]、絵は [`draw`]。テストは `core/tests/view_opened.rs`

mod draw;
pub(crate) mod values;
pub(crate) mod ways;

use super::{Row, Shaped};
use crate::expand::{Def, Expander, Val};
use crate::functions::Func;
use crate::groebner::Rat;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};
use crate::scene::{Knob, Scene};
use ways::{fold, Fold, Num, Way};

/// 表 2 枚の全部を計算する、成分の数の目安
const SMALL: usize = 4096;
/// 答えの表の全部を計算する、項の数の目安
const WHOLE: usize = 200_000;
/// 分数のまま計算する、項の数の目安（これより多ければ、式をまとめて小数で計算する）
const EXACT: usize = 2000;
/// 終わりの無い和の、初めに見せる項の数
const ENDLESS: usize = 12;

/// 2 つの値のつなぎ方（式に書いたもの）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Joint {
    Mul,
    Add,
    /// 小さい方（0 と 1 の表の「かつ」も）
    Min,
}

impl Joint {
    fn sign(self) -> &'static str {
        match self {
            Joint::Mul => "·",
            Joint::Add => "+",
            Joint::Min => ",",
        }
    }
    fn join(self, a: &Num, b: &Num) -> Num {
        match self {
            Joint::Mul => a.times(b),
            Joint::Add => a.plus(b),
            Joint::Min => if b.v < a.v { b.clone() } else { a.clone() },
        }
    }
}

/// 番号の動く所
#[derive(Debug, Clone, PartialEq)]
enum Span {
    /// 下の端と上の端の式
    Ends(Expr, Expr),
    /// 条件
    Where(Formula),
}

/// 番号でまとめる式 1 つ
#[derive(Debug, Clone, PartialEq)]
struct Reduction {
    fold: Fold,
    var: String,
    span: Span,
    body: Expr,
}

/// 値が「または・かつ」の印 `min(1,1,…)` の中の和・積
fn truth(e: &Expr) -> Option<Reduction> {
    let Expr::Call(Func::Min, a) = e else { return None };
    let [Expr::Num(one), Expr::Call(Func::Min, b)] = a.as_slice() else { return None };
    let [Expr::Num(two), inner] = b.as_slice() else { return None };
    let r = whole(inner).filter(|_| *one == 1.0 && *two == 1.0)?;
    let fold = match r.fold {
        Fold::Sum => Fold::Any,
        Fold::Prod => Fold::All,
        _ => return None,
    };
    Some(Reduction { fold, ..r })
}

/// 式の全体が、番号でまとめる式なら、その中身
fn whole(e: &Expr) -> Option<Reduction> {
    if let Some(r) = truth(e) {
        return Some(r);
    }
    match e {
        Expr::Binder { op, var, args, body } if matches!(op.as_str(), "sum" | "prod") || values::is_name(op) => {
            let [lo, hi] = args.as_slice() else { return None };
            let fold = match op.as_str() {
                "sum" => Fold::Sum,
                "prod" => Fold::Prod,
                values::MOST => Fold::Max,
                _ => Fold::Min,
            };
            Some(Reduction { fold, var: var.clone(), span: Span::Ends(lo.clone(), hi.clone()), body: (**body).clone() })
        }
        Expr::Op { op, args } => match (op.as_str(), args.as_slice()) {
            ("sumset" | "prodset", [Expr::Var(v), Expr::Cond(c), body]) if **c != Formula::True => {
                let fold = if op == "sumset" { Fold::Sum } else { Fold::Prod };
                Some(Reduction { fold, var: v.clone(), span: Span::Where((**c).clone()), body: body.clone() })
            }
            ("maxof" | "minof", [Expr::Cond(c)]) => {
                let Formula::Set(SetE::Builder { point, cond }) = &**c else { return None };
                let Formula::In(Expr::Var(v), set) = &**cond else { return None };
                let fold = if op == "maxof" { Fold::Max } else { Fold::Min };
                let span = match set {
                    SetE::Inter(a, b) => match (&**a, &**b) {
                        (SetE::Numbers('ℤ'), SetE::Interval { lo, hi, lo_open: false, hi_open: false }) => Span::Ends(lo.clone(), hi.clone()),
                        _ => Span::Where((**cond).clone()),
                    },
                    _ => Span::Where((**cond).clone()),
                };
                Some(Reduction { fold, var: v.clone(), span, body: point.clone() })
            }
            ("choicemax" | "choicemin", [Expr::Var(v), Expr::Cond(c), body]) => {
                let Formula::Set(set @ (SetE::Finite(_) | SetE::Named(_) | SetE::Empty)) = &**c else { return None };
                let fold = if op == "choicemax" { Fold::Max } else { Fold::Min };
                Some(Reduction { fold, var: v.clone(), span: Span::Where(Formula::In(Expr::Var(v.clone()), set.clone())), body: body.clone() })
            }
            _ => None,
        },
        _ => None,
    }
}

/// 式の中の、初めに見つかる番号でまとめる式（2 つ目の値は、式の全体か）
fn first(e: &Expr) -> Option<(Reduction, bool)> {
    if let Some(r) = whole(e) {
        return Some((r, true));
    }
    let inner = |v: &[Expr]| v.iter().find_map(first).map(|r| (r.0, false));
    match e {
        Expr::Neg(a) => inner(std::slice::from_ref(a)),
        Expr::Bin(_, a, b) => first(a).or_else(|| first(b)).map(|r| (r.0, false)),
        Expr::Call(_, v) => inner(v),
        _ => None,
    }
}

/// 2 つの値をつないだ式か
fn factors(body: &Expr) -> Option<(Joint, &Expr, &Expr)> {
    match body {
        Expr::Bin(BinOp::Mul, a, b) => Some((Joint::Mul, a, b)),
        Expr::Bin(BinOp::Add, a, b) => Some((Joint::Add, a, b)),
        Expr::Call(Func::Min, v) => if let [a, b] = v.as_slice() { Some((Joint::Min, a, b)) } else { None },
        _ => None,
    }
}

fn uses(e: &Expr, v: &str) -> bool {
    let mut all = Vec::new();
    e.collect_vars(&mut all);
    all.iter().any(|n| n == v)
}

/// 見せる番号の文字（`k′` は `k`）
fn plain(v: &str) -> String {
    crate::expand::pretty_name(v.trim_end_matches(['′', '\'']))
}

/// 答えの成分ごとの、番号でまとめる式
enum Source {
    /// 成分ごとの式（行の順）。1 つだけなら数の行
    Items(Vec<Reduction>),
    /// 番号の付いた族: 番号の文字 [i, j] と、式
    Rule { letters: [Option<String>; 2], rule: Reduction },
    /// 表 2 枚（行の順の成分の式）を、つなぎ方 `joint` でつなぐ
    Tables { a: Vec<Expr>, b: Vec<Expr>, joint: Joint, stages: Vec<Stage> },
}

/// 左の表が行列の積（$ABD$ の $AB$）のときの、その 1 枚ずつ（行・列・成分）。1 枚だけなら空
type Stage = (usize, usize, Vec<Expr>);

/// 開いた行
struct Opened {
    name: Option<String>,
    fold: Fold,
    /// 番号 k の文字
    letter: String,
    /// 答えの表の大きさと、1 つ目の番号
    rows: usize,
    cols: usize,
    base: [i64; 2],
    source: Source,
    /// 番号でまとめた値が、行の値の全部か
    entire: bool,
    /// 表 2 枚の名前
    titles: Option<[String; 2]>,
    /// 行に書いた成分 (AB)_{12}（0 から）
    fixed: Option<usize>,
}

/// 番号 1 つの項
#[derive(Debug, Clone)]
pub(super) struct Term {
    /// 番号
    pub k: String,
    pub value: Num,
    /// つないだ 2 つの値
    pub pair: Option<(Num, Num)>,
}

/// 分数で書ける式の値。最大・最小の中の分数どうしも比べる
fn rational(e: &Expr, params: &crate::eval::Params) -> Option<Rat> {
    match e {
        Expr::Call(f @ (Func::Max | Func::Min), v) => {
            let all: Vec<Rat> = v.iter().map(|e| rational(e, params)).collect::<Option<_>>()?;
            all.into_iter().reduce(|a, b| if (b.0 > a.0) == (*f == Func::Max) { b } else { a })
        }
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div), a, b) => {
            let (a, b) = (rational(a, params)?, rational(b, params)?);
            match op {
                BinOp::Add => a.add(&b),
                BinOp::Sub => a.add(&b.neg()),
                BinOp::Mul => a.mul(&b),
                _ => a.div(&b),
            }
        }
        e => crate::linalg::rational_value(e, params),
    }
}

/// 式の値（分数で書けるなら分数）
fn number(x: &mut Expander, e: &Expr) -> Result<Num, String> {
    let v = x.scalar(e)?;
    let v = match v {
        Expr::Matrix { rows: 1, cols: 1, mut items } => items.remove(0),
        v => v,
    };
    if matches!(v, Expr::Matrix { .. } | Expr::Tuple(_) | Expr::List(..)) {
        return Err("番号ごとの項が数でないので、棒にできません（成分を 1 つ選んだ式にしてください）".into());
    }
    if let Some(s) = v.infinity_sign() {
        return Ok(Num::real(f64::INFINITY * f64::from(s)));
    }
    let mut used = Vec::new();
    v.collect_vars(&mut used);
    used.retain(|n| x.params.contains_key(n));
    crate::expand::note_params(&used);
    if let Some(q) = rational(&v, x.params) {
        return Ok(Num::rat(q));
    }
    let p = crate::eval::Program::compile_with(&v, &[], x.params)?;
    crate::expand::note_params(p.used_params());
    let mut out = [num_complex::Complex64::new(0.0, 0.0)];
    p.eval_batch(&[], &mut out);
    if out[0].im.abs() > 1e-9 * out[0].re.abs().max(1.0) {
        return Err("番号ごとの項が複素数なので、棒にできません".into());
    }
    if out[0].re.is_nan() {
        return Err("番号ごとの項に、値の無いもの（0/0 など）があります".into());
    }
    Ok(Num::real(out[0].re))
}

/// 番号の動く所の、番号の全部（終わりが無ければ `most` 個まで。2 つ目は、途中までか）
fn indices(x: &mut Expander, r: &Reduction, most: usize) -> Result<(Vec<f64>, bool), String> {
    match &r.span {
        Span::Ends(lo, hi) => {
            let lo = x.integer(lo, "番号の下の端")?;
            if hi.infinity_sign() == Some(1) {
                return Ok(((0..most as i64).map(|k| (lo + k) as f64).collect(), true));
            }
            let hi = x.integer(hi, "番号の上の端")?;
            Ok(((lo..=hi).map(|k| k as f64).collect(), false))
        }
        Span::Where(c) => {
            if matches!(c, Formula::In(_, SetE::Empty)) {
                return Ok((Vec::new(), false));
            }
            let all = x.enumerate(std::slice::from_ref(&r.var), c).map_err(|e| format!("番号 {} の動く所を並べられません（{e}）", plain(&r.var)))?;
            Ok((all.into_iter().filter_map(|v| v.first().copied()).collect(), false))
        }
    }
}

/// 番号の文
fn shown(k: f64) -> String {
    crate::equation::format_number(k)
}

/// 番号を入れた項の全部
fn terms(x: &mut Expander, r: &Reduction, ks: &[f64]) -> Result<Vec<Term>, String> {
    let at = |e: &Expr, k: f64| e.substitute(&|v: &str| (v == r.var).then_some(Expr::Num(k)));
    let pair = factors(&r.body).filter(|(j, _, _)| *j != Joint::Min || r.fold.logical() || r.fold.chooses());
    if ks.len() > EXACT {
        // 式をまとめて小数で
        if let Ok(e) = x.scalar(&r.body) {
            if let Ok(p) = crate::eval::Program::compile_with(&e, &[&r.var], x.params) {
                crate::expand::note_params(p.used_params());
                let mut out = vec![0.0; ks.len()];
                p.eval_batch_real(&[ks], &mut out);
                if out.iter().all(|v| !v.is_nan()) {
                    return Ok(ks.iter().zip(out).map(|(k, v)| Term { k: shown(*k), value: Num::real(v), pair: None }).collect());
                }
            }
        }
    }
    let job = crate::timing::job();
    let mut out = Vec::with_capacity(ks.len());
    for &k in ks {
        if job.out_of_time() {
            crate::timing::note_unfinished(&format!("項 {} 個まで", out.len()));
            break;
        }
        out.push(match pair {
            Some((j, a, b)) => {
                let (a, b) = (number(x, &at(a, k))?, number(x, &at(b, k))?);
                Term { k: shown(k), value: j.join(&a, &b), pair: Some((a, b)) }
            }
            None => Term { k: shown(k), value: number(x, &at(&r.body, k))?, pair: None },
        });
    }
    Ok(out)
}

/// 行列か、横か縦の並び: 行・列・成分（`left` は積の左か）
fn table(x: &mut Expander, e: &Expr) -> Option<(usize, usize, Vec<Expr>, bool)> {
    match crate::expand::isolated(|| x.val(e)).ok()? {
        Val::S(Expr::Matrix { rows, cols, items }) => Some((rows, cols, items, false)),
        Val::S(Expr::Tuple(v)) => Some((v.len(), 1, v, true)),
        _ => None,
    }
}

/// 表の名前（長い式は、出さない）
fn title(e: &Expr, other: &str) -> String {
    match e {
        Expr::Var(n) => crate::expand::pretty_name(n),
        Expr::Bin(BinOp::Mul, a, b) => match (&**a, &**b) {
            (Expr::Var(a), Expr::Var(b)) => format!("{}{}", crate::expand::pretty_name(a), crate::expand::pretty_name(b)),
            _ => other.into(),
        },
        _ => other.into(),
    }
}

/// 行列の積を、1 枚ずつに分ける（$ABD$・$A^3$。左の組は横の並び）
fn chain(x: &mut Expander, e: &Expr) -> Option<Vec<Stage>> {
    let mut out = match e {
        Expr::Bin(BinOp::Mul, a, b) => {
            let mut l = chain(x, a)?;
            l.append(&mut chain(x, b)?);
            l
        }
        Expr::Bin(BinOp::Pow, a, n) => match **n {
            Expr::Num(v) if v.fract() == 0.0 && (2.0..=64.0).contains(&v) => vec![chain(x, a)?; v as usize].concat(),
            _ => return table(x, e).map(|t| vec![(t.0, t.1, t.2)]),
        },
        _ => return table(x, e).map(|t| vec![(t.0, t.1, t.2)]),
    };
    if out.len() > 1 && out[0].1 == 1 && out[0].0 == out[1].0 && out[1].0 > 1 {
        out[0] = (1, out[0].0, std::mem::take(&mut out[0].2));
    }
    out.windows(2).all(|w| w[0].1 == w[1].0).then_some(out)
}

/// 行列の積 $AB$・$Au$・$uA$・$u\cdot v$・$A^n$
fn product(x: &mut Expander, e: &Expr) -> Option<Opened> {
    let (l, r) = match e {
        Expr::Bin(BinOp::Mul, a, b) => ((**a).clone(), (**b).clone()),
        Expr::Bin(BinOp::Pow, a, n) => match **n {
            Expr::Num(v) if v.fract() == 0.0 && v >= 2.0 => (if v == 2.0 { (**a).clone() } else { Expr::Bin(BinOp::Pow, a.clone(), Box::new(Expr::Num(v - 1.0))) }, (**a).clone()),
            _ => return None,
        },
        _ => return None,
    };
    let (a, b) = (table(x, &l)?, table(x, &r)?);
    // 左の組は、横の並び
    let (rows, k, left) = if a.3 && b.0 == a.0 { (1, a.0, a.2) } else { (a.0, a.1, a.2) };
    if k != b.0 || k == 0 {
        return None;
    }
    // 名前から決めた定義も、使ったと数える
    let _ = x.val(e);
    let titles = Some([title(&l, "左の表"), title(&r, "右の表")]);
    let stages = chain(x, &l).filter(|c| c.len() > 1).unwrap_or_default();
    Some(Opened { name: None, fold: Fold::Sum, letter: "k".into(), rows, cols: b.1, base: [1, 1], source: Source::Tables { a: left, b: b.2, joint: Joint::Mul, stages }, entire: true, titles, fixed: None })
}

/// 関係の合成 `@relcomp(1,{relp}{relq},P,Q)`（$C_{ij}=\max_kP_{ik}Q_{kj}$ を、`fuzzy/notation.rs` が書き直した形）
fn composed(x: &mut Expander, args: &[Expr]) -> Option<Opened> {
    let [Expr::Num(most), inner, l, r, ..] = args else { return None };
    let (joint, p, q) = factors(inner)?;
    if !matches!((p, q), (Expr::Var(p), Expr::Var(q)) if p == "relp" && q == "relq") {
        return None;
    }
    let (a, b) = (table(x, l)?, table(x, r)?);
    let (rows, k, left) = if a.3 && b.0 == a.0 { (1, a.0, a.2) } else { (a.0, a.1, a.2) };
    if k != b.0 {
        return None;
    }
    let fold = if *most == 0.0 { Fold::Min } else { Fold::Max };
    Some(Opened { name: None, fold, letter: "k".into(), rows, cols: b.1, base: [1, 1], source: Source::Tables { a: left, b: b.2, joint, stages: Vec::new() }, entire: true, titles: Some([title(l, "左の表"), title(r, "右の表")]), fixed: None })
}

/// 式の表の名前 `A_(i,k)` の A
fn index_name(e: &Expr) -> Option<String> {
    match e {
        Expr::Index { name, .. } => Some(crate::expand::pretty_name(name)),
        _ => None,
    }
}

/// 式から読む（定義の名前なら、その中身をたどる）
fn read(x: &mut Expander, e: &Expr, depth: usize) -> Option<Opened> {
    let items = |list: &[Expr], rows: usize, cols: usize| -> Option<Opened> {
        let all: Vec<(Reduction, bool)> = list.iter().map(first).collect::<Option<_>>()?;
        let one = &all.first()?.0;
        if all.iter().any(|(r, _)| r.fold != one.fold || r.var != one.var || r.span != one.span) {
            return None;
        }
        let titles = factors(&one.body).and_then(|(_, a, b)| Some([index_name(a)?, index_name(b)?]));
        Some(Opened {
            name: None,
            fold: one.fold,
            letter: plain(&one.var),
            rows,
            cols,
            base: [1, 1],
            entire: all.iter().all(|r| r.1),
            source: Source::Items(all.into_iter().map(|r| r.0).collect()),
            titles,
            fixed: None,
        })
    };
    match e {
        Expr::Matrix { rows, cols, items: list } => items(list, *rows, *cols),
        Expr::Tuple(list) if list.len() > 1 => {
            // 1 つ目の値が動く並び（$\sum_kA_{ik}u_k$）は縦、2 つ目だけなら（$\sum_kP_kQ_{kj}$）横
            let bodies: Vec<Reduction> = list.iter().map(|e| first(e).map(|r| r.0)).collect::<Option<_>>()?;
            let left: Option<Vec<&Expr>> = bodies.iter().map(|r| factors(&r.body).map(|f| f.1)).collect();
            let across = left.is_some_and(|l| l.windows(2).all(|w| w[0] == w[1]));
            let (rows, cols) = if across { (1, list.len()) } else { (list.len(), 1) };
            items(list, rows, cols)
        }
        Expr::Op { op, args } if op == "relcomp" => composed(x, args),
        // (AB)_{12}
        Expr::Op { op, args } if op == "falling" => {
            let [inner, at] = args.as_slice() else { return None };
            let mut o = read(x, inner, depth)?;
            let (i, j) = match at {
                Expr::Tuple(v) => (x.integer(v.first()?, "行").ok()?, x.integer(v.get(1)?, "列").ok()?),
                Expr::Num(v) if (11.0..100.0).contains(v) => ((*v as i64) / 10, (*v as i64) % 10),
                _ => return None,
            };
            let inside = (1..=o.rows as i64).contains(&i) && (1..=o.cols as i64).contains(&j);
            o.fixed = inside.then(|| (i as usize - 1) * o.cols + j as usize - 1);
            o.fixed.map(|_| o)
        }
        Expr::Var(n) if depth < 8 && !x.params.contains_key(n) => {
            let Some(Def::Value(v)) = x.defs.get(n) else { return None };
            let v = v.clone();
            crate::expand::note_used(n);
            read(x, &v, depth + 1).map(|o| Opened { name: o.name.or(Some(n.clone())), ..o })
        }
        // 転置だけを外に付けたものなどは、中の積を見ない（成分の並びが変わる）
        e => match first(e) {
            Some((r, true)) => items(&[e.clone()], 1, 1).map(|o| Opened { letter: plain(&r.var), ..o }),
            found => product(x, e).or_else(|| found.and_then(|_| items(&[e.clone()], 1, 1))),
        },
    }
}

/// 番号の付いた族の行 `C_(i,j)=@indexed(i,j;;…;1<=i<=9;…)`
fn family(x: &mut Expander, source: &str) -> Result<Option<Opened>, String> {
    let Some((w, body)) = super::index_rows::plain_rule(source) else { return Ok(None) };
    let Some((rule, entire)) = first(&body) else { return Ok(None) };
    let mut sides = Vec::new();
    for v in &w.letters {
        let Some(r) = w.conditions.iter().find_map(|c| crate::textbook::entries::ends_of(c, v)) else {
            return Err(format!("番号 {v} の範囲が 1 ≤ {v} ≤ n の形でないので、項を開けません"));
        };
        let names = crate::expand::names();
        let mut end = |t: &str| crate::parser::parse_with(t, &names).map_err(|e| e.message).and_then(|e| x.integer(&e, "番号の範囲"));
        let (lo, hi) = (end(&r.0)?, end(&r.1)?);
        if hi < lo {
            return Err(format!("番号 {v} の動く所が空です"));
        }
        sides.push((lo, (hi - lo + 1) as usize));
    }
    let ((rows, cols), base, letters) = match (sides.as_slice(), w.letters.as_slice()) {
        // 番号 1 つ: $\sum_kP_kQ_{kj}$ の j は、右の表の列
        ([(lo, n)], [v]) => {
            let across = factors(&rule.body).is_some_and(|(_, a, _)| !uses(a, v));
            if across { ((1, *n), [1, *lo], [None, Some(v.clone())]) } else { ((*n, 1), [*lo, 1], [Some(v.clone()), None]) }
        }
        ([(a, m), (b, n)], [i, j]) => ((*m, *n), [*a, *b], [Some(i.clone()), Some(j.clone())]),
        _ => return Ok(None),
    };
    let titles = factors(&rule.body).and_then(|(_, a, b)| Some([index_name(a)?, index_name(b)?]));
    let name = Some(w.name.clone());
    Ok(Some(Opened { name, fold: rule.fold, letter: plain(&rule.var), rows, cols, base, source: Source::Rule { letters, rule }, entire, titles, fixed: None }))
}

impl Opened {
    /// 答えの成分 (i, j)（0 から）の、番号でまとめる式（表 2 枚の積は None）
    fn at(&self, i: usize, j: usize) -> Option<Reduction> {
        match &self.source {
            Source::Items(v) => v.get(i * self.cols + j).cloned(),
            Source::Rule { letters, rule } => {
                let put = |v: &str| (0..2).find(|&s| letters[s].as_deref() == Some(v)).map(|s| Expr::Num((self.base[s] + [i, j][s] as i64) as f64));
                Some(Reduction { body: rule.body.substitute(&put), span: match &rule.span {
                    Span::Ends(a, b) => Span::Ends(a.substitute(&put), b.substitute(&put)),
                    s => s.clone(),
                }, ..rule.clone() })
            }
            Source::Tables { .. } => None,
        }
    }

    /// 答えの成分 (i, j) の項
    fn terms(&self, x: &mut Expander, i: usize, j: usize, most: usize) -> Result<(Vec<Term>, bool), String> {
        if let Source::Tables { a, b, joint, .. } = &self.source {
            let k = b.len() / self.cols;
            let mut out = Vec::with_capacity(k);
            for m in 0..k {
                let (p, q) = (number(x, &a[i * k + m])?, number(x, &b[m * self.cols + j])?);
                out.push(Term { k: (m + 1).to_string(), value: joint.join(&p, &q), pair: Some((p, q)) });
            }
            return Ok((out, false));
        }
        let r = self.at(i, j).ok_or("内部エラー: 開いた成分")?;
        let (ks, cut) = indices(x, &r, most)?;
        Ok((terms(x, &r, &ks)?, cut))
    }

    /// 表 2 枚に分かれるときの、つなぎ方と中間の番号の数。左の値が (i, k) だけ、右が (k, j) だけで決まるとき
    fn split(&self, x: &mut Expander) -> Option<(Joint, usize)> {
        match &self.source {
            Source::Tables { b, joint, .. } => Some((*joint, b.len() / self.cols)),
            Source::Rule { letters, rule } => {
                let (joint, a, b) = factors(&rule.body).filter(|(_, a, b)| first(a).is_none() && first(b).is_none())?;
                let free = |e: &Expr, s: usize| letters[s].as_deref().is_none_or(|v| !uses(e, v));
                let ends = matches!(&rule.span, Span::Ends(a, b) if (0..2).all(|s| free(a, s) && free(b, s)));
                (ends && free(a, 1) && free(b, 0) && uses(a, &rule.var) && uses(b, &rule.var)).then_some(())?;
                let (ks, cut) = indices(x, rule, 1).ok()?;
                (!cut).then_some((joint, ks.len()))
            }
            Source::Items(v) => {
                let all: Vec<(Joint, &Expr, &Expr)> = v.iter().map(|r| factors(&r.body)).collect::<Option<_>>()?;
                let joint = all[0].0;
                let same = |k: usize| {
                    let (i, j) = (k / self.cols, k % self.cols);
                    all[k].0 == joint && all[k].1 == all[i * self.cols].1 && all[k].2 == all[j].2
                };
                // 表の成分 A_{1k}・Q_{k1} の形だけ（Σ k·2^k の k と 2^k は、表 2 枚ではない）
                let entry = |e: &Expr| matches!(e, Expr::Index { .. }) && uses(e, &v[0].var);
                if !(0..v.len()).all(same) || !entry(all[0].1) || !entry(all[0].2) {
                    return None;
                }
                let (ks, cut) = indices(x, &v[0], 1).ok()?;
                (!cut).then_some((joint, ks.len()))
            }
        }
    }
}

/// 表 2 枚の数（左は m × k、右は k × n）
pub(super) struct Tables {
    pub a: Vec<Num>,
    pub b: Vec<Num>,
    pub k: usize,
}

/// 見せるものの全部（絵 [`draw`] に渡す）
pub(super) struct Shown {
    pub fold: Fold,
    /// 足し方と掛け方の見方（決まった組でなければ None）
    pub way: Option<Way>,
    pub sign: &'static str,
    pub letter: String,
    pub rows: usize,
    pub cols: usize,
    pub base: [i64; 2],
    /// 見ている成分（0 から）
    pub cell: (usize, usize),
    /// 止めている番号（0 から）
    pub held: Option<usize>,
    pub terms: Vec<Term>,
    pub made: ways::Folded,
    /// 終わりの無い和の、途中までか
    pub cut: bool,
    pub tables: Option<Tables>,
    /// 答えの表の全部（小さいときだけ。`held` があれば、その番号だけの 1 枚）
    pub answers: Option<Vec<Num>>,
    pub titles: [String; 2],
    /// 答えの名前
    pub name: String,
    pub paths: bool,
    /// 道の言葉で言うか（⚙ で見方を選んだか、道の図）
    pub worded: bool,
    /// 分配法則が成り立たないので、選んだ組で計算しなかったか
    pub refused: bool,
}

/// 主張の行の、まとめる式のある側（番号の範囲を書いた側・右辺を先に）
fn claimed(x: &mut Expander, l: &Expr, r: &Expr) -> Option<Opened> {
    let (a, b) = (read(x, r, 0), read(x, l, 0));
    let summed = |o: &Option<Opened>| o.as_ref().is_some_and(|o| !matches!(o.source, Source::Tables { .. }));
    if !summed(&a) && summed(&b) { b } else { a.or(b) }
}

/// 行を読む: 開ける形なら、その中身
fn open(row: &Row, x: &mut Expander) -> Result<Option<Opened>, String> {
    if row.source.contains(crate::textbook::index_rows::NAME) {
        return family(x, row.source);
    }
    let Ok(chains) = crate::parser::parse_system_with(row.source, &crate::expand::names()) else { return Ok(None) };
    let [chain] = chains.as_slice() else { return Ok(None) };
    Ok(match (chain.rels.as_slice(), chain.exprs.as_slice()) {
        ([], [e]) => read(x, e, 0),
        ([Rel::Eq], [Expr::Var(n), e]) => read(x, e, 0).map(|o| Opened { name: Some(n.clone()), ..o }),
        ([Rel::Eq], [Expr::Apply { name, .. }, e]) => read(x, e, 0).map(|o| Opened { name: Some(name.clone()), ..o }),
        // 主張 (AB)_{12}=Σ_k…: 右辺、無ければ左辺
        ([Rel::Eq], [l, r]) => claimed(x, l, r),
        _ => None,
    })
}

/// 式に残った変数（座標・関数の引数）に、⚙ の値を入れる。返すのは名前と値
fn settle(o: &mut Opened, x: &Expander, row: &Row) -> Vec<(String, f64)> {
    let names = crate::expand::names();
    let mut free: Vec<String> = Vec::new();
    let mut own: Vec<String> = Vec::new();
    let list: Vec<&Reduction> = match &o.source {
        Source::Items(v) => v.iter().collect(),
        Source::Rule { letters, rule } => {
            own.extend(letters.iter().flatten().cloned());
            vec![rule]
        }
        Source::Tables { .. } => Vec::new(),
    };
    for r in &list {
        r.body.collect_vars(&mut free);
        own.push(r.var.clone());
        if let Span::Ends(a, b) = &r.span {
            a.collect_vars(&mut free);
            b.collect_vars(&mut free);
        }
    }
    free.retain(|n| !own.contains(n) && !x.params.contains_key(n) && !names.contains(n) && x.defs.get(n).is_none() && crate::expand::split_subscript(n).is_none_or(|(h, _)| x.defs.get(h).is_none()));
    free.truncate(KEYS.len());
    let put: Vec<(String, f64)> = free.into_iter().enumerate().map(|(k, n)| (n, row.settings.number(KEYS[k], 1.0))).collect();
    let fill = |v: &str| put.iter().find(|p| p.0 == v).map(|p| Expr::Num(p.1));
    let change = |r: &mut Reduction| {
        r.body = r.body.substitute(&fill);
        if let Span::Ends(a, b) = &mut r.span {
            (*a, *b) = (a.substitute(&fill), b.substitute(&fill));
        }
    };
    match &mut o.source {
        Source::Items(v) => v.iter_mut().for_each(change),
        Source::Rule { rule, .. } => change(rule),
        Source::Tables { .. } => {}
    }
    put
}

/// 式に残った変数の値の鍵
const KEYS: [&str; 4] = ["opat0", "opat1", "opat2", "opat3"];

/// 書いた式の足し方と掛け方の組（決まった組でなければ None）
fn written(f: Fold, joint: Joint, entries: &[&Num]) -> Option<Way> {
    let whole = entries.iter().all(|n| n.v >= 0.0 && n.v.fract() == 0.0);
    match (f, joint) {
        (Fold::Any, Joint::Min) => Some(Way::Reach),
        (Fold::Sum, Joint::Mul) => Some(if whole { Way::Count } else { Way::Chance }),
        (Fold::Max, Joint::Mul) => Some(Way::Best),
        (Fold::Min, Joint::Add) => Some(Way::Cheap),
        _ => None,
    }
}

pub fn row(row: &Row) -> Result<Shaped, String> {
    if !row.settings.on("opensum", false) {
        return Ok(Shaped::No);
    }
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    let Some(mut o) = open(row, &mut x)? else {
        if numbers_only(row, &mut x) {
            crate::expand::add_note("数だけの表なので、番号ごとの項には開けません（同じ答えになる A・B はいくらでもあります）。C = AB か C_{ij} = Σ_k A_{ik}B_{kj} の形で書いてください");
        }
        return Ok(Shaped::No);
    };
    let at = settle(&mut o, &x, row);
    let shown = look(row, &mut x, &o)?;
    let mut scene = Scene::new(kind(&shown));
    notes(&mut scene, &shown, &o, &at);
    knobs(&mut scene, &shown, &at);
    if row.draw {
        draw::draw(row, &mut scene, &shown);
    }
    if let Some(n) = &o.name {
        crate::expand::mark_def_line(n, Some(scene.kind.clone()));
    }
    Ok(Shaped::Scene(scene))
}

/// 行の値が、数だけを書いた表か
fn numbers_only(row: &Row, x: &mut Expander) -> bool {
    let Ok(chains) = crate::parser::parse_system_with(row.source, &crate::expand::names()) else { return false };
    let Some(e) = chains.first().filter(|_| chains.len() == 1).and_then(|c| c.exprs.last()) else { return false };
    matches!(table(x, e), Some((r, c, ..)) if r * c > 1)
}

/// 見ている成分の項と、小さければ表の全部
fn look(row: &Row, x: &mut Expander, o: &Opened) -> Result<Shown, String> {
    let (m, n) = (o.rows, o.cols);
    let picked = row.settings.text("opcell").and_then(|t| t.trim().parse::<f64>().ok()).filter(|v| *v >= 0.0 && *v < (m * n) as f64).map(|v| v as usize);
    let cell = picked.or(o.fixed).unwrap_or(0);
    let cell = (cell / n, cell % n);
    let most = (row.settings.number("opn", ENDLESS as f64).max(1.0)) as usize;
    let split = o.split(x);
    let (mut terms, cut) = o.terms(x, cell.0, cell.1, most)?;
    // 表 2 枚の全部は、小さいときだけ
    let mut tables = None;
    if let Some((_, k)) = split.filter(|(_, k)| (m + n) * k <= SMALL && *k > 0) {
        let (mut a, mut b) = (Vec::with_capacity(m * k), vec![Num::int(0); k * n]);
        for i in 0..m {
            let (t, _) = o.terms(x, i, 0, most)?;
            a.extend(t.into_iter().filter_map(|t| t.pair).map(|p| p.0));
        }
        for j in 0..n {
            let (t, _) = o.terms(x, 0, j, most)?;
            t.into_iter().filter_map(|t| t.pair).enumerate().for_each(|(r, p)| b[r * n + j] = p.1);
        }
        tables = (a.len() == m * k).then_some(Tables { a, b, k });
    }
    // 見方: 書いたままか、⚙ で選んだ組
    let base = split.and_then(|(joint, _)| {
        let entries: Vec<&Num> = match &tables {
            Some(t) => t.a.iter().chain(&t.b).collect(),
            None => terms.iter().filter_map(|t| t.pair.as_ref()).flat_map(|p| [&p.0, &p.1]).collect(),
        };
        written(o.fold, joint, &entries)
    });
    let asked = Way::read(row.settings.text("opway")).filter(|_| base.is_some());
    // 左の表がもう番号を足した積のときは、選んだ組で 1 段ずつやり直す。途中でまとめてよいのは、分配法則が成り立つ組だけ
    let mut refused = false;
    if let (Some(to), Some(from), Source::Tables { stages, .. }, Some(t)) = (asked, base, &o.source, &mut tables) {
        if to != from && !stages.is_empty() {
            match staged(x, stages, from, to, &t.b)? {
                Some(a) => t.a = a,
                None => refused = true,
            }
        }
    }
    let way = asked.filter(|_| !refused).or(base);
    let mut f = o.fold;
    let mut sign = split.map_or("", |s| s.0.sign());
    if let (Some(from), Some(to)) = (base, way) {
        let whole = |v: &Num| v.v >= 0.0 && v.v.fract() == 0.0;
        let every = match &tables {
            Some(t) => t.a.iter().chain(&t.b).all(whole),
            None => terms.iter().filter_map(|t| t.pair.as_ref()).all(|p| whole(&p.0) && whole(&p.1)),
        };
        if from != to {
            if let Some(t) = &mut tables {
                // 段ごとにやり直した左の表は、もう新しい組の値
                if !matches!(&o.source, Source::Tables { stages, .. } if !stages.is_empty()) {
                    t.a.iter_mut().for_each(|v| *v = to.moved(from, v, every));
                }
                t.b.iter_mut().for_each(|v| *v = to.moved(from, v, every));
                for (r, term) in terms.iter_mut().enumerate() {
                    term.pair = Some((t.a[cell.0 * t.k + r].clone(), t.b[r * n + cell.1].clone()));
                }
            } else {
                for t in &mut terms {
                    t.pair = t.pair.take().map(|(p, q)| (to.moved(from, &p, every), to.moved(from, &q, every)));
                }
            }
        }
        for t in &mut terms {
            if let Some((p, q)) = &t.pair {
                t.value = to.join(p, q);
            }
        }
        (f, sign) = (to.fold(), to.joint());
    }
    let join = |p: &Num, q: &Num| match way {
        Some(w) => w.join(p, q),
        None => split.map_or(Num::int(0), |s| s.0.join(p, q)),
    };
    let held = row.settings.text("opk").and_then(|t| t.trim().parse::<f64>().ok()).filter(|v| *v >= 0.0 && *v < terms.len() as f64).map(|v| v as usize);
    let none = way.map(Way::none);
    let total = |list: &[Num]| {
        let mut out = fold(f, list);
        out.value = out.value.or(none.clone().filter(|_| f.chooses()));
        out
    };
    let list: Vec<Num> = terms.iter().map(|t| t.value.clone()).collect();
    let made = total(&list);
    let mut answers = None;
    if let Some(t) = tables.as_ref().filter(|t| m * n * t.k <= WHOLE) {
        let one = |i: usize, j: usize| {
            let term = |r: usize| join(&t.a[i * t.k + r], &t.b[r * n + j]);
            match held {
                Some(r) if r < t.k => term(r),
                _ => total(&(0..t.k).map(term).collect::<Vec<_>>()).value.unwrap_or(Num::real(f64::NAN)),
            }
        };
        answers = Some((0..m * n).map(|c| one(c / n, c % n)).collect());
    } else if m * n > 1 && tables.is_none() && split.is_none() && m * n * terms.len().max(1) <= EXACT {
        let mut all = Vec::with_capacity(m * n);
        for c in 0..m * n {
            let (t, _) = o.terms(x, c / n, c % n, most)?;
            let list: Vec<Num> = t.into_iter().map(|t| t.value).collect();
            all.push(match held.and_then(|r| list.get(r)) {
                Some(v) => v.clone(),
                None => total(&list).value.unwrap_or(Num::real(f64::NAN)),
            });
        }
        answers = Some(all);
    }
    let paths = tables.is_some() && match row.settings.text("opview") {
        Some("paths") => true,
        Some("table") => false,
        _ => m == 1 && base.is_some(),
    };
    let name = match (&o.name, &o.titles) {
        (Some(n), _) => crate::expand::pretty_name(n),
        (None, Some([a, b])) if o.fixed.is_some() || matches!(o.source, Source::Tables { .. }) => format!("({a}{b})"),
        _ => String::new(),
    };
    let titles = o.titles.clone().unwrap_or(["左の表".into(), "右の表".into()]);
    Ok(Shown { fold: f, way, sign, letter: o.letter.clone(), rows: m, cols: n, base: o.base, cell, held, terms, made, cut, tables, answers, titles, name, paths, worded: asked.is_some() || paths, refused })
}

/// 左の表の積を、足し方と掛け方の組 `to` で 1 段ずつやり直す（`last` は、後に掛ける右の表）。分配法則が成り立たない組なら None
fn staged(x: &mut Expander, stages: &[Stage], from: Way, to: Way, last: &[Num]) -> Result<Option<Vec<Num>>, String> {
    let mut all = Vec::with_capacity(stages.len());
    for (_, _, items) in stages {
        all.push(items.iter().map(|e| number(x, e)).collect::<Result<Vec<_>, _>>()?);
    }
    let whole = all.iter().flatten().chain(last).all(|v| v.v >= 0.0 && v.v.fract() == 0.0);
    if !ways::distributes(to, all.iter().flatten().chain(last).map(|v| v.v)) {
        return Ok(None);
    }
    all.iter_mut().flatten().for_each(|v| *v = to.moved(from, v, whole));
    let mut parts = stages.iter().map(|s| (s.0, s.1)).zip(all);
    let ((m, mut k), mut a) = parts.next().ok_or("内部エラー: 行列の積の段")?;
    for ((_, n), b) in parts {
        let one = |i: usize, j: usize| {
            let terms: Vec<Num> = (0..k).map(|r| to.join(&a[i * k + r], &b[r * n + j])).collect();
            fold(to.fold(), &terms).value.unwrap_or(to.none())
        };
        a = (0..m * n).map(|c| one(c / n, c % n)).collect();
        k = n;
    }
    Ok(Some(a))
}

/// 種類の文
fn kind(s: &Shown) -> String {
    let n = s.terms.len();
    let what = match s.way {
        Some(w) if s.worded => format!("{} ごとの項（中間の点 {n} 個。{}）", s.letter, w.name()),
        _ if s.cut => format!("{} ごとの項（{} の初めの {n} 個）", s.letter, s.fold.sign()),
        _ => format!("{} ごとの項（{} の {n} 個）", s.letter, s.fold.sign()),
    };
    what
}

impl Shown {
    /// 答えの成分の名前 `C₁₂`（1 つだけの答えなら、番号なし）
    pub(super) fn cell_name(&self, i: usize, j: usize) -> String {
        let name = if self.name.is_empty() { "答え" } else { &self.name };
        let (i, j) = (self.base[0] + i as i64, self.base[1] + j as i64);
        let low = |k: i64| -> String { k.to_string().chars().map(|c| c.to_digit(10).and_then(|d| char::from_u32(0x2080 + d)).unwrap_or('₋')).collect() };
        match (self.rows, self.cols) {
            (1, 1) => name.to_string(),
            (1, _) => format!("{name}{}", low(j)),
            (_, 1) => format!("{name}{}", low(i)),
            // 2 桁の番号は、つなげて書くと読み分けられない
            _ if (0..10).contains(&i) && (0..10).contains(&j) => format!("{name}{}{}", low(i), low(j)),
            _ => format!("{name}({i}, {j})"),
        }
    }

    /// 真偽の値の文
    pub(super) fn value_text(&self, v: &Num) -> String {
        match (self.fold.logical(), v.v == 0.0) {
            (true, true) => "偽".into(),
            (true, false) => "真".into(),
            _ => v.text(),
        }
    }

    /// 項の文 `1·6 = 6`
    pub(super) fn term_text(&self, t: &Term) -> String {
        match &t.pair {
            Some((a, b)) => {
                let joined = match self.sign {
                    "," => format!("min({}, {})", self.value_text(a), self.value_text(b)),
                    "∧" => format!("{} ∧ {}", self.value_text(a), self.value_text(b)),
                    "+" => format!("{} + {}", a.text(), b.text()),
                    s => format!("{}{s}{}", a.text(), if b.v < 0.0 { format!("({})", b.text()) } else { b.text() }),
                };
                format!("{joined} = {}", self.value_text(&t.value))
            }
            None => self.value_text(&t.value),
        }
    }

    /// 答えの文と、答えを決めた番号
    fn answer(&self) -> String {
        let name = self.cell_name(self.cell.0, self.cell.1);
        let shown = 8;
        let list = |f: &dyn Fn(&Term) -> String, sep: &str| {
            let mut t: Vec<String> = self.terms.iter().take(shown).map(f).collect();
            if self.terms.len() > shown || self.cut {
                t.push("…".into());
            }
            t.join(sep)
        };
        let value = |t: &Term| if t.value.v < 0.0 { format!("({})", t.value.text()) } else { self.value_text(&t.value) };
        let parts = match self.fold {
            Fold::Sum => list(&value, " + "),
            Fold::Prod => list(&value, "·"),
            Fold::Max | Fold::Min => format!("{}({})", self.fold.sign(), list(&|t| t.value.text(), ", ")),
            Fold::Any => list(&value, " ∨ "),
            Fold::All => list(&value, " ∧ "),
        };
        let Some(v) = &self.made.value else {
            return format!("{name}: 項が 1 つも無いので、{} はありません（値なし）", if self.fold == Fold::Max { "最大" } else { "最小" });
        };
        let end = if self.fold.logical() { self.value_text(v) } else { v.said() };
        if self.terms.is_empty() {
            return format!("{name} = {end}（項が 1 つも無いとき、{} は {end}）", self.fold.sign());
        }
        if self.cut {
            return format!("{name}: 初めの {} 個で {}（途中までの値。終わりの無い和の値ではありません）", self.terms.len(), v.said());
        }
        // 通れる道が無い
        if self.worded && self.way.is_some_and(|w| self.terms.iter().all(|t| w.absent(&t.value))) && self.way != Some(Way::Count) {
            let none = if self.way == Some(Way::Cheap) { "+∞" } else { &end };
            return format!("{name} = {none}（通れる道がありません）");
        }
        format!("{name} = {parts} = {end}{}", self.decided())
    }

    /// 答えを決めた番号（和・積なら空）
    fn decided(&self) -> String {
        let at: Vec<String> = self.made.by.iter().take(8).map(|&k| format!("{} = {}", self.letter, self.terms[k].k)).collect();
        let more = if self.made.by.len() > 8 { " など" } else { "" };
        let all = at.join(" と ") + more;
        match self.fold {
            Fold::Max | Fold::Min if self.made.unsure => format!("。決めた番号は {all}（小数では、同点かどうか言い切れません）"),
            Fold::Max | Fold::Min if at.len() > 1 => format!("。決めた番号は {all}（同点）"),
            Fold::Max | Fold::Min => format!("。決めた番号は {all}"),
            Fold::Any if !at.is_empty() => format!("。真になる番号は {all}"),
            Fold::All if !at.is_empty() => format!("。偽になる番号は {all}"),
            _ => String::new(),
        }
    }
}

/// 式の下の文。スライダーを動かしても、数は変わらない（いつも 3 つ）
fn notes(scene: &mut Scene, s: &Shown, o: &Opened, at: &[(String, f64)]) {
    scene.note(s.answer());
    let count = s.rows * s.cols;
    let each = |v: &[Num]| {
        let text: Vec<String> = v.iter().take(12).enumerate().map(|(c, v)| format!("{} = {}", s.cell_name(c / s.cols, c % s.cols), s.value_text(v))).collect();
        text.join("、") + if v.len() > 12 { "、…" } else { "" }
    };
    scene.note(match (&s.answers, s.held) {
        (Some(v), Some(k)) if count > 1 => format!("{} = {} だけの 1 枚: {}", s.letter, s.terms[k].k, each(v)),
        (Some(v), None) if count > 1 => format!("答えの全部: {}", each(v)),
        (None, _) if count > 1 => format!("見ている成分の項 {} 個だけを計算しました（答えの成分は {} × {} 個）", s.terms.len(), s.rows, s.cols),
        (_, Some(k)) => format!("{} = {} の項は {}", s.letter, s.terms[k].k, s.term_text(&s.terms[k])),
        _ if !o.entire => "この行の値は、この和を使った式の値です（図は和の項だけ）".into(),
        _ => format!("番号 {} の項は {} 個です", s.letter, s.terms.len()),
    });
    let warn = match (s.way, &s.tables) {
        _ if s.refused => Some("負の数があると、最大は積に分配しません（−1·max(1, 2) と max(−1, −2) は違う）。途中の番号をまとめられないので、書いたままの組で計算しています"),
        (Some(Way::Chance | Way::Best), Some(t)) if s.worded && t.a.iter().chain(&t.b).any(|v| !(0.0..=1.0).contains(&v.v)) => Some("表に 0 から 1 でない数があるので、確率ではなく、数のまま計算した値です"),
        _ => None,
    };
    let edge = match s.way {
        Some(Way::Cheap) => "辺が無い所は ∞（0 は、ただで通れる辺）",
        Some(Way::Reach) => "辺が無い所は偽",
        Some(_) if s.worded => "辺が無い所は 0",
        _ => "",
    };
    let held = if at.is_empty() { String::new() } else { format!("{} での項です（⚙ で変えられます）。", at.iter().map(|(n, v)| format!("{} = {}", crate::expand::pretty_name(n), crate::equation::format_number(*v))).collect::<Vec<_>>().join("、")) };
    scene.note(match (warn, edge) {
        (Some(w), _) => w.to_string(),
        (None, "") => format!("{held}棒をたたくと、その {} で止めます", s.letter),
        (None, e) => format!("{held}{e}。棒をたたくと、その {} で止めます", s.letter),
    });
}

/// ⚙ に渡す、今の値と大きさ
fn knobs(scene: &mut Scene, s: &Shown, at: &[(String, f64)]) {
    let mut put = |key: &'static str, name: &str, value: f64| scene.knobs.push(Knob { key, name: name.into(), value, slider: None });
    put("oprows", "", s.rows as f64);
    put("opcols", "", s.cols as f64);
    put("oprow0", "", s.base[0] as f64);
    put("opcol0", "", s.base[1] as f64);
    put("opcell", "", (s.cell.0 * s.cols + s.cell.1) as f64);
    put("opcount", &s.letter, s.terms.len() as f64);
    put("optables", if s.paths { "paths" } else { "table" }, f64::from(u8::from(s.tables.is_some())));
    put("opway", s.way.map_or("", Way::key), f64::from(u8::from(s.way.is_some())));
    put("opcut", "", f64::from(u8::from(s.cut)));
    for (k, (n, v)) in at.iter().enumerate() {
        put(KEYS[k], &crate::expand::pretty_name(n), *v);
    }
}
