//! 判別式の影: $z$ の方程式 $P(z;x,y)=0$（係数が $x,y$ の式）の行で、$(x,y)$ の平面に、根が重なる所と、根が無限遠へ逃げる所を描く。
//!
//! 自分の行は持たない。式の下のボタン「根が重なる所」（⚙ の `fold`）を入れると、`views/mod.rs` の `row` が [`attach`] を呼ぶ。
//!
//! - 重なる所: $\operatorname{disc}_zP=0$（2 次なら $b^2-4ac=0$）。逃げる所: 先頭の係数 $a=0$。別の色の線
//! - 係数がどれも実数なら、線で分かれた所ごとに実の根の数を塗り分ける。3D では、影の線の真上（真下）の、面の折り返す線も描く
//! - 係数に複素数があれば、0 になる条件は実部と虚部の 2 つなので、ふつうは点になる（線になるときは線）
//! - 判別式が 0 に触れるだけで符号の変わらない所（$z^2+2xz+x^2-y^2$ の $y=0$）も、格子の線ごとの底を細かく探して線にする
//! - 係数が有理数の多項式なら、判別式を式のまま計算して文に書き、点が線の上かも厳密に決める。ほかは数値の近似と書く
//!
//! ⚙ の鍵: `fold`（入り切り）・`foldx`・`foldy`（根を調べる点。図の丸い点をつかむと変わる）。テストは `core/tests/view_root_shadow.rs`

use super::amoebas::{complex, num};
use super::{Row, Shaped, DEPTH};
use crate::eval::Program;
use crate::exact::mpoly::MPoly;
use crate::exact::num::{rat_of_literal, Rat};
use crate::parser::{BinOp, Expr};
use crate::scene::{InputPoint, Label, Layer, Role, Scene, Write, BREAK, P3};
use num_complex::Complex64 as C;
use std::cell::RefCell;

/// 宣言 z ∈ ℂ の下の行を書き直した文
const MARK: &str = "@rootshadow(0)";

thread_local! {
    /// 書き直した行の元の文と、書き直さなければ出た誤り
    static HELD: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
}

const AT: [&str; 2] = ["foldx", "foldy"];
const ZERO: C = C::new(0.0, 0.0);

pub(super) fn wanted(row: &Row) -> bool {
    row.draw && DEPTH.with(|d| d.get()) == 0 && row.settings.on("fold", false)
}

/// 宣言の書き直しが「x は宣言に入っていません」と断った行 `given` が、複素数の文字の方程式で、係数に x か y があれば、書き直した文
pub(crate) fn declared(src: &str, given: Option<&String>, why: &str) -> Option<String> {
    let given = given?;
    let first = super::split_outside(given, ',')?.into_iter().next()?.text;
    if first.matches('=').count() != 1 || first.contains(['<', '>', '∈', '∣', '⦃', '@', '\'', '∀', '∃', '⇒', '⇔', '≠']) {
        return None;
    }
    let lines: Vec<&str> = src.lines().chain(std::iter::once(given.as_str())).collect();
    let (complex, _) = super::braids::declared(&lines);
    let names = crate::generic::Scan::new(&first)?.names();
    let has = |n: &str| names.iter().any(|v| v == n);
    let mut own: Vec<&String> = complex.iter().filter(|n| has(n)).collect();
    own.dedup();
    if complex.iter().any(|n| matches!(n.as_str(), "x" | "y")) || own.len() != 1 || !(has("x") || has("y")) {
        return None;
    }
    HELD.with(|h| *h.borrow_mut() = Some((given.clone(), why.to_string())));
    Some(MARK.into())
}

/// `@rootshadow(0)` の行。z の多項式でなければ、書き直す前の誤り
pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    if row.source != MARK {
        return Ok(Shaped::No);
    }
    let Some((given, why)) = HELD.with(|h| h.borrow().clone()) else { return Ok(Shaped::No) };
    used(row, &given);
    let f = crate::expand::isolated(|| Family::read(row, &given)).map_err(|_| why)?;
    let mut s = picture(row, &f, false)?;
    s.note(format!("{} は複素数、x と y は実数と読みました", f.unknown));
    Ok(Shaped::Scene(s))
}

/// 関数の名前・スライダーを直したら、この行も計算し直す
fn used(row: &Row, given: &str) {
    crate::generic::Scan::new(given).map(|s| s.names()).unwrap_or_default().iter().for_each(|n| crate::expand::note_used(n));
    super::note_sliders(given, row.params);
}

pub(super) fn attach(row: &Row, shaped: Shaped) -> Shaped {
    // もう描いてある
    if row.source == MARK {
        return shaped;
    }
    let given = super::singular::given(row.source).unwrap_or_else(|| row.source.to_string());
    used(row, &given);
    // もとの面が描かれているか（z が複素数の宣言なら、面でない）
    let surface = matches!(shaped, Shaped::No) && given.trim() == row.source;
    let drawn = crate::expand::isolated(|| Family::read(row, &given)).and_then(|f| picture(row, &f, surface));
    match drawn {
        // 3D では、もとの面に重ねる
        Ok(s) if !row.flat && surface => Shaped::Over(Scene { kind: String::new(), ..s }),
        Ok(s) => Shaped::Scene(s),
        Err(why) => match shaped {
            Shaped::No => {
                let mut s = Scene::default();
                s.note(format!("根が重なる所を描けません: {why}"));
                Shaped::Over(s)
            }
            other => other,
        },
    }
}

/// $z$ の多項式の族
struct Family {
    /// 根の文字（画面に出す形）
    unknown: String,
    /// 係数 $a_0,\dots,a_n$ の計算
    coefficients: Vec<Program>,
    /// 係数がどれも実数か
    real: bool,
    /// 有理数の係数の多項式なら、判別式と先頭の係数（文字は x, y の順）
    exact: Option<[MPoly; 2]>,
}

fn names() -> [String; 2] {
    ["x".into(), "y".into()]
}

/// 式を文字 `z` の多項式に（低い次数から。係数の無い次数は None）
fn spread(e: &Expr, z: &str) -> Option<Vec<Option<Expr>>> {
    let bin = |op: BinOp, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
    let sum = |a: Vec<Option<Expr>>, b: Vec<Option<Expr>>, op: BinOp| -> Vec<Option<Expr>> {
        (0..a.len().max(b.len()))
            .map(|k| match (a.get(k).cloned().flatten(), b.get(k).cloned().flatten()) {
                (Some(p), Some(q)) => Some(bin(op, p, q)),
                (None, Some(q)) if op == BinOp::Sub => Some(Expr::Neg(Box::new(q))),
                (p, q) => p.or(q),
            })
            .collect()
    };
    let times = |a: &[Option<Expr>], b: &[Option<Expr>]| -> Vec<Option<Expr>> {
        let mut out: Vec<Option<Expr>> = vec![None; a.len() + b.len() - 1];
        for (i, p) in a.iter().enumerate() {
            for (j, q) in b.iter().enumerate() {
                if let (Some(p), Some(q)) = (p, q) {
                    let one = bin(BinOp::Mul, p.clone(), q.clone());
                    out[i + j] = Some(match out[i + j].take() {
                        Some(s) => bin(BinOp::Add, s, one),
                        None => one,
                    });
                }
            }
        }
        out
    };
    if !e.uses_var(z) {
        return Some(vec![Some(e.clone())]);
    }
    match e {
        Expr::Var(_) => Some(vec![None, Some(Expr::Num(1.0))]),
        Expr::Neg(a) => Some(spread(a, z)?.into_iter().map(|c| c.map(|c| Expr::Neg(Box::new(c)))).collect()),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => Some(sum(spread(a, z)?, spread(b, z)?, *op)),
        Expr::Bin(BinOp::Mul, a, b) => Some(times(&spread(a, z)?, &spread(b, z)?)),
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(z) => Some(spread(a, z)?.into_iter().map(|c| c.map(|c| bin(BinOp::Div, c, (**b).clone()))).collect()),
        Expr::Bin(BinOp::Pow, a, k) => {
            let Expr::Num(k) = **k else { return None };
            if k.fract() != 0.0 || !(0.0..=64.0).contains(&k) {
                return None;
            }
            let base = spread(a, z)?;
            Some((0..k as usize).fold(vec![Some(Expr::Num(1.0))], |s, _| times(&s, &base)))
        }
        _ => None,
    }
}

impl Family {
    fn read(row: &Row, given: &str) -> Result<Family, String> {
        let mut parts = super::split_outside(given, ',').unwrap_or_default().into_iter().map(|a| a.text);
        let first = parts.next().unwrap_or_default();
        if let Some(more) = parts.find(|p| !p.contains('∈')) {
            return Err(format!("条件 {more} の付いた行には、まだ使えません"));
        }
        let sides: Vec<&str> = first.split('=').collect();
        let [l, r] = sides.as_slice() else { return Err("z の方程式 P(z) = 0 の形の行にしてください".into()) };
        let one = |t: &str| -> Result<Expr, String> {
            match row.exprs(t)?.as_slice() {
                [e] => Ok(e.clone()),
                _ => Err("値が数 1 つの等式にしてください".into()),
            }
        };
        let e = Expr::Bin(BinOp::Sub, Box::new(one(l)?), Box::new(one(r)?));
        let mut free = Vec::new();
        e.collect_vars(&mut free);
        free.sort();
        free.dedup();
        free.retain(|v| !row.params.contains_key(v));
        let others: Vec<&String> = free.iter().filter(|v| !matches!(v.as_str(), "x" | "y")).collect();
        let z = match others.as_slice() {
            [z] => (*z).clone(),
            [] => return Err("根の文字がありません（x, y のほかの文字の方程式にしてください）".into()),
            many => return Err(format!("根の文字が 1 つに決まりません（{}）。ほかの文字は、スライダーか x, y の式の行で決めてください", many.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join(", "))),
        };
        if free.len() < 2 {
            return Err("係数が x, y に依らないので、どこでも同じ根です".into());
        }
        let shown = crate::expand::screen_name(&z);
        let list = spread(&e, &z).ok_or_else(|| format!("{shown} の多項式ではないので、根の数が決まりません"))?;
        let list: Vec<Expr> = list.into_iter().map(|c| c.unwrap_or(Expr::Num(0.0))).collect();
        let mut coefficients = list.iter().map(|c| row.compile(c, &["x", "y"])).collect::<Result<Vec<_>, _>>()?;
        // 打ち消して消えた、先頭の係数
        let probe = [(0.6180, 1.3247), (-1.7549, 0.4142), (2.2360, -0.7320), (-0.5671, -1.2020)];
        let at = |p: &Program, q: (f64, f64)| -> C {
            let mut out = [ZERO];
            p.eval_batch(&[&[q.0], &[q.1]], &mut out);
            out[0]
        };
        while coefficients.len() > 1 && probe.iter().all(|q| at(&coefficients[coefficients.len() - 1], *q).norm() < 1e-13) {
            coefficients.pop();
        }
        if coefficients.len() < 3 {
            return Err(format!("{shown} の 1 次以下の方程式なので、重なる根がありません"));
        }
        let real = coefficients.iter().all(|p| probe.iter().all(|q| at(p, *q).im == 0.0));
        let exact = row.params.iter().all(|(n, v)| v.im == 0.0 && v.re.is_finite() || !e.uses_var(n)).then(|| {
            let e = e.substitute(&|v| row.params.get(v).map(|x| Expr::Num(x.re)));
            let (disc, lead) = crate::textbook::resultants::family(&e, &[z.clone(), "x".into(), "y".into()], 0)?;
            let drop = |p: MPoly| MPoly { n: 2, t: p.t.into_iter().map(|(k, c)| (k[1..].to_vec(), c)).collect() };
            Some([drop(disc), drop(lead)])
        });
        Ok(Family { unknown: shown, coefficients, real, exact: exact.flatten() })
    }

    fn degree(&self) -> usize {
        self.coefficients.len() - 1
    }

    /// 点での係数（低い次数から）
    fn at(&self, x: f64, y: f64) -> Vec<C> {
        self.coefficients
            .iter()
            .map(|p| {
                let mut out = [ZERO];
                p.eval_batch(&[&[x], &[y]], &mut out);
                out[0]
            })
            .collect()
    }

    fn lead(&self, x: f64, y: f64) -> C {
        let mut out = [ZERO];
        self.coefficients[self.degree()].eval_batch(&[&[x], &[y]], &mut out);
        out[0]
    }

    fn discriminant(&self, x: f64, y: f64) -> C {
        discriminant(&self.at(x, y))
    }
}

/// 判別式（係数は低い次数から）。先頭の係数が 0 でも値が決まる
fn discriminant(a: &[C]) -> C {
    let n = a.len() - 1;
    if n == 2 {
        return a[1] * a[1] - 4.0 * a[2] * a[0];
    }
    if n == 3 {
        let (d, c, b, a) = (a[0], a[1], a[2], a[3]);
        return b * b * c * c - 4.0 * a * c * c * c - 4.0 * b * b * b * d - 27.0 * a * a * d * d + 18.0 * a * b * c * d;
    }
    // f と f′ のシルベスターの行列。1 列目は a と n·a だけなので、a で割って 1 と n
    let m = 2 * n - 1;
    let mut s = vec![vec![ZERO; m]; m];
    for r in 0..n - 1 {
        (0..=n).for_each(|k| s[r][r + k] = a[n - k]);
    }
    for r in 0..n {
        (0..n).for_each(|k| s[n - 1 + r][r + k] = a[n - k] * (n - k) as f64);
    }
    s[0][0] = C::new(1.0, 0.0);
    s[n - 1][0] = C::new(n as f64, 0.0);
    let mut det = C::new(if n * (n - 1) / 2 % 2 == 0 { 1.0 } else { -1.0 }, 0.0);
    for k in 0..m {
        let best = (k..m).max_by(|p, q| s[*p][k].norm().total_cmp(&s[*q][k].norm())).unwrap_or(k);
        if s[best][k] == ZERO {
            return ZERO;
        }
        if best != k {
            s.swap(best, k);
            det = -det;
        }
        det *= s[k][k];
        for r in k + 1..m {
            let f = s[r][k] / s[k][k];
            for c in k..m {
                let v = s[k][c];
                s[r][c] -= f * v;
            }
        }
    }
    det
}

/// 調べる格子。線は、きれいな数の所を外すために半端な分だけずらす
struct Net {
    n: usize,
    lo: [f64; 2],
    step: [f64; 2],
}

impl Net {
    fn new(view: [f64; 6], n: usize) -> Net {
        let side = |a: f64, b: f64| {
            let step = (b - a) * 1.02 / (n as f64 - 2.0);
            (a - 0.01 * (b - a) - 0.618_034 * step, step)
        };
        let ((x, dx), (y, dy)) = (side(view[0], view[1]), side(view[2], view[3]));
        Net { n, lo: [x, y], step: [dx, dy] }
    }

    fn at(&self, i: f64, j: f64) -> [f64; 2] {
        [self.lo[0] + self.step[0] * i, self.lo[1] + self.step[1] * j]
    }

    /// 節の番号
    fn node(&self, i: usize, j: usize) -> usize {
        j * (self.n + 1) + i
    }
}

/// 0 になる所: 格子の辺ごとの点と、マスごとにつないだ線分
struct Zeros {
    /// 横の辺（節 (i,j) から右）・縦の辺（節 (i,j) から上）の上の点（辺の中の割合）
    across: Vec<Option<f64>>,
    up: Vec<Option<f64>>,
    segments: Vec<[[f64; 2]; 2]>,
}

/// 線の上の値 `g(s)`（節は $s=0,1,\dots,n$）が 0 になる所を、辺ごとに
fn along(v: &[C], real: bool, g: &dyn Fn(f64) -> C) -> Vec<Option<f64>> {
    let n = v.len() - 1;
    let mut out = vec![None; n];
    let flips = |k: usize| real && (v[k].re < 0.0) != (v[k + 1].re < 0.0);
    for k in 0..n {
        if !flips(k) {
            continue;
        }
        let (mut a, mut b, low) = (k as f64, k as f64 + 1.0, v[k].re < 0.0);
        for _ in 0..48 {
            let m = 0.5 * (a + b);
            if (g(m).re < 0.0) == low { a = m } else { b = m }
        }
        let s = 0.5 * (a + b);
        // 無限大をまたぐ・飛ぶ所は 0 でない
        if g(s).norm() <= 1e-6 * v[k].norm().max(v[k + 1].norm()) {
            out[k] = Some(s - k as f64);
        }
    }
    for k in 1..n {
        let (l, m, r) = (v[k - 1].norm(), v[k].norm(), v[k + 1].norm());
        if !(m <= l && m <= r && l.max(r) > 0.0) || flips(k - 1) || flips(k) {
            continue;
        }
        // 触れるだけの 0: 底を黄金分割で
        const G: f64 = 0.618_033_988_749_894_8;
        let (mut a, mut b) = (k as f64 - 1.0, k as f64 + 1.0);
        let (mut p, mut q) = (b - G * (b - a), a + G * (b - a));
        let (mut fp, mut fq) = (g(p).norm(), g(q).norm());
        for _ in 0..60 {
            if fp < fq {
                (b, q, fq) = (q, p, fp);
                p = b - G * (b - a);
                fp = g(p).norm();
            } else {
                (a, p, fp) = (p, q, fq);
                q = a + G * (b - a);
                fq = g(q).norm();
            }
        }
        let s = 0.5 * (a + b);
        if g(s).norm() <= 1e-10 * l.max(r) {
            let e = (s.floor().max(0.0) as usize).min(n - 1);
            out[e].get_or_insert(s - e as f64);
        }
    }
    out
}

fn trace(net: &Net, real: bool, f: &dyn Fn(f64, f64) -> C) -> (Zeros, Vec<C>) {
    let n = net.n;
    let mut v = Vec::with_capacity((n + 1) * (n + 1));
    for j in 0..=n {
        for i in 0..=n {
            let p = net.at(i as f64, j as f64);
            v.push(f(p[0], p[1]));
        }
    }
    let mut across = vec![None; (n + 1) * (n + 1)];
    let mut up = across.clone();
    for j in 0..=n {
        let line: Vec<C> = (0..=n).map(|i| v[net.node(i, j)]).collect();
        let at = |s: f64| {
            let p = net.at(s, j as f64);
            f(p[0], p[1])
        };
        along(&line, real, &at).into_iter().enumerate().for_each(|(i, z)| across[net.node(i, j)] = z);
    }
    for i in 0..=n {
        let line: Vec<C> = (0..=n).map(|j| v[net.node(i, j)]).collect();
        let at = |s: f64| {
            let p = net.at(i as f64, s);
            f(p[0], p[1])
        };
        along(&line, real, &at).into_iter().enumerate().for_each(|(j, z)| up[net.node(i, j)] = z);
    }
    let mut out = Zeros { across, up, segments: Vec::new() };
    for j in 0..n {
        for i in 0..n {
            let p: Vec<[f64; 2]> = out.around(net, i, j).into_iter().map(|e| e.1).collect();
            let far = |a: [f64; 2], b: [f64; 2]| ((a[0] - b[0]) / net.step[0]).hypot((a[1] - b[1]) / net.step[1]);
            match p.as_slice() {
                [a, b] => out.segments.push([*a, *b]),
                [a, b, c] => {
                    let m = [(a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0];
                    out.segments.extend([[*a, m], [*b, m], [*c, m]]);
                }
                // 4 つなら、短くつながる組
                [a, b, c, d] => out.segments.extend(if far(*a, *b) + far(*c, *d) <= far(*b, *c) + far(*d, *a) { [[*a, *b], [*c, *d]] } else { [[*b, *c], [*d, *a]] }),
                _ => {}
            }
        }
    }
    (out, v)
}

impl Zeros {
    /// マス (i,j) の辺（下・右・上・左の順。角は左下から左回り）の上の点
    fn around(&self, net: &Net, i: usize, j: usize) -> Vec<(usize, [f64; 2])> {
        let (x, y) = (i as f64, j as f64);
        [
            self.across[net.node(i, j)].map(|s| net.at(x + s, y)),
            self.up[net.node(i + 1, j)].map(|s| net.at(x + 1.0, y + s)),
            self.across[net.node(i, j + 1)].map(|s| net.at(x + s, y + 1.0)),
            self.up[net.node(i, j)].map(|s| net.at(x, y + s)),
        ]
        .into_iter()
        .enumerate()
        .filter_map(|(k, p)| p.map(|p| (k, p)))
        .collect()
    }
}

/// 複素数の値が 0 になる、孤立した点: 格子の底から始めて、実部と虚部を一緒に 0 にする
fn lone(net: &Net, v: &[C], f: &dyn Fn(f64, f64) -> C) -> Vec<[f64; 2]> {
    let n = net.n;
    let mut out: Vec<[f64; 2]> = Vec::new();
    for j in 1..n {
        for i in 1..n {
            let here = v[net.node(i, j)].norm();
            let near: Vec<f64> = (0..9).filter(|k| *k != 4).map(|k| v[net.node(i + k % 3 - 1, j + k / 3 - 1)].norm()).collect();
            if !here.is_finite() || near.iter().any(|w| *w < here) {
                continue;
            }
            let size = near.iter().copied().fold(0.0, f64::max);
            let mut p = net.at(i as f64, j as f64);
            for _ in 0..80 {
                let w = f(p[0], p[1]);
                let h = [1e-6 * net.step[0], 1e-6 * net.step[1]];
                let dx = (f(p[0] + h[0], p[1]) - f(p[0] - h[0], p[1])) / (2.0 * h[0]);
                let dy = (f(p[0], p[1] + h[1]) - f(p[0], p[1] - h[1])) / (2.0 * h[1]);
                let det = dx.re * dy.im - dx.im * dy.re;
                if det == 0.0 || !det.is_finite() {
                    break;
                }
                let step = [(w.re * dy.im - w.im * dy.re) / det, (dx.re * w.im - dx.im * w.re) / det];
                p = [p[0] - step[0], p[1] - step[1]];
                if step[0].abs() <= 1e-14 * (1.0 + p[0].abs()) && step[1].abs() <= 1e-14 * (1.0 + p[1].abs()) {
                    break;
                }
            }
            let start = net.at(i as f64, j as f64);
            let near = (0..2).all(|k| (p[k] - start[k]).abs() <= 3.0 * net.step[k]);
            if near && f(p[0], p[1]).norm() <= 1e-9 * size && !out.iter().any(|q| (0..2).all(|k| (p[k] - q[k]).abs() <= 1e-3 * net.step[k])) {
                out.push(p);
            }
        }
    }
    out
}

/// 線で分かれた所（節ごとの番号）と、番号ごとの、線からいちばん遠い節・節の数
fn parts(net: &Net, walls: [&Zeros; 2]) -> (Vec<usize>, Vec<(usize, usize)>) {
    let n = net.n;
    let all = (n + 1) * (n + 1);
    let next = |k: usize| -> [Option<(usize, bool)>; 4] {
        let (i, j) = (k % (n + 1), k / (n + 1));
        let open = |e: usize, flat: bool| walls.iter().all(|z| if flat { z.across[e].is_none() } else { z.up[e].is_none() });
        [
            (i < n).then(|| (k + 1, open(k, true))),
            (i > 0).then(|| (k - 1, open(k - 1, true))),
            (j < n).then(|| (k + n + 1, open(k, false))),
            (j > 0).then(|| (k - n - 1, open(k - n - 1, false))),
        ]
    };
    // 線か端までの歩数
    let mut far = vec![usize::MAX; all];
    let mut queue: std::collections::VecDeque<usize> = (0..all).filter(|k| next(*k).iter().any(|e| e.is_none_or(|e| !e.1))).collect();
    queue.iter().for_each(|k| far[*k] = 0);
    while let Some(k) = queue.pop_front() {
        for (m, _) in next(k).into_iter().flatten() {
            if far[m] == usize::MAX {
                far[m] = far[k] + 1;
                queue.push_back(m);
            }
        }
    }
    let mut mark = vec![usize::MAX; all];
    let mut list = Vec::new();
    for start in 0..all {
        if mark[start] != usize::MAX {
            continue;
        }
        let (mut best, mut size, mut stack) = (start, 0, vec![start]);
        mark[start] = list.len();
        while let Some(k) = stack.pop() {
            size += 1;
            if far[k] > far[best] {
                best = k;
            }
            for (m, _) in next(k).into_iter().flatten().filter(|e| e.1) {
                if mark[m] == usize::MAX {
                    mark[m] = list.len();
                    stack.push(m);
                }
            }
        }
        list.push((best, size));
    }
    (mark, list)
}

/// 根（先頭の 0 の係数を除いた次数だけ）
fn roots(a: &[C]) -> Option<Vec<C>> {
    let mut a = a.to_vec();
    while a.len() > 1 && a[a.len() - 1] == ZERO {
        a.pop();
    }
    if a.len() < 2 { Some(Vec::new()) } else { super::braids::roots_of(&a) }
}

/// 違う実の根の数（線から離れた点で使う）
fn real_roots(a: &[C]) -> Option<usize> {
    let z = roots(a)?;
    let size = z.iter().map(|z| z.norm()).fold(0.0, f64::max);
    Some(z.iter().filter(|z| z.im.abs() <= 1e-9 * size).count())
}

/// 重なる 2 根の場所（いちばん近い 2 本の真ん中）
fn double(a: &[C]) -> Option<C> {
    let z = roots(a)?;
    let mut best: Option<(f64, C)> = None;
    for i in 0..z.len() {
        for j in 0..i {
            let d = (z[i] - z[j]).norm();
            if best.is_none_or(|b| d < b.0) {
                best = Some((d, 0.5 * (z[i] + z[j])));
            }
        }
    }
    best.map(|b| b.1)
}

fn power_text(k: usize) -> String {
    format!("{k} 次")
}

fn picture(row: &Row, f: &Family, surface: bool) -> Result<Scene, String> {
    let n = f.degree();
    let z = &f.unknown;
    let mut s = Scene::new(format!("{z} の {}方程式の、根が重なる所（(x, y) の平面への影）", power_text(n)));
    if !row.draw {
        return Ok(s);
    }
    let never = f.exact.as_ref().is_some_and(|e| e[0].is_zero());
    let net = Net::new(row.view, if row.coarse { 80 } else { 240 });
    let (fold, dv) = trace(&net, f.real, &|x, y| f.discriminant(x, y));
    let (gone, lv) = trace(&net, f.real, &|x, y| f.lead(x, y));
    let top = dv.iter().map(|v| v.norm()).filter(|v| v.is_finite()).fold(0.0, f64::max);
    if never || top == 0.0 || f.exact.is_none() && dv.iter().zip(0..).all(|(v, k): (&C, usize)| {
        let p = net.at((k % (net.n + 1)) as f64, (k / (net.n + 1)) as f64);
        let size = f.at(p[0], p[1]).iter().map(|c| c.norm()).fold(0.0, f64::max);
        !v.re.is_finite() || v.norm() <= 1e-12 * size.powi(2 * n as i32 - 2)
    }) {
        return Err("判別式がいつも 0 で、どの (x, y) でも根が重なっています（重なった因子を 1 つにした式にしてください）".into());
    }
    let place = |p: [f64; 2]| row.place(&[p[0], p[1], 0.0]);
    let lines = |z: &Zeros| -> Vec<P3> { z.segments.iter().flat_map(|[a, b]| [place(*a), place(*b), BREAK]).collect() };
    // 所ごとの実の根の数
    let mut counts: Vec<usize> = Vec::new();
    if f.real {
        let (mark, list) = parts(&net, [&fold, &gone]);
        let number: Vec<Option<usize>> = list
            .iter()
            .map(|(k, _)| {
                let p = net.at((k % (net.n + 1)) as f64, (k / (net.n + 1)) as f64);
                real_roots(&f.at(p[0], p[1]))
            })
            .collect();
        let big = |k: usize| list[k].1 * 400 >= (net.n + 1) * (net.n + 1);
        counts = (0..list.len()).filter(|k| list[*k].1 > 3).filter_map(|k| number[k]).collect();
        counts.sort_unstable();
        counts.dedup();
        if row.flat {
            let mut fills: Vec<Vec<P3>> = vec![Vec::new(); n + 1];
            paint(&net, [&fold, &gone], &mark, &mut |k, poly| {
                if let Some(c) = number[k].filter(|c| *c <= n) {
                    (1..poly.len().saturating_sub(1)).for_each(|j| fills[c].extend([place(poly[0]), place(poly[j]), place(poly[j + 1])]));
                }
            });
            for (c, t) in fills.iter().enumerate().filter(|x| !x.1.is_empty()) {
                s.fill(Layer::new(Role::Main, t).tone(c as u8 + 1).named(&format!("実の根が {c} 個")));
            }
        }
        for (k, (best, _)) in list.iter().enumerate().filter(|x| big(x.0)) {
            if let Some(c) = number[k] {
                let p = net.at((best % (net.n + 1)) as f64, (best / (net.n + 1)) as f64);
                s.labels.push(Label { at: place(p), text: format!("実根 {c}"), role: Role::Main });
            }
        }
    }
    let (fold_line, gone_line) = (lines(&fold), lines(&gone));
    if !fold_line.is_empty() {
        s.line(Layer::new(Role::Result, &fold_line).named("根が重なる（判別式 = 0）"));
    }
    if !gone_line.is_empty() {
        s.line(Layer::new(Role::Warn, &gone_line).named("根が無限遠へ（先頭の係数 = 0）"));
    }
    if !row.flat && f.real && surface {
        // 面の折り返す線（重なった根の高さ）
        let mut top: Vec<P3> = Vec::new();
        for [a, b] in &fold.segments {
            let up = |p: [f64; 2]| double(&f.at(p[0], p[1])).filter(|z| z.im.abs() <= 1e-5 * (1.0 + z.re.abs()) && (row.view[4]..=row.view[5]).contains(&z.re)).map(|z| row.place(&[p[0], p[1], z.re]));
            if let (Some(p), Some(q)) = (up(*a), up(*b)) {
                top.extend([p, q, BREAK]);
            }
        }
        if !top.is_empty() {
            s.line(Layer::new(Role::Result, &top).named("面の折り返し"));
        }
    }
    let (fold_points, gone_points) = if f.real { (Vec::new(), Vec::new()) } else { (lone(&net, &dv, &|x, y| f.discriminant(x, y)), lone(&net, &lv, &|x, y| f.lead(x, y))) };
    let dots = |v: &[[f64; 2]]| v.iter().map(|p| place(*p)).collect::<Vec<_>>();
    if !fold_points.is_empty() {
        s.point(Layer::new(Role::Result, &dots(&fold_points)).named("根が重なる（判別式 = 0）"));
    }
    if !gone_points.is_empty() {
        s.point(Layer::new(Role::Warn, &dots(&gone_points)).named("根が無限遠へ（先頭の係数 = 0）"));
    }
    // 文（行の数はいつも同じ）
    let told = |p: &MPoly| crate::textbook::resultants::text(p, &names());
    let listed = |v: &[[f64; 2]]| {
        let shown: Vec<String> = v.iter().take(6).map(|p| format!("({}, {})", num(p[0]), num(p[1]))).collect();
        format!("{}{}", shown.join("、"), if v.len() > 6 { format!(" ほか {} 個", v.len() - 6) } else { String::new() })
    };
    let seen = |z: &Zeros, p: &[[f64; 2]]| match (z.segments.is_empty(), p.is_empty()) {
        (false, true) => "線".to_string(),
        (false, false) => format!("線と点 {}", listed(p)),
        (true, false) => format!("点 {}", listed(p)),
        _ => "見えている範囲には見つかりません".to_string(),
    };
    s.note(match &f.exact {
        Some([d, _]) if d.as_constant().is_some() => format!("根が重なる所: 判別式がいつも {} なので、ありません", told(d)),
        Some([d, _]) => format!("根が重なる所: 判別式 {} = 0 の{}", told(d), seen(&fold, &fold_points)),
        None => format!("根が重なる所（判別式 = 0。数値の近似）: {}", seen(&fold, &fold_points)),
    });
    let away = "この上では次数が下がり、根が無限遠へ逃げる";
    s.note(match &f.exact {
        Some([_, a]) if a.as_constant().is_some() => format!("先頭の係数がいつも {} なので、無限遠へ逃げる根はありません", told(a)),
        Some([_, a]) => format!("先頭の係数 {} = 0 の{}: {away}", told(a), seen(&gone, &gone_points)),
        None => format!("先頭の係数が 0 の所（数値の近似）: {}。{away}", seen(&gone, &gone_points)),
    });
    s.note(if f.real {
        let list: Vec<String> = counts.iter().map(|c| format!("{c} 個")).collect();
        format!("見えている範囲の、違う実の根の数: {}。複素数まで数えると、どちらの線の外でも違う根が {n} 個で、重なる所の上では {n} 個より少なくなる", list.join("・"))
    } else {
        format!("係数が複素数なので、判別式 = 0 は実部と虚部の 2 つの条件。その外では、違う根がいつも {n} 個")
    });
    // つかめる点と、その上の根
    let at = AT.map(|k| row.settings.number(k, 1.0));
    s.point(Layer::new(Role::Main, &[place(at)]));
    s.handles.push(InputPoint { at: place(at), write: [Write::Setting(AT[0].into()), Write::Setting(AT[1].into()), Write::None], within: None });
    s.note(over(f, at));
    Ok(s)
}

/// 点の上の根の文（いつも 1 行）
fn over(f: &Family, at: [f64; 2]) -> String {
    let n = f.degree();
    let head = format!("点 (x, y) = ({}, {}) では、", num(at[0]), num(at[1]));
    let a = f.at(at[0], at[1]);
    if a.iter().any(|c| !c.re.is_finite() || !c.im.is_finite()) {
        return format!("{head}係数の値がありません");
    }
    // 有理数の多項式なら、線の上かを厳密に
    let zero = |k: usize| -> Option<bool> {
        let e = f.exact.as_ref()?;
        let v = [rat_of_literal(at[0])?, rat_of_literal(at[1])?];
        let sum = e[k].t.iter().fold(Rat::ZERO, |s, (p, c)| s + (0..2).fold(c.clone(), |t, i| (0..p[i]).fold(t, |t, _| t * v[i].clone())));
        Some(sum == Rat::ZERO)
    };
    let mut a = a;
    if zero(1) == Some(true) {
        a[n] = ZERO;
    }
    while a.len() > 1 && a[a.len() - 1] == ZERO {
        a.pop();
    }
    let d = a.len() - 1;
    if d == 0 {
        return format!("{head}{}", if a[0] == ZERO { "式がいつも 0 になり、どの数も根です" } else { "根がありません（根は全部、無限遠）" });
    }
    let Some(z) = roots(&a) else { return format!("{head}根を求められませんでした") };
    // 近い根をまとめる（重なった根は、倍精度では √ε ほど離れて求まる）
    let size = z.iter().map(|z| z.norm()).fold(0.0, f64::max).max(1e-300);
    let own = discriminant(&a);
    let flat = 1e-13 * a.iter().map(|c| c.norm()).fold(0.0, f64::max).powi(2 * d as i32 - 2);
    let merged = if d < 2 { false } else { (if d == n { zero(0) } else { None }).unwrap_or(own.norm() <= flat) };
    let mut groups: Vec<(C, usize)> = Vec::new();
    for w in &z {
        match groups.iter_mut().find(|g| merged && (g.0 - w).norm() <= 1e-4 * size) {
            Some(g) => *g = ((g.0 * g.1 as f64 + w) / (g.1 + 1) as f64, g.1 + 1),
            None => groups.push((*w, 1)),
        }
    }
    groups.sort_by(|p, q| (p.0.re - q.0.re).abs().le(&(1e-9 * size)).then(|| p.0.im.total_cmp(&q.0.im)).unwrap_or(p.0.re.total_cmp(&q.0.re)));
    let shown: Vec<String> = groups.iter().map(|(w, k)| format!("{}{}", complex(C::new(if w.re.abs() < 1e-7 * size { 0.0 } else { w.re }, if w.im.abs() < 1e-7 * size { 0.0 } else { w.im })), if *k > 1 { format!("（{k} 重）") } else { String::new() })).collect();
    let real = groups.iter().filter(|g| g.0.im.abs() <= 1e-7 * size).count();
    let lost = if d < n { format!("次数が {d} に下がり（根 {} 個が無限遠）、", n - d) } else { String::new() };
    format!("{head}{lost}{} = {}: 重複こみ {d} 個・違う根 {} 個・実の根 {real} 個", f.unknown, shown.join(", "), groups.len())
}

/// 線で切ったマスを、所の番号ごとの多角形に
fn paint(net: &Net, walls: [&Zeros; 2], mark: &[usize], put: &mut dyn FnMut(usize, &[[f64; 2]])) {
    let n = net.n;
    for j in 0..n {
        let mut i = 0;
        while i < n {
            let cell = |i: usize| -> Option<usize> {
                let own = mark[net.node(i, j)];
                let whole = walls.iter().all(|z| z.around(net, i, j).is_empty());
                (whole && [(i + 1, j), (i + 1, j + 1), (i, j + 1)].iter().all(|(a, b)| mark[net.node(*a, *b)] == own)).then_some(own)
            };
            let (x, y) = (i as f64, j as f64);
            // 切れないマスは、横に続く分を 1 枚に
            if let Some(own) = cell(i) {
                let mut to = i + 1;
                while to < n && cell(to) == Some(own) {
                    to += 1;
                }
                put(own, &[net.at(x, y), net.at(to as f64, y), net.at(to as f64, y + 1.0), net.at(x, y + 1.0)]);
                i = to;
                continue;
            }
            let cuts: Vec<(usize, [f64; 2])> = walls.iter().flat_map(|z| z.around(net, i, j)).collect();
            let corner = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            let at = |k: usize| net.at(corner[k % 4].0 as f64, corner[k % 4].1 as f64);
            if let [(a, p), (b, q)] = cuts.as_slice() {
                let (a, p, b, q) = if a <= b { (*a, *p, *b, *q) } else { (*b, *q, *a, *p) };
                if a != b {
                    for (from, to, first, last) in [(a + 1, b, p, q), (b + 1, a + 4, q, p)] {
                        let mut poly = vec![first];
                        poly.extend((from..=to).map(at));
                        poly.push(last);
                        put(mark[net.node(corner[from % 4].0, corner[from % 4].1)], &poly);
                    }
                }
            }
            i += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(v: &[f64]) -> Vec<C> {
        v.iter().map(|x| C::new(*x, 0.0)).collect()
    }

    /// 決まった根の多項式の判別式は、a^{2n−2}Π(r_i−r_j)²
    #[test]
    fn discriminants_of_known_roots() {
        for (lead, r) in [(1.0, vec![1.0, 4.0]), (2.0, vec![1.0, 2.0, -1.0]), (3.0, vec![0.5, 1.0, 2.0, -1.0]), (-1.5, vec![0.0, 1.0, -2.0, 3.0, 0.5])] {
            let mut p = vec![C::new(lead, 0.0)];
            for x in &r {
                let mut next = vec![ZERO; p.len() + 1];
                for (k, v) in p.iter().enumerate() {
                    next[k + 1] += v;
                    next[k] -= v * x;
                }
                p = next;
            }
            let mut want = f64::powi(lead, 2 * r.len() as i32 - 2);
            for i in 0..r.len() {
                (0..i).for_each(|j| want *= f64::powi(r[i] - r[j], 2));
            }
            let got = discriminant(&p);
            assert!((got.re - want).abs() < 1e-9 * want.abs() && got.im == 0.0, "{r:?}: {got} {want}");
        }
        // 先頭の係数が 0 の 2 次式は b²、4 次式は 3 次の判別式 × a₃²
        assert_eq!(discriminant(&c(&[5.0, 3.0, 0.0])).re, 9.0);
        let four = discriminant(&c(&[2.0, -3.0, 0.0, 1.0, 0.0])).re;
        assert!(four.abs() < 1e-9, "z³ − 3z + 2 は 2 重根: {four}");
        let four = discriminant(&c(&[1.0, -3.0, 0.0, 2.0, 0.0])).re;
        let three = discriminant(&c(&[1.0, -3.0, 0.0, 2.0])).re;
        assert!((four - 4.0 * three).abs() < 1e-9 * four.abs(), "{four} {three}");
    }

    /// 触れるだけの 0 も、符号の変わる 0 も見つける。無限大は 0 でない
    #[test]
    fn zeros_on_a_line() {
        let line = |g: &dyn Fn(f64) -> f64| {
            let g = |s: f64| C::new(g(s), 0.0);
            let v: Vec<C> = (0..=10).map(|k| g(k as f64)).collect();
            along(&v, true, &g).into_iter().enumerate().filter_map(|(k, s)| s.map(|s| ((k as f64 + s) * 1e6).round() / 1e6)).collect::<Vec<_>>()
        };
        assert_eq!(line(&|s| s - 3.25), vec![3.25]);
        assert_eq!(line(&|s| (s - 3.25).powi(2)), vec![3.25]);
        assert_eq!(line(&|s| (s - 3.25).powi(2) + 1e-3), Vec::<f64>::new());
        assert_eq!(line(&|s| 1.0 / (s - 3.25)), Vec::<f64>::new());
    }
}
