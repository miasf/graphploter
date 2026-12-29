//! ばらつく曲線 $y = f(x, X)$ の、分位の帯と中央値（文書 30 の DF2）と、乱数と座標の混ざった量の分位
//! $\operatorname{median}(X^2 x)$（`spread.rs` の `level` が呼ぶ [`quantile`]）。
//!
//! # 分位の決め方は 2 つ
//!
//! - **正確** [`exact`]: 乱数の節の 1 次式 $r(x) + \sum c_k(x) N_k$ で、節が 1 つか、全部が正規分布のとき。係数と、正規分布の母数は
//!   $x$ の式でよい。$c(x) < 0$ では、割合 $p$ と $1 - p$ が入れ替わる
//! - **標本** [`Pointwise`]: $x$ を決めるたびに、標本の全部の値を並べ替えて分位を取る。乱数だけの部分は先に列にしておく。
//!   式の中では、番号で引く関数 `Func::RandAt` の種類 [`POINT`]
//!
//! どちらでも、値の無い標本（$\sqrt{\ }$ の中が負など）が 1 つでもある $x$ では、分位を決めない（黙って除くと、別の量の分位になる）
//!
//! # 行
//!
//! `y = …`・`f(x) = …` の行の ⚙ `bands` を入れると、[`decorate`] が今までの絵（標本 1 本の曲線）に重ねる。
//! 帯は $x$ ごとの範囲で、曲線が丸ごと入る確率ではない（説明にいつも出す）。
//! ⚙ の鍵: `bandsFrom`・`bandsTo`（割合 %。5 と 95）・`bandsPaths`（ほかの標本の曲線の本数。4）・`n`（標本の数）。
//! 標本からの計算は、粗い目盛りの $x$ から順に細かくし、時間が来たら、そこまでの点で描く。テストは `core/tests/view_joint.rs`

use std::cell::RefCell;
use std::rc::Rc;

use fieldnum::spread as core;

use super::random::{self, bin, call, constant, num, rand_node, Table, FROM_TABLE};
use super::spread::LEVEL;
use super::{Row, Shaped};
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Rel};
use crate::scene::{Layer, Role, Scene, BREAK, P3};
use crate::timing::{self, count_text};

/// 点ごとの分位: [`POINT`], 表の番号, 割合 p, 座標 4 つまで
pub(super) const POINT: usize = 15;
/// 命令の中に書ける座標の数
const COORDS: usize = 4;
/// 帯を描く横の点の数（標本から決める帯は、動かしている間は 1/4）
const ACROSS: usize = 480;
/// ほかの標本の曲線の本数（⚙ の `bandsPaths`）
const PATHS: f64 = 4.0;

// ---------------------------------------------------------------------------
// 点ごとの分位（標本）
// ---------------------------------------------------------------------------

/// 点ごとの分位: 乱数だけの部分の列と、列・座標の順の変数の式
pub(super) struct Pointwise {
    columns: Vec<Vec<f64>>,
    part: Program,
    /// 最後の座標での、並べた値（同じ所の別の割合を続けて引くことが多い）
    last: RefCell<Option<(Vec<f64>, Rc<Vec<f64>>)>>,
}

impl Pointwise {
    fn new(part: &Expr, free: &[String], params: &Params, n: usize) -> Result<(Pointwise, usize), String> {
        let (atoms, mut progs) = random::parted(std::slice::from_ref(part), free, params)?;
        let (columns, done) = random::columns(&atoms, params, n)?;
        Ok((Pointwise { columns: columns.to_vec(), part: progs.remove(0), last: RefCell::new(None) }, done))
    }

    /// 座標 `coords` での、小さい順の値（値の無い標本があれば空）
    fn sorted(&self, coords: &[f64]) -> Rc<Vec<f64>> {
        let used = &coords[..self.part.vars().len() - self.columns.len()];
        if let Some((at, v)) = &*self.last.borrow() {
            if at == used {
                return v.clone();
            }
        }
        let n = self.columns.first().map_or(0, Vec::len);
        let fixed: Vec<Vec<f64>> = used.iter().map(|&c| vec![c; n]).collect();
        let inputs: Vec<&[f64]> = self.columns.iter().chain(&fixed).map(Vec::as_slice).collect();
        let mut out = vec![0.0; n];
        self.part.eval_batch_real(&inputs, &mut out);
        if out.iter().any(|v| !v.is_finite()) {
            out.clear();
        }
        out.sort_unstable_by(f64::total_cmp);
        let out = Rc::new(out);
        *self.last.borrow_mut() = Some((used.to_vec(), out.clone()));
        out
    }
}

/// 命令 `Func::RandAt`（種類 [`POINT`]）の値。`v` は割合 p と座標
pub(super) fn level_at(id: u64, v: &[f64]) -> f64 {
    match random::table(id).as_deref() {
        Some(Table::Levels(t)) => core::quantile(&t.sorted(&v[1..]), v[0]),
        _ => f64::NAN,
    }
}

/// 乱数と座標の混ざった量か（$X^2 x$。足し算 $X^2 + x$ は、`spread.rs` が乱数だけの部分の分位にする）
pub(super) fn mixed(part: &Expr, params: &Params) -> bool {
    !random::free_vars(part, params).is_empty() && random::linear(part, params, &|e| random::random(e) && random::free_vars(e, params).is_empty()).is_none()
}

/// 混ざった量の `p` 分位の式
pub(super) fn quantile(part: &Expr, p: &Expr, params: &Params, what: &str) -> Result<Expr, String> {
    if let Some(e) = exact(part, p, params) {
        crate::expand::add_note("正確な値です（標本でなく、分布の式から）");
        return Ok(e);
    }
    let free = random::free_vars(part, params);
    if free.len() > COORDS {
        return Err(format!("{what} の相手の文字が多すぎます（{}）。乱数とスライダーのほかは {COORDS} つまでです", free.join("・")));
    }
    let n = random::count(random::PER_POINT);
    let id = random::table_of(&timing::digest(&[&"levels", &n, &random::print_of(&[part], params)]), || Ok(Table::Levels(Pointwise::new(part, &free, params, n)?.0)))?;
    crate::expand::add_note(&format!("点ごとに標本 {} 個の分位", count_text(n as f64)));
    Ok(rand_node([num(POINT as f64), num(id as f64), p.clone()].into_iter().chain(free.into_iter().map(Expr::Var)).collect()))
}

// ---------------------------------------------------------------------------
// 正確な分位
// ---------------------------------------------------------------------------

/// 1 次式 rest + Σ c·節（rest と係数 c は、乱数の入らない式）
struct Affine {
    rest: Expr,
    terms: Vec<(Expr, Expr)>,
}

fn add(a: Expr, b: Expr) -> Expr {
    if a == num(0.0) { b } else if b == num(0.0) { a } else { bin(BinOp::Add, a, b) }
}

fn mul(a: Expr, b: Expr) -> Expr {
    match (&a, &b) {
        (Expr::Num(x), Expr::Num(y)) => num(x * y),
        (Expr::Num(one), _) if *one == 1.0 => b,
        (_, Expr::Num(one)) if *one == 1.0 => a,
        _ => bin(BinOp::Mul, a, b),
    }
}

/// 乱数の節か: 種類は分布か表、番号と標本の列は決まっている（母数 a, b は座標の式でもよい）
fn is_node(e: &Expr) -> bool {
    let Expr::Call(Func::RandAt, args) = e else { return false };
    matches!(args[0], Expr::Num(k) if k as usize <= FROM_TABLE)
        && !args[1..3].iter().any(random::random)
        && args[3..6].iter().all(|a| matches!(a, Expr::Num(_)))
        && matches!(&args[6], Expr::Var(v) if random::is_sample(v))
}

fn affine(e: &Expr) -> Option<Affine> {
    if !random::random(e) {
        return Some(Affine { rest: e.clone(), terms: Vec::new() });
    }
    if is_node(e) {
        return Some(Affine { rest: num(0.0), terms: vec![(e.clone(), num(1.0))] });
    }
    let scaled = |a: Affine, by: &dyn Fn(Expr) -> Expr| Affine { rest: if a.rest == num(0.0) { a.rest } else { by(a.rest) }, terms: a.terms.into_iter().map(|(n, c)| (n, by(c))).collect() };
    match e {
        Expr::Neg(a) => Some(scaled(affine(a)?, &|c| mul(num(-1.0), c))),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let (mut l, mut r) = (affine(a)?, affine(b)?);
            if *op == BinOp::Sub {
                r = scaled(r, &|c| mul(num(-1.0), c));
            }
            for (n, c) in r.terms {
                match l.terms.iter_mut().find(|t| t.0 == n) {
                    Some(t) => t.1 = add(t.1.clone(), c),
                    None => l.terms.push((n, c)),
                }
            }
            l.rest = add(l.rest, r.rest);
            Some(l)
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let (c, l) = if random::random(a) { (b, a) } else { (a, b) };
            if random::random(c) {
                return None;
            }
            Some(scaled(affine(l)?, &|d| mul((**c).clone(), d)))
        }
        Expr::Bin(BinOp::Div, a, b) if !random::random(b) => Some(scaled(affine(a)?, &|d| bin(BinOp::Div, d, (**b).clone()))),
        _ => None,
    }
}

/// 分布の分かる量の `p` 分位の式（分からなければ `None`）
fn exact(e: &Expr, p: &Expr, params: &Params) -> Option<Expr> {
    let l = affine(e)?;
    let parts: Vec<(usize, &Expr, &Expr, &Expr)> = l
        .terms
        .iter()
        .map(|(n, c)| match n {
            Expr::Call(_, args) => match &args[0] {
                Expr::Num(k) => (*k as usize, &args[1], &args[2], c),
                _ => (usize::MAX, &args[1], &args[2], c),
            },
            _ => (usize::MAX, n, n, c),
        })
        .collect();
    let level = |kind: usize, a: Expr, b: Expr, p: Expr| {
        let node = rand_node(vec![num(LEVEL as f64), num(kind as f64), a, b, p]);
        constant(&node, params).map_or(node, num)
    };
    let shift = |e: Expr| add(l.rest.clone(), e);
    // 正規分布だけの 1 次式は、平均 Σ c·a・分散 Σ c²·b の正規分布
    if !parts.is_empty() && parts.iter().all(|q| q.0 == 0) {
        let mean = parts.iter().fold(num(0.0), |s, (_, a, _, c)| if **a == num(0.0) { s } else { add(s, mul((*c).clone(), (*a).clone())) });
        let var = parts.iter().fold(num(0.0), |s, (_, _, b, c)| add(s, mul(mul((*c).clone(), (*c).clone()), (*b).clone())));
        let z = level(0, num(0.0), num(1.0), p.clone());
        return Some(shift(add(mean, mul(call(Func::Sqrt, vec![var]), z))));
    }
    let [(kind, a, b, c)] = parts.as_slice() else { return None };
    // 母数が座標で変わる分布は、標本から（分位の微分の式が、母数の動きを見ないため）
    if *kind > FROM_TABLE || ![a, b].iter().all(|v| matches!(v, Expr::Num(_))) {
        return None;
    }
    let up = level(*kind, (*a).clone(), (*b).clone(), p.clone());
    let down = level(*kind, (*a).clone(), (*b).clone(), bin(BinOp::Sub, num(1.0), p.clone()));
    // 係数の符号で、割合の向きが替わる
    Some(shift(match constant(c, params) {
        Some(v) => mul(num(v), if v >= 0.0 { up } else { down }),
        None => random::when((*c).clone(), mul((*c).clone(), up), mul((*c).clone(), down)),
    }))
}

// ---------------------------------------------------------------------------
// 帯
// ---------------------------------------------------------------------------

/// 帯の下の端・中央値・上の端の、横の点ごとの値
struct Band {
    xs: Vec<f64>,
    ys: [Vec<f64>; 3],
    /// どうやって決めたか（注に出す）
    how: String,
}

/// 曲線の行に帯を重ねる（`views/mod.rs` の `row` から）。帯を描けないときは、わけを注に出す
pub(super) fn decorate(row: &Row, feature: &str, shaped: Shaped) -> Shaped {
    if feature != "random" || !row.draw || !row.settings.on("bands", false) {
        return shaped;
    }
    let text = match &shaped {
        Shaped::Rewrite(t) => t.clone(),
        Shaped::Over(_) => row.source.to_string(),
        _ => return shaped,
    };
    let mut s = Scene::default();
    match draw(row, &text, &mut s) {
        Ok(true) => {}
        Ok(false) => return shaped,
        Err(e) => s.note(format!("分位の帯: {e}")),
    }
    match shaped {
        Shaped::Over(mut old) => {
            // 前からの絵は点・線・注だけ（標本 1 本の行）。帯の塗りは下、注は後ろ
            old.fills.append(&mut s.fills);
            old.lines.append(&mut s.lines);
            old.points.append(&mut s.points);
            old.notes.append(&mut s.notes);
            Shaped::Over(old)
        }
        _ => Shaped::Recast(text, s),
    }
}

fn draw(row: &Row, text: &str, s: &mut Scene) -> Result<bool, String> {
    let Ok(chains) = crate::parser::parse_system_with(text, &crate::expand::names()) else { return Ok(false) };
    let [chain] = chains.as_slice() else { return Ok(false) };
    let ([Rel::Eq], [left, body]) = (chain.rels.as_slice(), chain.exprs.as_slice()) else { return Ok(false) };
    let var = match left {
        Expr::Var(y) if y == "y" => "x".to_string(),
        Expr::Apply { args, primes: 0, .. } => match args.as_slice() {
            [Expr::Var(v)] => v.clone(),
            _ => return Ok(false),
        },
        _ => return Ok(false),
    };
    if !row.flat {
        return Err("2D 表示にすると描きます".into());
    }
    let (from, to) = (row.settings.number("bandsFrom", 5.0), row.settings.number("bandsTo", 95.0));
    if !(0.0..=100.0).contains(&from) || !(0.0..=100.0).contains(&to) {
        return Err("割合は 0 % から 100 % の間にしてください".into());
    }
    let (from, to) = (from.min(to), from.max(to));
    let e = random::all(|| crate::expand::expand(body, row.params)).map_err(random::explain)?;
    if matches!(e, Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. }) {
        return Err("値が 1 つの曲線だけに描けます".into());
    }
    if let Some(v) = random::free_vars(&e, row.params).iter().find(|v| **v != var) {
        return Err(format!("{v} の値が決まっていないので描けません"));
    }
    if !random::random(&e) {
        return Err("この曲線には乱数が入っていないので、どの標本でも同じ曲線です".into());
    }
    let shares = [from / 100.0, 0.5, to / 100.0];
    let band = band(row, &e, &var, &shares)?;
    layers(row, s, &band, &format!("{}〜{} %", random::short(from), random::short(to)));
    // 何本かの標本経路（⚙「重ねる本数」を使っていれば、そちらが描いている）
    let paths = row.settings.number("bandsPaths", PATHS).max(0.0).floor() as u64;
    if paths > 0 && row.settings.number("copies", 1.0) < 2.0 {
        let first = row.settings.number("sample", 1.0).max(1.0).floor() as u64;
        if let Some((points, drawn, _)) = random::copy_curves(row, &chains, first, paths + 1) {
            s.line(Layer::new(Role::Aux, &points).named(&format!("ほかの標本 {drawn} 本")));
        }
    }
    s.note(format!(
        "帯は、x ごとに見た値の {} %〜{} % の範囲（真ん中の線は中央値）。{}",
        random::short(from), random::short(to), band.how
    ));
    s.note(format!("1 点ごとの範囲なので、1 本の曲線が丸ごと帯に入る確率が {} % という意味ではありません", random::short(to - from)));
    if band.ys.iter().any(|y| y.iter().any(|v| !v.is_finite())) {
        s.note("値の無い標本がある x や、端が無限に遠い割合では、帯を描きません");
    }
    Ok(true)
}

fn band(row: &Row, e: &Expr, var: &str, shares: &[f64; 3]) -> Result<Band, String> {
    let formulas: Option<Vec<Expr>> = shares.iter().map(|p| exact(e, &num(*p), row.params)).collect();
    let across = if row.coarse && formulas.is_none() { ACROSS / 4 } else { ACROSS };
    let xs = crate::log_axes::spread(row.view[0], row.view[1], across);
    if let Some(f) = formulas {
        let mut ys = [vec![0.0; xs.len()], vec![0.0; xs.len()], vec![0.0; xs.len()]];
        for (f, y) in f.iter().zip(&mut ys) {
            row.compile(f, &[var])?.eval_batch_real(&[&xs], y);
        }
        return Ok(Band { xs, ys, how: "正確な値です（標本でなく、分布の式から）".into() });
    }
    let n = random::count(random::COUNTED);
    let (table, n) = Pointwise::new(e, std::slice::from_ref(&var.to_string()), row.params, n)?;
    // 粗い目盛りから順に。時間が来たら、できた所までの点で描く
    let mut order: Vec<usize> = Vec::with_capacity(xs.len());
    let mut step = 32;
    while step > 0 {
        order.extend((0..xs.len()).filter(|k| k % step == 0 && (step == 32 || k % (2 * step) != 0)));
        step /= 2;
    }
    let key = timing::digest(&[&"band", &n, &xs, shares, &random::print_of(&[e], row.params)]);
    let mut done: Vec<[f64; 3]> = match timing::resume::<Vec<[f64; 3]>>(&key) {
        timing::Resumed::Done(v) | timing::Resumed::Paused(v) => v,
        timing::Resumed::Continue(v) => {
            let mut v = v.unwrap_or_default();
            let job = timing::job();
            while v.len() < order.len() {
                let sorted = table.sorted(&[xs[order[v.len()]]]);
                v.push(shares.map(|p| core::quantile(&sorted, p)));
                // 初めの目盛りだけは最後まで
                if v.len() >= 1 + across / 32 && job.out_of_time() {
                    break;
                }
            }
            v
        }
    };
    let whole = done.len() == order.len();
    timing::save(&key, done.clone(), whole);
    if !whole {
        timing::note_unfinished(&format!("帯の x の点 {} 個まで", count_text(done.len() as f64)));
    }
    let mut at: Vec<(usize, [f64; 3])> = order.into_iter().zip(done.drain(..)).collect();
    at.sort_by_key(|a| a.0);
    Ok(Band {
        xs: at.iter().map(|a| xs[a.0]).collect(),
        ys: [0, 1, 2].map(|k| at.iter().map(|a| a.1[k]).collect()),
        how: format!("標本 {} 個から", count_text(n as f64)),
    })
}

fn layers(row: &Row, s: &mut Scene, b: &Band, share: &str) {
    let put = |k: usize, line: usize| row.place(&[b.xs[k], b.ys[line][k]]);
    let there = |k: usize| b.ys.iter().all(|y| y[k].is_finite());
    let fill: Vec<P3> = (1..b.xs.len())
        .filter(|&k| there(k - 1) && there(k))
        .flat_map(|k| [put(k - 1, 0), put(k, 0), put(k, 2), put(k - 1, 0), put(k, 2), put(k - 1, 2)])
        .collect();
    s.fill(Layer::new(Role::Main, &fill).named(&format!("x ごとの {share}")));
    let line = |j: usize| -> Vec<P3> { (0..b.xs.len()).map(|k| if b.ys[j][k].is_finite() { put(k, j) } else { BREAK }).collect() };
    for j in [0, 2] {
        s.line(Layer::new(Role::Aux, &line(j)));
    }
    s.line(Layer::new(Role::Result, &line(1)).named("x ごとの中央値"));
}
