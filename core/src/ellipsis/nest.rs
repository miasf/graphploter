//! 入れ子の … の読み取り（計画 2.4・EL3）。
//!
//! 根から … までの道（節と穴の子の番号の並び）の後ろの部分が、周期 $p = 1$〜4 の同じ形を 2 回以上くり返す所を探す
//! （最後の周期は途中で切れてよい）。周期より上の段のうち、穴でない子が数と定数だけの段は前置き $P$ にまとめ、
//! それより上はふつうの式のまま残す（`x + \sqrt{2+\sqrt{2+\cdots}}` の x は外）。
//! 周期の中の数（窓）は、周期ごとに同じなら書いた数のまま（B）、違えば周期の番号 `#j` の族の式（C。EL2 の [`fit`]。
//! 周期が 2 回なら等差）。読み方の候補が 2 つ以上あるとき（ブラウンカーの連分数は前置きなしの周期 2 にも読める）は、
//! 確かめのある候補・族の鍵（自由な数, 族の順）の和の小さい候補・前置きの短い候補・周期の短い候補の順に選ぶ。
//!
//! 種（D11）は、… を「その位置の演算の単位元」（和の項 0、積の因子・分母・指数 1）にして、切れた周期の残りを計算した値。
//! 単位元の無い位置（関数の引数）は 0 にして、値を出すときに種 1, −1, 2 でも確かめる（`expand.rs`）。
//! `\cos\cos\cdots x` の x のように … の後ろに書いた式は、それが種。

use super::fit::{fit, Family, Index, Q};
use super::{chain_family, children, close, const_value, free_name, is_ellipsis, record, same_step, show, Path, Reading, Shape};
use crate::nest::{HOLE, INDEX, OP};
use crate::parser::{BinOp, Expr};

pub(super) const SHORT: &str = "入れ子をもう 1 段書いてください（√(2 + √(2 + ⋯)) のように、くり返す形を 2 回以上書きます）";
const CROWDED: &str = "入れ子の中の … は 1 つにしてください";

/// 周期の中の 1 つの窓
#[derive(Clone)]
enum Column {
    /// 周期ごとに同じ数（書いた数のまま）
    Fixed,
    /// 周期の番号 j（0 から）の族
    Rule(Family),
}

/// 窓の並びの読み方
struct Fitted {
    column: Column,
    /// 値が 2 つだけで等差にした（確かめの値が無い）
    unverified: bool,
    /// 同じ鍵の族で、次の値の違うものがある（D6）
    ambiguous: bool,
}

/// 周期の読み方の候補
struct Candidate {
    /// 周期の始まりの段
    s: usize,
    p: usize,
    /// 周期の中の段ごと・窓ごとの読み方
    columns: Vec<Vec<Column>>,
    unverified: bool,
    ambiguous: bool,
    free: usize,
    order: u32,
}

/// 節の数（窓）を、子を左から順にたどった順に集める（条件の中は見ない）
fn nums(e: &Expr, out: &mut Vec<f64>) {
    if let Expr::Num(v) = e {
        out.push(*v);
        return;
    }
    for c in children(e) {
        nums(c, out);
    }
}

/// 段の窓（穴でない子の中の数）
fn windows((node, hole): (&Expr, usize)) -> Vec<f64> {
    let mut out = Vec::new();
    for (i, c) in children(node).into_iter().enumerate() {
        if i != hole {
            nums(c, &mut out);
        }
    }
    out
}

/// 子を `f(番号, 子)` に置き換えた節（番号は [`children`] と同じ順）
fn map_children(node: &Expr, f: &mut dyn FnMut(usize, &Expr) -> Expr) -> Expr {
    fn all(args: &[Expr], f: &mut dyn FnMut(usize, &Expr) -> Expr) -> Vec<Expr> {
        args.iter().enumerate().map(|(i, a)| f(i, a)).collect()
    }
    match node {
        Expr::Neg(a) => Expr::Neg(Box::new(f(0, a))),
        Expr::Bin(o, a, b) => {
            let a = f(0, a);
            Expr::Bin(*o, Box::new(a), Box::new(f(1, b)))
        }
        Expr::Call(g, args) => Expr::Call(*g, all(args, f)),
        Expr::Tuple(args) => Expr::Tuple(all(args, f)),
        Expr::List(args, from) => Expr::List(all(args, f), from.clone()),
        Expr::Apply { name, primes, args } => Expr::Apply { name: name.clone(), primes: *primes, args: all(args, f) },
        Expr::Op { op, args } => Expr::Op { op: op.clone(), args: all(args, f) },
        Expr::Matrix { rows, cols, items } => Expr::Matrix { rows: *rows, cols: *cols, items: all(items, f) },
        Expr::Index { name, index } => Expr::Index { name: name.clone(), index: Box::new(f(0, index)) },
        Expr::Binder { op, var, args, body } => {
            let new_args = all(args, f);
            let new_body = f(args.len(), body);
            Expr::Binder { op: op.clone(), var: var.clone(), args: new_args, body: Box::new(new_body) }
        }
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) | Expr::Prime { .. } | Expr::Cond(_) | Expr::Text(_) => node.clone(),
    }
}

/// 数を `f(数)` に置き換えた式（[`nums`] と同じ順）
fn map_nums(e: &Expr, f: &mut dyn FnMut(f64) -> Expr) -> Expr {
    match e {
        Expr::Num(v) => f(*v),
        Expr::Cond(_) => e.clone(),
        _ => map_children(e, &mut |_, c| map_nums(c, f)),
    }
}

/// 段の節の、穴を `inner` に、窓を `wins` に置き換えたもの
fn rebuild((node, hole): (&Expr, usize), inner: Expr, wins: &[Expr]) -> Expr {
    let mut inner = Some(inner);
    let mut k = 0;
    map_children(node, &mut |i, c| {
        if i == hole {
            inner.take().unwrap_or(Expr::Num(f64::NAN))
        } else {
            map_nums(c, &mut |v| {
                let e = wins.get(k).cloned().unwrap_or(Expr::Num(v));
                k += 1;
                e
            })
        }
    })
}

/// 穴でない子が数と定数（と、それの四則・関数）だけの段（前置きにまとめてよい）
fn constant_step((node, hole): (&Expr, usize)) -> bool {
    fn constant(e: &Expr) -> bool {
        match e {
            Expr::Num(_) | Expr::Const(_) => true,
            Expr::Neg(_) | Expr::Bin(..) | Expr::Call(..) => children(e).into_iter().all(constant),
            _ => false,
        }
    }
    matches!(node, Expr::Neg(_) | Expr::Bin(..) | Expr::Call(..)) && children(node).into_iter().enumerate().all(|(i, c)| i == hole || constant(c))
}

/// … の位置の演算の単位元（和の項 0、積の因子・分母・指数 1）。関数の引数などは無し
fn identity(node: &Expr, hole: usize) -> Option<f64> {
    match node {
        Expr::Bin(BinOp::Add | BinOp::Sub, ..) => Some(0.0),
        Expr::Bin(BinOp::Mul | BinOp::Div, ..) => Some(1.0),
        Expr::Bin(BinOp::Pow, ..) if hole == 1 => Some(1.0),
        _ => None,
    }
}

/// 前に項の無い鎖（`⋯x`）から … を除いた式（種）
fn drop_dots(e: &Expr) -> Expr {
    match e {
        Expr::Bin(op, a, b) if is_ellipsis(a) => match op {
            BinOp::Add | BinOp::Mul => (**b).clone(),
            BinOp::Sub => Expr::Neg(b.clone()),
            BinOp::Div => Expr::Bin(BinOp::Div, Box::new(Expr::Num(1.0)), b.clone()),
            BinOp::Pow => Expr::Num(f64::NAN),
        },
        Expr::Bin(op, a, b) => Expr::Bin(*op, Box::new(drop_dots(a)), b.clone()),
        _ => e.clone(),
    }
}

/// 窓の値の並びの読み方
fn fit_column(values: &[f64]) -> Option<Fitted> {
    if values.iter().all(|v| v.to_bits() == values[0].to_bits()) {
        return Some(Fitted { column: Column::Fixed, unverified: false, ambiguous: false });
    }
    let qs: Vec<Q> = values.iter().map(|&v| Q::from_f64(v)).collect::<Option<_>>()?;
    if let [a, b] = qs.as_slice() {
        // 周期が 2 回なら等差（確かめの値は無い）
        let d = b.sub(*a)?;
        return Some(Fitted { column: Column::Rule(Family::Arith { a: *a, d }), unverified: true, ambiguous: false });
    }
    let families = fit(&qs, 0, 0);
    let best = families.first()?.clone();
    let from = qs.len() as i64;
    let next = best.next(from, 5);
    let ambiguous = families[1..]
        .iter()
        .any(|f| f.key() == best.key() && f.next(from, 5).iter().zip(&next).any(|(x, y)| !close(*x, *y)));
    Some(Fitted { column: Column::Rule(best), unverified: false, ambiguous })
}

fn list_text(values: &[f64]) -> String {
    values.iter().map(|v| show::plain(&Expr::Num(*v))).collect::<Vec<_>>().join(", ")
}

/// 道 `steps`（根から … の親まで。`⋯x` なら鎖の根の親まで）の読み方の候補。読めない窓の並びがあれば、その誤りの文
fn candidates(steps: &[(&Expr, usize)]) -> (Vec<Candidate>, Option<String>) {
    let n = steps.len();
    let wins: Vec<Vec<f64>> = steps.iter().map(|&s| windows(s)).collect();
    let mut out = Vec::new();
    let mut failure = None;
    for s in 0..n {
        for p in 1..=4 {
            if n - s < 2 * p || !(s + p..n).all(|i| same_step(steps[i], steps[i - p], false)) {
                continue;
            }
            let (c, r) = ((n - s) / p, (n - s) % p);
            let mut cand = Candidate { s, p, columns: Vec::new(), unverified: false, ambiguous: false, free: 0, order: 0 };
            let mut ok = true;
            'steps: for t in 0..p {
                let mut cols = Vec::new();
                for l in 0..wins[s + t].len() {
                    let mut values: Vec<f64> = (0..c).map(|i| wins[s + i * p + t][l]).collect();
                    if t < r {
                        values.push(wins[s + c * p + t][l]);
                    }
                    let Some(fitted) = fit_column(&values) else {
                        failure.get_or_insert_with(|| format!("入れ子の中の数 {}, … の規則を読み取れません", list_text(&values)));
                        ok = false;
                        break 'steps;
                    };
                    if fitted.ambiguous {
                        failure.get_or_insert_with(|| format!("入れ子の中の数 {}, … の規則が 1 つに決まりません（もう 1 段書いてください）", list_text(&values)));
                    }
                    cand.unverified |= fitted.unverified;
                    cand.ambiguous |= fitted.ambiguous;
                    if let Column::Rule(f) = &fitted.column {
                        let (free, order) = f.key();
                        cand.free += free;
                        cand.order += order;
                    }
                    cols.push(fitted.column);
                }
                cand.columns.push(cols);
            }
            if ok {
                out.push(cand);
            }
        }
    }
    (out, failure)
}

/// 段の窓の式（周期の中の段 `t`。決まった数は書いた数のまま、族は周期の番号 `#j`（1 から）の式）
fn window_exprs(cand: &Candidate, t: usize, written: &[f64]) -> Vec<Expr> {
    let j = Expr::Var(INDEX.into());
    cand.columns[t]
        .iter()
        .zip(written)
        .map(|(col, &v)| match col {
            Column::Fixed => Expr::Num(v),
            Column::Rule(f) => f.expr(Index { a: 1, b: -1 }, &j),
        })
        .collect()
}

/// 入れ子の … を読み取り、置き換える節と、置き換えた先（`@seqlim(m, ∞) #nest(m, 文脈, 種, 前置き, 確かめ)`）を返す。
/// `nest_end` は道のうち入れ子の段の数（`⋯x` の鎖の根より上）
pub(super) fn read(path: &Path<'_>, nest_end: usize) -> Result<(*const Expr, Expr), String> {
    let steps = &path[..nest_end];
    let n = steps.len();
    let (mut cands, failure) = candidates(steps);
    cands.sort_by_key(|c| (c.ambiguous, c.unverified, c.free, c.order, c.s, c.p));
    let Some(cand) = cands.into_iter().next() else { return Err(failure.unwrap_or_else(|| SHORT.into())) };
    if cand.ambiguous {
        return Err(failure.unwrap_or_else(|| SHORT.into()));
    }
    let (s, p) = (cand.s, cand.p);
    // 切れた周期の段の数
    let r = (n - s) % p;
    // 前置き: 周期の上の、数と定数だけの段
    let mut top = s;
    while top > 0 && constant_step(steps[top - 1]) {
        top -= 1;
    }
    let root = steps[top].0;
    if super::count(root) != 1 {
        return Err(CROWDED.into());
    }
    let hole = || Expr::Var(HOLE.into());
    // 文脈 C_j(T): 周期の段を内側から合成
    let template = |t: usize, inner: Expr| rebuild(steps[s + t], inner, &window_exprs(&cand, t, &windows(steps[s + t])));
    let mut context = hole();
    for t in (0..p).rev() {
        context = template(t, context);
    }
    // 種: … を単位元に（⋯x なら … を除いた式）して、切れた周期の残りを計算する
    let (inner, check) = if nest_end < path.len() {
        let chain = path[nest_end].0;
        (if chain_family(chain).is_some() { drop_dots(chain) } else { Expr::Num(0.0) }, false)
    } else {
        let (parent, at) = steps[n - 1];
        match identity(parent, at) {
            Some(v) => (Expr::Num(v), false),
            None => (Expr::Num(0.0), true),
        }
    };
    let mut seed = inner;
    for t in (0..r).rev() {
        seed = template(t, seed);
    }
    // 前置き P(T)
    let mut prefix = hole();
    for k in (top..s).rev() {
        prefix = rebuild(steps[k], prefix, &[]);
    }
    let progressive = context.uses_var(INDEX) || seed.uses_var(INDEX);
    // 段の数の文字は、式に使われていない名前（スライダーの m と取り違えない）
    let mut used = Vec::new();
    for e in [&context, &seed, &prefix] {
        e.collect_vars(&mut used);
    }
    let m = free_name(&used, &["m", "n", "N", "M", "l"]);
    record(reading(&context, &seed, &prefix, top < s, &used, Shape::Nest { prefix: s - top, period: p, progressive }));
    let body = Expr::Op { op: OP.into(), args: vec![Expr::Var(m.clone()), context, seed, prefix, Expr::Num(if check { 1.0 } else { 0.0 })] };
    Ok((root as *const Expr, Expr::Binder { op: "seqlim".into(), var: m, args: vec![Expr::Num(f64::INFINITY)], body: Box::new(body) }))
}

/// 読み方の文: B は「$T = F(T)$（種 t₀）」、C は「$T_k = C_k(T_{k+1})$（$k = 1, 2, 3, \ldots$）（種 t₀）」。前置きがあれば先に $P(T)$
pub(super) fn reading(context: &Expr, seed: &Expr, prefix: &Expr, has_prefix: bool, used: &[String], shape: Shape) -> Reading {
    let progressive = matches!(shape, Shape::Nest { progressive: true, .. });
    let t = free_name(used, &["T", "S", "U", "W"]);
    let k = free_name(used, &["k", "j", "i", "n"]);
    let index = |e: Expr| Expr::Index { name: t.clone(), index: Box::new(e) };
    let var_k = Expr::Var(k.clone());
    let (inner, outer) = if progressive {
        (index(Expr::Bin(BinOp::Add, Box::new(var_k.clone()), Box::new(Expr::Num(1.0)))), index(Expr::Num(1.0)))
    } else {
        (Expr::Var(t.clone()), Expr::Var(t.clone()))
    };
    let at = |e: &Expr, hole: &Expr| e.substitute(&|name| match name {
        HOLE => Some(hole.clone()),
        INDEX => Some(var_k.clone()),
        _ => None,
    });
    let mut latex = String::new();
    if has_prefix {
        latex += &format!("{},\\quad ", show::tex(&at(prefix, &outer)));
    }
    if progressive {
        latex += &format!("{}={}\\quad\\left({k}=1,2,3,\\ldots\\right)", show::tex(&index(var_k.clone())), show::tex(&at(context, &inner)));
    } else {
        latex += &format!("{t}={}", show::tex(&at(context, &inner)));
    }
    // 種（周期の番号で変わる種は書かない）
    if !seed.uses_var(INDEX) {
        latex += &match const_value(seed) {
            Some(v) => format!("\\quad\\text{{（種 {}）}}", show::plain(&Expr::Num(v))),
            None => format!("\\quad\\text{{（種 }}{}\\text{{）}}", show::tex(seed)),
        };
    }
    let rewritten = if has_prefix || progressive { String::new() } else { recurrence(context, seed, used, at) };
    Reading { shape, latex, rewritten }
}

/// 座標を表す文字（これを使う入れ子は数列の行にできない。x の関数の入れ子）
const COORDINATES: [&str; 9] = ["x", "y", "z", "t", "u", "v", "w", "r", "θ"];

/// 明示の書き方（D7）: 自分に似た入れ子は漸化式 `a_{n+1} = F(a_n)`・初項 `a_0 = 種`・`\lim a_n` の 3 行（改行で区切る。
/// 番号が進む入れ子・前置きのある入れ子・座標を使う入れ子は空）
fn recurrence(context: &Expr, seed: &Expr, used: &[String], at: impl Fn(&Expr, &Expr) -> Expr) -> String {
    let mut vars = Vec::new();
    context.collect_vars(&mut vars);
    seed.collect_vars(&mut vars);
    if vars.iter().any(|v| COORDINATES.contains(&v.as_str())) {
        return String::new();
    }
    let a = free_name(used, &["a", "b", "c", "u"]);
    let n = free_name(used, &["n", "m", "j", "i"]);
    let term = |index: Expr| Expr::Index { name: a.clone(), index: Box::new(index) };
    let var_n = Expr::Var(n.clone());
    let next = Expr::Bin(BinOp::Add, Box::new(var_n.clone()), Box::new(Expr::Num(1.0)));
    format!(
        "{}={}\n{}={}\n\\lim_{{{n}\\to\\infty}}{}",
        show::tex(&term(next)),
        show::tex(&at(context, &term(var_n.clone()))),
        show::tex(&term(Expr::Num(0.0))),
        const_value(seed).map_or_else(|| show::tex(seed), |v| show::tex(&Expr::Num(v))),
        show::tex(&term(var_n)),
    )
}
