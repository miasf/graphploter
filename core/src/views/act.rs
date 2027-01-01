//! 作用で写す: `act(S, f, g, …)`（文書 25 の 2.6・FV6）。図形 S を、写像 f, g, … とその逆で何回でも写した全部。
//!
//! - 届く文: `{act}(S,r,s)`。図形は [`super::figure_in`] でもらう（表示範囲に依らない範囲で作る。[`whole`]）
//! - 写像: 平面・空間の写像 `r(x,y)=(…)`、複素数の関数 `f(z)=…`、行列、その場に書いた式 `z+1`・`(-y,x)`（[`read_map`]）。
//!   1 次か 1 次分数（z̄ のものも）なら係数を取り出し（[`Frac`]）、ほかは式のまま計算する。逆は係数か、1 文字ずつ順に解いて作る（[`solve`]）
//! - 計算の芯（語を幅優先で広げ、同じ写しを除く）は `core/fieldnum/src/closure.rs`
//! - 写し 1 枚ごとの始まりは `Layer::pieces`、押すと出る道（「r s r」。右から順に使う）は `Layer::tags`、語の長さごとの ▶ は `Part::Shown`
//! - 図形として重なる写し（裏返しても同じ形）は 1 回だけ描き、札に両方の道を書く。画面の外・1 画素より小さい写しは数えるだけ
//! - 語の長さは ⚙ `length`（上限なし。時間で区切って続きから進める）。0 なら自動（[`enough`]）。色は ⚙ `color`（length・last・flip・none）
//! - テストは `core/tests/view_act.rs`

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;
use std::rc::Rc;

use fieldnum::closure::{area, fill, from_segment, order, outline, thin, Affine, Closure, Gen, Image, Moebius, Rule, V2, V3};
use num_complex::Complex64 as C;

use super::{figure_in, unwritten, written, Arg, Figure, Row, Shaped};
use crate::eval::ProgramSet;
use crate::expand::Def;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use crate::scene::{Frames, Layer, Palette, Part, Role, Scene, Target, Track, BREAK, P3};
use crate::timing::{self, Resumed};

/// 長さごとに違う色（繰り返して使う）を付ける長さの上限（多ければ、順の色の帯）
const CLASS_COLORS: usize = 24;
/// ▶ のコマの数の目安
const FRAMES: usize = 240;
/// 自動のとき（⚙ で長さを決めていないとき）に、ここまで来たら止める数: 描いた形・頂点・数えた写し
const AUTO: [usize; 3] = [2_000, 800_000, 20_000];

/// `act(S, f, g, …)` の行
pub fn row(row: &Row) -> Result<Shaped, String> {
    let args = row.args();
    let Some((shape, maps)) = args.split_first() else {
        return Err("act(S, f, g) のように、図形の名前と写像を書いてください".into());
    };
    if maps.is_empty() {
        return Err(format!("図形 {} の後に、写像を 1 つ以上書いてください（act(S, f, g)）", shape.text));
    }
    let name = shape_name(shape)?;
    let maps = maps.iter().map(|a| read_map(a, row)).collect::<Result<Vec<_>, _>>()?;
    let title = format!("{} を {} で写した図", label(&name), maps.iter().map(|m| m.name.as_str()).collect::<Vec<_>>().join(", "));
    if !row.draw {
        return Ok(Shaped::Scene(Scene::new(title)));
    }
    let key = row.key("act");
    let (work, advance) = match timing::resume::<Work>(&key) {
        Resumed::Done(w) | Resumed::Paused(w) => (Some(w), false),
        Resumed::Continue(w) => (w, true),
    };
    let shape = match &work {
        Some(w) => w.shape.clone(),
        None => Rc::new(whole(&name, row, maps.iter().any(|m| m.affine.is_none()))?),
    };
    let sets = Sets::new(&maps, row)?;
    let send = |k: usize, p: &[V3]| sets.send(k, p);
    let (rule, steps) = sets.rule(&maps, &shape, row.flat, &send);
    let mut work = work.unwrap_or_else(|| Work::new(shape.clone(), &rule));
    if advance {
        let done = compute(&mut work, &rule, row);
        timing::save(&key, work.clone(), done);
    }
    if !work.finished {
        timing::note_unfinished(&format!("語の長さ {} まで", work.closure.length()));
    }
    Ok(Shaped::Scene(draw(work, &rule, &steps, &maps, &name, title, row)))
}

// ---------------------------------------------------------------------------
// 写像を読む
// ---------------------------------------------------------------------------

/// 渡された写像 1 つ
struct Map {
    /// 札に書く名前（「r」「(z+1)」）
    name: String,
    /// 写り先の成分（変数は x, y, z。平面の写像は z をそのまま）
    parts: [Expr; 3],
    affine: Option<Affine>,
    moebius: Option<Moebius>,
    /// 複素数の関数（[`solve`] で解かない）
    complex: bool,
}

/// 計算エンジンの名前を画面の字に（`alpha` → α、`S1` → S₁）
fn label(name: &str) -> String {
    let greek = |n: &str| {
        let list = [
            ("alpha", "α"), ("beta", "β"), ("gamma", "γ"), ("delta", "δ"), ("epsilon", "ε"), ("theta", "θ"), ("lambda", "λ"), ("mu", "μ"), ("rho", "ρ"), ("sigma", "σ"), ("tau", "τ"),
            ("phi", "φ"), ("psi", "ψ"), ("omega", "ω"), ("Gamma", "Γ"), ("Omega", "Ω"),
        ];
        list.iter().find(|(a, _)| *a == n).map_or(n.to_string(), |(_, b)| b.to_string())
    };
    match crate::expand::split_subscript(name) {
        Some((h, d)) => format!("{}{}", greek(h), d.chars().map(|c| c.to_digit(10).and_then(|v| char::from_u32(0x2080 + v)).unwrap_or(c)).collect::<String>()),
        None => greek(name),
    }
}

fn is_name(n: &str) -> bool {
    n.starts_with(|c: char| c.is_alphabetic()) && n.chars().all(|c| c.is_alphanumeric() || c == '_')
}

/// 図形の引数の名前（`γ(t)` のように書いてもよい）
fn shape_name(arg: &Arg) -> Result<String, String> {
    let head = arg.text.split_once('(').map_or(arg.text.as_str(), |(h, _)| h);
    let name = unwritten(head);
    if is_name(&name) {
        Ok(name)
    } else {
        Err(format!("act の図形は名前で渡してください（S = {} の行を足して、act(S, …) と書く）", arg.text))
    }
}

fn var(n: &str) -> Expr {
    Expr::Var(n.into())
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

/// 引数の写像を読む
fn read_map(arg: &Arg, row: &Row) -> Result<Map, String> {
    let text = arg.text.as_str();
    let name = unwritten(text);
    let named = is_name(&name) && !matches!(name.as_str(), "x" | "y" | "z");
    let shown = if named { label(&name) } else { text.to_string() };
    let how = "f(x, y) = (…, …) か f(z) = … の形の行にして、名前を渡してください";
    let mut items = None;
    if named {
        let defs = crate::expand::current_defs();
        crate::expand::note_used(&name);
        match defs.get(&name) {
            None if row.params.contains_key(&name) => return Err(format!("{shown} は数なので、写像にできません。{how}")),
            None => return Err(format!("写像 {shown} がありません（{shown}(x, y) = (…, …) か {shown}(z) = … の行を足してください）")),
            Some(Def::Set(_)) => return Err(format!("{shown} は集合なので、写像にできません。{how}")),
            Some(_) => {}
        }
        let call = written(&name);
        match crate::expand::function_sides(&name) {
            Some((1, 1)) => items = Some(row.exprs(&format!("{call}(z)"))?),
            Some((2, 2)) => items = Some(row.exprs(&format!("{call}(x,y)"))?),
            Some((3, 3)) => items = Some(row.exprs(&format!("{call}(x,y,z)"))?),
            Some((1, n)) if n > 1 => return Err(format!("{shown} は曲線（1 つの数から点）なので、写像にできません。{how}")),
            Some((a, n)) => return Err(format!("{shown} は点を点に移す写像ではありません（引数 {a} 個・成分 {n} 個）。{how}")),
            None => {}
        }
    }
    let items = match items {
        Some(v) => v,
        None => {
            let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?;
            // 行列 A は p ↦ Ap
            match crate::expand::matrix_value(&e, row.params)? {
                Some((n, m, v)) if n == m && (n == 2 || n == 3) => v
                    .chunks(n)
                    .map(|r| r.iter().zip(["x", "y", "z"]).map(|(c, x)| bin(BinOp::Mul, c.clone(), var(x))).reduce(|a, b| bin(BinOp::Add, a, b)).unwrap_or(Expr::Num(0.0)))
                    .collect(),
                Some((n, m, _)) if m > 1 => return Err(format!("{shown} は {n}×{m} の行列なので、写像にできません（2×2 か 3×3 にしてください）")),
                _ => row.expanded(&e)?,
            }
        }
    };
    // その場に書いた式は、かっこで囲む
    let name = if named || (text.starts_with('(') && text.ends_with(')')) { shown } else { format!("({shown})") };
    let map = match items.as_slice() {
        [f] => {
            if !f.uses_var("z") {
                return Err(format!("{name} は z の式ではないので、写像にできません。{how}"));
            }
            let frac = Frac::read(f, &["z"], row);
            let at = f.substitute(&|v| (v == "z").then(|| bin(BinOp::Add, var("x"), bin(BinOp::Mul, Expr::Const(Constant::I), var("y")))));
            let part = |g: Func| Expr::Call(g, vec![at.clone()]);
            let affine = frac.as_ref().and_then(Frac::affine_plane);
            let moebius = frac.as_ref().and_then(Frac::moebius);
            Map { name, parts: [part(Func::Re), part(Func::Im), var("z")], affine, moebius, complex: true }
        }
        [_, _] | [_, _, _] => {
            let parts = [items[0].clone(), items[1].clone(), items.get(2).cloned().unwrap_or(var("z"))];
            let affine = affine_space(&parts, row);
            Map { name, moebius: affine.as_ref().and_then(similar), affine, parts, complex: false }
        }
        _ => return Err(format!("{name} は、平面か空間の写像ではありません（成分 {} 個）。{how}", items.len())),
    };
    // 決めていない文字の誤りを、ここで出す
    for p in &map.parts {
        row.compile(p, &["x", "y", "z"]).map_err(|e| format!("写像 {}: {e}", map.name))?;
    }
    Ok(map)
}

/// 回転・拡大・裏返しと平行移動だけの平面の 1 次の写像を、1 次分数の形に
fn similar(a: &Affine) -> Option<Moebius> {
    let m = &a.m;
    if m[0][2] != 0.0 || m[1][2] != 0.0 || m[2] != [0.0, 0.0, 1.0] || a.b[2] != 0.0 {
        return None;
    }
    let size = m[0][0].abs().max(m[0][1].abs()).max(m[1][0].abs()).max(m[1][1].abs());
    let near = |x: f64, y: f64| (x - y).abs() <= 1e-13 * size;
    let bar = if near(m[0][0], m[1][1]) && near(m[0][1], -m[1][0]) {
        false
    } else if near(m[0][0], -m[1][1]) && near(m[0][1], m[1][0]) {
        true
    } else {
        return None;
    };
    Moebius::new([[m[0][0], m[1][0]], [a.b[0], a.b[1]], [0.0; 2], [1.0, 0.0]], bar)
}

/// 多項式（変数の次数 → 係数）
type Poly = BTreeMap<[u8; 3], C>;

/// 分数式。変数は (x, y, z) か、複素数の関数では (z, z̄)
struct Frac {
    n: Poly,
    d: Poly,
}

fn times(a: &Poly, b: &Poly) -> Poly {
    let mut out = Poly::new();
    for (p, u) in a {
        for (q, v) in b {
            *out.entry([p[0] + q[0], p[1] + q[1], p[2] + q[2]]).or_default() += u * v;
        }
    }
    clean(out)
}

fn plus(a: &Poly, b: &Poly, sign: f64) -> Poly {
    let size = a.values().chain(b.values()).fold(0.0f64, |m, v| m.max(v.norm()));
    let mut out = a.clone();
    for (p, v) in b {
        *out.entry(*p).or_default() += v * sign;
    }
    out.retain(|_, v| v.norm() > 1e-15 * size);
    out
}

fn clean(mut p: Poly) -> Poly {
    p.retain(|_, v| v.norm() > 0.0);
    p
}

fn constant(v: C) -> Poly {
    clean(Poly::from([([0; 3], v)]))
}

impl Frac {
    /// 四則・整数の累乗・共役だけの式を読む（ほかは `None`）。変数が 1 つ（複素数の関数の z）なら、z̄ を 2 つ目の変数にする
    fn read(e: &Expr, vars: &[&str], row: &Row) -> Option<Frac> {
        let one = || constant(C::new(1.0, 0.0));
        if !vars.iter().any(|v| e.uses_var(v)) {
            let p = row.compile(e, &[]).ok()?;
            let mut out = [C::new(0.0, 0.0)];
            p.eval_batch(&[], &mut out);
            return (out[0].re.is_finite() && out[0].im.is_finite()).then(|| Frac { n: constant(out[0]), d: one() });
        }
        let out = match e {
            Expr::Var(v) => {
                let mut p = [0; 3];
                p[vars.iter().position(|x| x == v)?] = 1;
                Frac { n: Poly::from([(p, C::new(1.0, 0.0))]), d: one() }
            }
            Expr::Neg(a) => {
                let a = Frac::read(a, vars, row)?;
                Frac { n: a.n.into_iter().map(|(p, v)| (p, -v)).collect_tree(), d: a.d }
            }
            Expr::Bin(BinOp::Pow, a, b) => {
                let n = Frac::read(b, vars, row)?;
                let n = n.n.get(&[0; 3]).filter(|v| n.d.len() == 1 && n.n.len() == 1 && v.im == 0.0 && v.re.fract() == 0.0 && v.re.abs() <= 6.0)?.re as i32;
                let a = Frac::read(a, vars, row)?;
                let (a, b) = if n < 0 { (a.d, a.n) } else { (a.n, a.d) };
                let power = |p: &Poly| (0..n.abs()).fold(one(), |q, _| times(&q, p));
                Frac { n: power(&a), d: power(&b) }
            }
            Expr::Bin(op, a, b) => {
                let (a, b) = (Frac::read(a, vars, row)?, Frac::read(b, vars, row)?);
                match op {
                    BinOp::Mul => Frac { n: times(&a.n, &b.n), d: times(&a.d, &b.d) },
                    BinOp::Div => Frac { n: times(&a.n, &b.d), d: times(&a.d, &b.n) },
                    _ => {
                        let sign = if *op == BinOp::Sub { -1.0 } else { 1.0 };
                        if a.d == b.d {
                            Frac { n: plus(&a.n, &b.n, sign), d: a.d }
                        } else {
                            Frac { n: plus(&times(&a.n, &b.d), &times(&b.n, &a.d), sign), d: times(&a.d, &b.d) }
                        }
                    }
                }
            }
            Expr::Call(f @ (Func::Conj | Func::Re | Func::Im), args) if vars.len() == 1 => {
                let a = Frac::read(args.first()?, vars, row)?;
                let turn = |p: &Poly| -> Poly { p.iter().map(|(k, v)| ([k[1], k[0], k[2]], v.conj())).collect_tree() };
                let bar = Frac { n: turn(&a.n), d: turn(&a.d) };
                if *f == Func::Conj {
                    bar
                } else {
                    let (sign, half) = if *f == Func::Re { (1.0, C::new(0.5, 0.0)) } else { (-1.0, C::new(0.0, -0.5)) };
                    Frac { n: times(&plus(&times(&a.n, &bar.d), &times(&bar.n, &a.d), sign), &constant(half)), d: times(&a.d, &bar.d) }
                }
            }
            _ => return None,
        };
        let small = out.n.keys().chain(out.d.keys()).all(|p| p.iter().map(|&k| u32::from(k)).sum::<u32>() <= 12);
        (small && !out.d.is_empty()).then_some(out)
    }

    /// 分母が数なら、1 次式の係数（変数ごと, 定数）
    fn linear(&self) -> Option<([C; 3], C)> {
        let d = self.d.get(&[0; 3]).filter(|_| self.d.len() == 1)?;
        let (mut m, mut b) = ([C::new(0.0, 0.0); 3], C::new(0.0, 0.0));
        for (p, v) in &self.n {
            match p {
                [0, 0, 0] => b = v / d,
                [1, 0, 0] => m[0] = v / d,
                [0, 1, 0] => m[1] = v / d,
                [0, 0, 1] => m[2] = v / d,
                _ => return None,
            }
        }
        Some((m, b))
    }

    /// 複素数の関数 $az + b\bar z + c$ の、平面の 1 次の写像
    fn affine_plane(&self) -> Option<Affine> {
        let ([a, b, _], c) = self.linear()?;
        let m = [[a.re + b.re, b.im - a.im, 0.0], [a.im + b.im, a.re - b.re, 0.0], [0.0, 0.0, 1.0]];
        Some(Affine { m, b: [c.re, c.im, 0.0] })
    }

    /// 複素数の関数 $\frac{az+b}{cz+d}$（z か z̄ の片方だけ）
    fn moebius(&self) -> Option<Moebius> {
        let zero = C::new(0.0, 0.0);
        [([1, 0, 0], false), ([0, 1, 0], true)].iter().find_map(|(z, bar)| {
            let only = |p: &Poly| p.keys().all(|k| k == z || *k == [0; 3]);
            if !only(&self.n) || !only(&self.d) {
                return None;
            }
            let at = |p: &Poly, k: &[u8; 3]| p.get(k).copied().unwrap_or(zero);
            let m = [at(&self.n, z), at(&self.n, &[0; 3]), at(&self.d, z), at(&self.d, &[0; 3])];
            Moebius::new(m.map(|v| [v.re, v.im]), *bar)
        })
    }
}

/// 成分が全部 1 次式なら、その係数
fn affine_space(parts: &[Expr; 3], row: &Row) -> Option<Affine> {
    let mut out = Affine::ID;
    for (i, p) in parts.iter().enumerate() {
        let (m, b) = Frac::read(p, &["x", "y", "z"], row)?.linear()?;
        let size = m.iter().fold(b.norm(), |s, v| s.max(v.norm()));
        if m.iter().chain([&b]).any(|v| v.im.abs() > 1e-13 * size) {
            return None;
        }
        out.m[i] = m.map(|v| v.re);
        out.b[i] = b.re;
    }
    Some(out)
}

/// 逆の写像の式。成分を 1 つずつ見て、まだ決まっていない文字 1 つだけの 1 次式なら、その文字について解いて代入する
/// （エノン写像・$(x, y + x^2)$ など）。解けなければ `None`。確かめは [`Rule::undoes`]
fn solve(parts: &[Expr; 3], row: &Row) -> Option<[Expr; 3]> {
    let vars = ["x", "y", "z"];
    let mut found: [Option<Expr>; 3] = [None, None, None];
    let mut used = [false; 3];
    while found.iter().any(Option::is_none) {
        let (i, v, slope) = (0..3).filter(|i| !used[*i]).find_map(|i| {
            let open: Vec<usize> = (0..3).filter(|&v| found[v].is_none() && parts[i].uses_var(vars[v])).collect();
            let [v] = open[..] else { return None };
            let slope = crate::diff::diff(&parts[i], vars[v]).ok()?;
            // 傾きが、その文字に依らないか（式の形と、3 か所の値で）
            let p = row.compile(&slope, &vars).ok()?;
            let at = |t: f64| {
                let q = [0, 1, 2].map(|k| [if k == v { t } else { [0.37, -0.81, 0.59][k] }]);
                let mut out = [0.0];
                p.eval_batch_real(&[&q[0], &q[1], &q[2]], &mut out);
                out[0]
            };
            if crate::solve::form::degree(&parts[i], &[vars[v]], &vars, row.params).is_none_or(|d| d > 1) {
                return None;
            }
            let (a, b, c) = (at(0.31), at(-1.7), at(2.9));
            (a.is_finite() && a != 0.0 && (a - b).abs() <= 1e-12 * a.abs() && (a - c).abs() <= 1e-12 * a.abs()).then_some((i, v, slope))
        })?;
        // 1 次式 s·v + 残り = Y を v について解く。Y は逆の写像の i 番目の変数（途中の名前 ` Y0` など。最後に x, y, z にする）
        let put = |e: &Expr| e.substitute(&|n| vars.iter().position(|x| *x == n).and_then(|k| if k == v { Some(Expr::Num(0.0)) } else { found[k].clone() }));
        let answer = bin(BinOp::Div, bin(BinOp::Sub, var(&format!(" Y{i}")), put(&parts[i])), put(&slope));
        found[v] = Some(answer);
        used[i] = true;
    }
    let back = |e: Expr| e.substitute(&|n| (0..3).find(|k| n == format!(" Y{k}")).map(|k| var(vars[k])));
    let [a, b, c] = found;
    Some([back(a?), back(b?), back(c?)])
}

/// 式で計算する写像の命令。渡された写像 k の式は 2k 番、逆の式は 2k + 1 番
struct Sets(Vec<Option<ProgramSet>>);

/// 使う写像 1 つ（渡された写像の番号と、逆か）
#[derive(Clone, Copy)]
struct Step {
    map: usize,
    back: bool,
}

impl Sets {
    fn new(maps: &[Map], row: &Row) -> Result<Sets, String> {
        let mut out = Vec::new();
        for m in maps {
            let compile = |parts: &[Expr; 3]| parts.iter().map(|p| row.compile(p, &["x", "y", "z"])).collect::<Result<Vec<_>, _>>().map(|v| ProgramSet::new(&v));
            let known = m.affine.is_some() || m.moebius.is_some();
            out.push(if known { None } else { Some(compile(&m.parts)?) });
            out.push(if known || m.complex { None } else { solve(&m.parts, row).and_then(|b| compile(&b).ok()) });
        }
        Ok(Sets(out))
    }

    fn send(&self, k: usize, points: &[V3]) -> Vec<V3> {
        let Some(Some(set)) = self.0.get(k) else { return vec![[f64::NAN; 3]; points.len()] };
        let columns = [0, 1, 2].map(|j| points.iter().map(|p| p[j]).collect::<Vec<f64>>());
        let mut out = Vec::with_capacity(3 * points.len());
        set.eval_points(&[&columns[0], &columns[1], &columns[2]], points.len(), &mut out);
        out.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect()
    }

    /// 写像と逆の並び。逆が無い写像は `inverse` が `None`
    fn rule<'a>(&self, maps: &[Map], shape: &Shape, flat: bool, send: &'a dyn Fn(usize, &[V3]) -> Vec<V3>) -> (Rule<'a>, Vec<Step>) {
        // 全部が 1 次なら行列、全部が 1 次分数にできれば 1 次分数の係数で比べる
        let affine = maps.iter().all(|m| m.affine.is_some());
        let gen = |k: usize, m: &Map| match (&m.affine, &m.moebius) {
            (Some(a), _) if affine => Gen::Affine(*a),
            (_, Some(m)) => Gen::Moebius(*m),
            (Some(a), _) => Gen::Affine(*a),
            _ => Gen::Other(2 * k),
        };
        let (mut gens, mut steps): (Vec<Gen>, Vec<Step>) = (Vec::new(), Vec::new());
        for (k, m) in maps.iter().enumerate() {
            let g = gen(k, m);
            gens.push(g);
            steps.push(Step { map: k, back: false });
            let back = match g {
                Gen::Affine(a) => a.inverse().map(Gen::Affine),
                Gen::Moebius(m) => Some(Gen::Moebius(m.inverse())),
                Gen::Other(k) => self.0[k + 1].is_some().then_some(Gen::Other(k + 1)),
            };
            if let Some(b) = back {
                gens.push(b);
                steps.push(Step { map: k, back: true });
            }
        }
        let make = |gens: Vec<Gen>| Rule { inverse: vec![None; gens.len()], gens, center: shape.center, radius: shape.radius, flat, other: send };
        let test = make(gens.clone());
        let twin = |a: usize, b: usize| test.undoes(a, b) && test.undoes(b, a);
        // 自分が自分の逆の写像（裏返し）には、逆を足さない。式で解いた逆は、検査点で戻るときだけ使う
        let keep: Vec<usize> = (0..gens.len()).filter(|&k| !steps[k].back || (!twin(k - 1, k - 1) && twin(k - 1, k))).collect();
        let mut rule = make(keep.iter().map(|&k| gens[k]).collect());
        rule.inverse = keep.iter().map(|&a| [a].into_iter().chain(keep.iter().copied()).find(|&b| twin(a, b)).and_then(|b| keep.iter().position(|&k| k == b))).collect();
        (rule, keep.iter().map(|&k| steps[k]).collect())
    }
}

// ---------------------------------------------------------------------------
// もとの図形
// ---------------------------------------------------------------------------

/// 図形を、離れても見分けのつかない細かさに減らしたもの
struct Lod {
    /// もとの図形とのずれの上限
    tol: f64,
    lines: Vec<Vec<V3>>,
    /// 塗りの縁（画面の範囲で切った所は入れない）
    edges: Vec<Vec<V3>>,
    fills: Vec<[V3; 3]>,
}

struct Shape {
    /// 細かい順
    lods: Vec<Lod>,
    dots: Vec<V3>,
    center: V3,
    /// 大きさの半分（点 1 つなら 1）
    radius: f64,
    /// 点だけか
    only_dots: bool,
    /// 位置と大きさを見るための点
    samples: Vec<V3>,
}

const NOWHERE: [V3; 2] = [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]];

fn grow(b: &mut [V3; 2], p: V3) {
    if p.iter().all(|v| v.is_finite()) {
        for k in 0..3 {
            b[0][k] = b[0][k].min(p[k]);
            b[1][k] = b[1][k].max(p[k]);
        }
    }
}

fn extent(b: &[V3; 2]) -> f64 {
    (0..3).map(|k| (b[1][k] - b[0][k]).max(0.0)).fold(0.0, f64::max)
}

fn triples(v: &[f64]) -> impl Iterator<Item = V3> + '_ {
    v.chunks_exact(3).map(|p| [p[0], p[1], p[2]])
}

fn bounds(f: &Figure) -> [V3; 2] {
    let mut b = NOWHERE;
    triples(&f.lines).chain(triples(&f.fills)).chain(f.points.iter().copied()).for_each(|p| grow(&mut b, p));
    b
}

/// 図形の全体を、表示範囲に依らずに作る。限りの無い図形は、写した先が画面に入る分だけ広く取る
fn whole(name: &str, row: &Row, bends: bool) -> Result<Shape, String> {
    let cube = |h: f64| [-h, h, -h, h, -h, h];
    let axes = if row.flat { 2 } else { 3 };
    let reach = row.view[..2 * axes].iter().fold(0.0f64, |m, v| m.max(v.abs()));
    // 見つかるまで、範囲を替えて探す
    let mut first = figure_in(name, row, &cube(10.0)).map(|f| (f, 10.0));
    for h in [1.0, 100.0, 0.1, 1000.0] {
        if first.is_ok() {
            break;
        }
        if let Ok(f) = figure_in(name, row, &cube(h)) {
            first = Ok((f, h));
        }
    }
    let (mut figure, mut h) = first?;
    // 範囲の端に届いた側（軸ごとに下・上）
    let touched = |b: &[V3; 2], h: f64| -> Vec<[bool; 2]> { (0..axes).map(|k| [b[0][k] <= -h * 0.999, b[1][k] >= h * 0.999]).collect() };
    let any = |t: &[[bool; 2]]| t.iter().flatten().any(|v| *v);
    for _ in 0..2 {
        if any(&touched(&bounds(&figure), h)) {
            h *= 4.0;
            figure = figure_in(name, row, &cube(h))?;
        }
    }
    // 図形をぴったり囲む範囲（中の升の細かさを図形に合わせる）
    let tight = |b: &[V3; 2], limit: f64, sides: &[[bool; 2]]| {
        let pad = 0.03 * extent(b).max(1e-9);
        let mut out = cube(limit);
        for k in 0..axes {
            if !sides[k][0] {
                out[2 * k] = (b[0][k] - pad).max(-limit);
            }
            if !sides[k][1] {
                out[2 * k + 1] = (b[1][k] + pad).min(limit);
            }
        }
        out
    };
    let sides = touched(&bounds(&figure), h);
    let mut parts: Vec<(Figure, Vec<(usize, f64)>)> = Vec::new();
    if !any(&sides) {
        // 点は範囲に依らない
        if !figure.fills.is_empty() || !figure.lines.is_empty() {
            figure = figure_in(name, row, &tight(&bounds(&figure), h, &sides)).unwrap_or(figure);
        }
        parts.push((figure, Vec::new()));
    } else {
        // 回して画面に入る分（1 次）。曲がる写像では、遠くが画面の近くへ来るので、外側も足す
        let near = if bends { reach.max(2.0) * 1.5 } else { reach.max(1.0) * 3.0 };
        let inner = figure_in(name, row, &cube(near)).unwrap_or(figure);
        let sides = touched(&bounds(&inner), near);
        let area = tight(&bounds(&inner), near, &sides);
        let inner = figure_in(name, row, &area).unwrap_or(inner);
        let cuts = |a: &[f64; 6]| (0..2 * axes).map(|k| (k / 2, a[k])).collect::<Vec<_>>();
        parts.push((inner, cuts(&area)));
        if bends && row.flat {
            let far = 200.0 * near;
            let (x, y) = (sides[0], sides[1]);
            let wide = [if x[0] { -far } else { area[0] }, if x[1] { far } else { area[1] }];
            let boxes = [
                (y[1], [wide[0], wide[1], near, far, -near, near]),
                (y[0], [wide[0], wide[1], -far, -near, -near, near]),
                (x[1], [near, far, area[2], area[3], -near, near]),
                (x[0], [-far, -near, area[2], area[3], -near, near]),
            ];
            for (_, a) in boxes.into_iter().filter(|b| b.0) {
                if let Ok(mut f) = figure_in(name, row, &a) {
                    // 範囲に依らない線（媒介変数の曲線）は 1 回だけ
                    if f.lines == parts[0].0.lines {
                        f.lines.clear();
                    }
                    parts.push((f, cuts(&a)));
                }
            }
        }
    }
    // 空間の面: 小さく見える写しに使う粗い網目を 3 つ。範囲を広げるほど、図形を横切る升が減る（曲がり方に見合うずれは [`Lod::tol`] より小さい）
    let mut rough = Vec::new();
    if !row.flat && !parts[0].0.fills.is_empty() {
        let quick = Row { source: row.source, params: row.params, space: row.space, view: row.view, flat: false, coarse: true, draw: true, settings: row.settings };
        let b = bounds(&parts[0].0);
        let limits = parts[0].1.iter().map(|c| c.1).collect::<Vec<_>>();
        for wide in [1.5, 3.0, 5.0] {
            let area = match limits[..] {
                // 範囲で切った図形は、同じ範囲で（広げると、図形も広がる）
                [a, b, c, d, e, f] => [a, b, c, d, e, f],
                _ => [0, 1, 2, 3, 4, 5].map(|k| (b[0][k / 2] + b[1][k / 2]) / 2.0 + if k % 2 == 0 { -0.53 } else { 0.53 } * wide * extent(&b)),
            };
            match figure_in(name, &quick, &area) {
                Ok(f) if !f.fills.is_empty() => rough.push(f),
                _ => break,
            }
        }
    }
    Ok(Shape::new(parts, &rough, row))
}

/// 切れ目で分けた線
fn runs(v: &[f64]) -> Vec<Vec<V3>> {
    triples(v).collect::<Vec<_>>().split(|p| !p.iter().all(|v| v.is_finite())).filter(|r| r.len() > 1).map(<[V3]>::to_vec).collect()
}

impl Shape {
    fn new(parts: Vec<(Figure, Vec<(usize, f64)>)>, rough: &[Figure], row: &Row) -> Shape {
        // 大きさは、遠くへ足した分を入れずに決める
        let b = bounds(&parts[0].0);
        let size = extent(&b);
        let center = [0, 1, 2].map(|k| (b[0][k] + b[1][k]) / 2.0);
        // 点は全部の部分に同じものが入る
        let mut dots: Vec<V3> = Vec::new();
        for p in parts.iter().flat_map(|(f, _)| &f.points) {
            if !dots.contains(p) {
                dots.push(*p);
            }
        }
        let flat = |p: &V3| [p[0], p[1]];
        let lift = |p: &V2| [p[0], p[1], 0.0];
        let lines: Vec<Vec<V3>> = parts.iter().flat_map(|(f, _)| runs(&f.lines)).collect();
        // 平面の塗りは縁だけを覚えて、細かさごとに塗り直す。空間の面は三角形のまま
        let meshes: Vec<Vec<[V3; 3]>> = parts.iter().map(|(f, _)| triples(&f.fills).collect::<Vec<_>>().chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect()).collect();
        let loops: Vec<Option<Vec<Vec<V3>>>> = meshes
            .iter()
            .map(|m| {
                if !row.flat || m.is_empty() {
                    return None;
                }
                let m: Vec<[V2; 3]> = m.iter().map(|t| [flat(&t[0]), flat(&t[1]), flat(&t[2])]).collect();
                let edge = outline(&m);
                let (old, new) = (area(&m), area(&fill(&edge)));
                // 縁をつなげない網目（升の大きさの変わる所の隙間など）は、三角形のまま使う
                (edge.iter().all(|l| l[0] == l[l.len() - 1]) && (old - new).abs() <= 1e-3 * old).then(|| edge.iter().map(|l| l.iter().map(lift).collect()).collect())
            })
            .collect();
        let lods: Vec<Lod> = [2e-5, 1.0 / 4000.0, 1.0 / 400.0, 1.0 / 60.0]
            .iter()
            .enumerate()
            .map(|(k, t)| {
                let tol = t * size;
                let (mut fills, mut edges) = (Vec::new(), Vec::new());
                for ((mesh, loops), (_, cuts)) in meshes.iter().zip(&loops).zip(&parts) {
                    let Some(loops) = loops else {
                        match k.checked_sub(1).and_then(|k| rough.get(k)) {
                            Some(f) => fills.extend(triples(&f.fills).collect::<Vec<_>>().chunks_exact(3).map(|t| [t[0], t[1], t[2]])),
                            None => fills.extend(mesh.iter().copied()),
                        }
                        continue;
                    };
                    let thinned: Vec<Vec<V3>> = loops.iter().map(|l| thin(l, tol)).collect();
                    let filled = fill(&thinned.iter().map(|l| l.iter().map(flat).collect()).collect::<Vec<_>>());
                    fills.extend(filled.iter().map(|t| [lift(&t[0]), lift(&t[1]), lift(&t[2])]));
                    // 範囲で切った所の線は、図形の縁ではない
                    let cut = |p: &V3, q: &V3| cuts.iter().any(|(k, v)| [p, q].iter().all(|p| (p[*k] - v).abs() <= 1e-6 * size.max(v.abs())));
                    for l in &thinned {
                        let mut run: Vec<V3> = Vec::new();
                        for e in l.windows(2) {
                            if cut(&e[0], &e[1]) {
                                edges.push(std::mem::take(&mut run));
                            } else {
                                if run.is_empty() {
                                    run.push(e[0]);
                                }
                                run.push(e[1]);
                            }
                        }
                        edges.push(run);
                    }
                }
                edges.retain(|r| r.len() > 1);
                Lod { tol, lines: lines.iter().map(|l| thin(l, tol)).collect(), edges, fills }
            })
            .collect();
        let middle = &lods[2];
        let all: Vec<V3> = middle.lines.iter().flatten().chain(middle.edges.iter().flatten()).chain(middle.fills.iter().flatten()).chain(&dots).copied().collect();
        let step = all.len().div_ceil(48).max(1);
        // 端の 6 つの点も必ず入れる
        let ends = (0..3).flat_map(|k| [all.iter().min_by(|p, q| p[k].total_cmp(&q[k])), all.iter().max_by(|p, q| p[k].total_cmp(&q[k]))]).flatten().copied();
        let samples = all.iter().copied().step_by(step).chain(ends).collect();
        let radius = if size > 0.0 { size / 2.0 } else { 1.0 };
        Shape { only_dots: lines.is_empty() && meshes.iter().all(Vec::is_empty), lods, dots, center, radius, samples }
    }
}

// ---------------------------------------------------------------------------
// 写す
// ---------------------------------------------------------------------------

/// 描いた形 1 つ
#[derive(Clone)]
struct Drawn {
    copy: u32,
    /// 図形として同じになった、ほかの写し
    also: Vec<u32>,
    /// 塗り・縁・線・点の層の、始まりと終わりの頂点
    from: [u32; 4],
    to: [u32; 4],
    middle: V3,
    size: f64,
}

/// 途中で止められる計算の状態
#[derive(Clone)]
struct Work {
    shape: Rc<Shape>,
    closure: Closure,
    /// 次に描く写し
    next: usize,
    drawn: Vec<Drawn>,
    /// 塗り・縁・線・点の頂点（画面の軸に合わせた座標）
    layers: [Vec<f64>; 4],
    /// 形を探すための表
    table: BTreeMap<i64, Vec<u32>>,
    /// 描かなかった写しの数（画面の外・小さすぎる）
    hidden: u64,
    /// 前の長さまでに、画面に出た写しの数と、新しく出なかった長さが続いた数
    seen: u64,
    quiet: usize,
    finished: bool,
}

fn size_of_view(row: &Row) -> f64 {
    let axes = if row.flat { 2 } else { 3 };
    (0..axes).map(|k| row.view[2 * k + 1] - row.view[2 * k]).fold(0.0, f64::max).max(f64::MIN_POSITIVE)
}

/// 自動のとき、これ以上写しても図がほとんど変わらないか・もう十分に多いか
fn enough(work: &Work, row: &Row) -> bool {
    let less = if row.coarse { 4 } else { 1 };
    let vertices: usize = work.layers.iter().map(|l| l.len() / 3).sum();
    let copies = work.next;
    let filled = work.quiet >= 3 && copies >= 200 && (!work.drawn.is_empty() || copies >= AUTO[2] / 4);
    filled || work.drawn.len() >= AUTO[0] / less || vertices >= AUTO[1] / less || copies >= AUTO[2] / less
}

/// 語の長さの順に写しを増やして描く。最後まで行ったら真
fn compute(work: &mut Work, rule: &Rule, row: &Row) -> bool {
    let job = timing::job();
    let limit = Some(row.settings.number("length", 0.0)).filter(|n| *n >= 1.0).map(|n| n as usize);
    while !work.finished {
        let level = work.closure.ends[work.closure.length()];
        if work.next < level {
            work.add(work.next, rule, row);
            work.next += 1;
        } else if work.closure.closed {
            work.finished = true;
        } else if work.closure.step(rule) && !work.closure.closed {
            // 次の長さを数え終わった所で、そこまで描くかを決める（描かずに止めるときも、閉じたかどうかは確かめてある）
            let now = work.next as u64 - work.hidden;
            work.quiet = if now > work.seen { 0 } else { work.quiet + 1 };
            work.seen = now;
            if limit.map_or_else(|| enough(work, row), |n| work.closure.length() > n) {
                work.closure.ends.pop();
                work.finished = true;
            }
        }
        if !work.finished && job.out_of_time() {
            return false;
        }
    }
    true
}

impl Work {
    fn new(shape: Rc<Shape>, rule: &Rule) -> Work {
        Work { shape, closure: Closure::new(rule), next: 0, drawn: Vec::new(), layers: Default::default(), table: BTreeMap::new(), hidden: 0, seen: 0, quiet: 0, finished: false }
    }

    /// 写し k を描く（画面の外・小さすぎるものは数えるだけ。同じ形があれば、そこに道を足す）
    fn add(&mut self, k: usize, rule: &Rule, row: &Row) {
        let shape = self.shape.clone();
        let image = self.closure.copies[k].image.clone();
        let word = if matches!(image, Image::Sampled(_)) { self.closure.word(k) } else { Vec::new() };
        let send = |points: &[V3]| -> Vec<P3> { rule.carry(&image, &word, points).iter().map(|p| if p.iter().all(|v| v.is_finite()) { row.place(p) } else { BREAK }).collect() };
        let view = size_of_view(row);
        // 位置・大きさ・いちばん伸びる所の倍率
        let small = shape.radius * 1e-5;
        let beside: Vec<V3> = shape.samples.iter().flat_map(|p| [*p, [p[0] + small, p[1], p[2]], [p[0], p[1] + small, p[2]]]).collect();
        let sent = send(&beside);
        let (mut b, mut scale, mut broken) = (NOWHERE, 0.0f64, false);
        for s in sent.chunks_exact(3) {
            grow(&mut b, s[0]);
            broken |= !s[0][0].is_finite();
            for q in &s[1..] {
                let d = (0..3).map(|k| (q[k] - s[0][k]).powi(2)).sum::<f64>().sqrt() / small;
                scale = if d.is_finite() { scale.max(d) } else { f64::INFINITY };
            }
        }
        let size = extent(&b);
        let straight = matches!(image, Image::Affine(_));
        let pad = 0.02 * view + if straight { 0.0 } else { 0.1 * size.min(view) };
        let axes = if row.flat { 2 } else { 3 };
        let outside = !broken && (0..axes).any(|k| b[1][k] < row.view[2 * k] - pad || b[0][k] > row.view[2 * k + 1] + pad);
        let tiny = !shape.only_dots && size < view / 1000.0;
        if b[0][0] > b[1][0] || outside || tiny {
            self.hidden += 1;
            return;
        }
        // ずれが画面の 1/3 画素ほどになる、いちばん粗いもの
        let tol = view * if row.coarse { 1.5e-3 } else { 4e-4 };
        let lod = shape.lods.iter().rev().find(|l| l.tol * scale <= tol).unwrap_or(&shape.lods[0]);
        let from = self.starts();
        let bend = Bend { send: &send, tol, view: row.view, size: view, axes };
        for (layer, list) in [(1, &lod.edges), (2, &lod.lines)] {
            for r in list {
                let line = if straight { send(r) } else { bend.line(r) };
                if line.iter().any(|p| p[0].is_finite()) {
                    self.layers[layer].extend(line.iter().chain([&BREAK]).flatten());
                }
            }
        }
        if straight {
            let flat: Vec<V3> = lod.fills.iter().flatten().copied().collect();
            self.layers[0].extend(send(&flat).iter().flatten());
        } else {
            bend.fills(&lod.fills, &mut self.layers[0]);
        }
        self.layers[3].extend(send(&shape.dots).iter().filter(|p| p[0].is_finite()).flatten());
        let to = self.starts();
        if from == to {
            self.hidden += 1;
            return;
        }
        let mut new = Drawn { copy: k as u32, also: Vec::new(), from, to, middle: [0.0; 3], size: 0.0 };
        (new.middle, new.size) = self.measure(&new);
        // 同じ所の同じ形を探す。画面で見分けのつかない差（1 画素ほど）までを同じとみなす
        let (loose, pixel) = if row.flat { (0.006, 1e-3) } else { (0.03, 5e-3) };
        let near = (loose * new.size).min(pixel * view).max(1e-9 * (view + new.middle.iter().fold(0.0f64, |m, v| m.max(v.abs()))));
        let h = 0.613 * new.middle[0] + 0.871 * new.middle[1] + 0.457 * new.middle[2];
        let same = self.table.range(order(h - 2.0 * near)..=order(h + 2.0 * near)).flat_map(|(_, v)| v).copied().find(|&j| self.same(&new, &self.drawn[j as usize], near));
        if let Some(j) = same {
            self.drawn[j as usize].also.push(k as u32);
            for (l, n) in self.layers.iter_mut().zip(from) {
                l.truncate(3 * n as usize);
            }
            return;
        }
        self.table.entry(order(h)).or_default().push(self.drawn.len() as u32);
        self.drawn.push(new);
    }

    fn starts(&self) -> [u32; 4] {
        [0, 1, 2, 3].map(|k| (self.layers[k].len() / 3) as u32)
    }

    fn part(&self, d: &Drawn, layer: usize) -> Vec<P3> {
        triples(&self.layers[layer][3 * d.from[layer] as usize..3 * d.to[layer] as usize]).collect()
    }

    /// 形の重心（塗りは面積、線は長さ、点は個数の重み）と大きさ。網目の切り方に依らない
    fn measure(&self, d: &Drawn) -> (V3, f64) {
        let (mut b, mut sum, mut weight) = (NOWHERE, [0.0; 3], 0.0);
        let mut add = |w: f64, p: V3| {
            if w.is_finite() && p.iter().all(|v| v.is_finite()) {
                weight += w;
                (0..3).for_each(|k| sum[k] += w * p[k]);
            }
        };
        let (fills, lines, dots) = (self.part(d, 0), self.part(d, 2), self.part(d, 3));
        fills.iter().chain(&lines).chain(&dots).for_each(|p| grow(&mut b, *p));
        if !fills.is_empty() {
            for t in fills.chunks_exact(3) {
                let (u, v) = ([0, 1, 2].map(|k| t[1][k] - t[0][k]), [0, 1, 2].map(|k| t[2][k] - t[0][k]));
                let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
                add(n.iter().map(|v| v * v).sum::<f64>().sqrt(), [0, 1, 2].map(|k| (t[0][k] + t[1][k] + t[2][k]) / 3.0));
            }
        } else if !lines.is_empty() {
            for e in lines.windows(2) {
                add((0..3).map(|k| (e[1][k] - e[0][k]).powi(2)).sum::<f64>().sqrt(), [0, 1, 2].map(|k| (e[0][k] + e[1][k]) / 2.0));
            }
        } else {
            dots.iter().for_each(|p| add(1.0, *p));
        }
        (if weight > 0.0 { sum.map(|v| v / weight) } else { b[0] }, extent(&b))
    }

    /// 2 つの形が、`near` より離れずに重なるか（どちらの点も、もう片方の上にある）
    fn same(&self, a: &Drawn, b: &Drawn, near: f64) -> bool {
        if (0..3).any(|k| (a.middle[k] - b.middle[k]).abs() > near) || (a.size - b.size).abs() > 2.0 * near {
            return false;
        }
        // 平面の塗りは縁、空間の面は三角形で比べる
        let layers = |d: &Drawn| (0..4).filter(|&l| d.from[l] < d.to[l] && !(l == 0 && d.from[1] < d.to[1])).collect::<Vec<_>>();
        if layers(a) != layers(b) {
            return false;
        }
        let covered = |a: &Drawn, b: &Drawn| {
            layers(a).into_iter().all(|l| {
                let (p, q) = (self.part(a, l), self.part(b, l));
                let points: Vec<&P3> = p.iter().filter(|p| p[0].is_finite()).collect();
                points.iter().step_by(points.len().div_ceil(24).max(1)).all(|p| match l {
                    0 => q.chunks_exact(3).any(|t| from_triangle(**p, t) <= near),
                    3 => q.iter().any(|q| from_segment(**p, *q, *q) <= near),
                    _ => q.windows(2).any(|e| from_segment(**p, e[0], e[1]) <= near),
                })
            })
        };
        covered(a, b) && covered(b, a)
    }
}

/// 点と三角形の距離
fn from_triangle(p: V3, t: &[P3]) -> f64 {
    let sub = |a: V3, b: V3| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let dot = |a: V3, b: V3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let (u, v, w) = (sub(t[1], t[0]), sub(t[2], t[0]), sub(p, t[0]));
    let (uu, uv, vv, wu, wv) = (dot(u, u), dot(u, v), dot(v, v), dot(w, u), dot(w, v));
    let d = uu * vv - uv * uv;
    if d > 0.0 {
        let (s, r) = ((vv * wu - uv * wv) / d, (uu * wv - uv * wu) / d);
        if s >= 0.0 && r >= 0.0 && s + r <= 1.0 {
            let foot = [0, 1, 2].map(|k| w[k] - s * u[k] - r * v[k]);
            return dot(foot, foot).sqrt();
        }
    }
    [(0, 1), (1, 2), (2, 0)].iter().map(|&(a, b)| from_segment(p, t[a], t[b])).fold(f64::INFINITY, f64::min)
}

/// 曲がる写像で写す: 写した先で曲がる辺を、真ん中で分けていく
struct Bend<'a> {
    send: &'a dyn Fn(&[V3]) -> Vec<P3>,
    tol: f64,
    view: [f64; 6],
    size: f64,
    axes: usize,
}

fn half(a: V3, b: V3) -> V3 {
    [0, 1, 2].map(|k| (a[k] + b[k]) / 2.0)
}

/// 写し 1 つの曲がった辺・面を分ける数の上限（メモリの守り。何千倍にも引き伸ばす写像 (y,-x+20y+y²) では、どこまで分けても曲がって見える）
const MOST_PIECES: usize = 1 << 18;

impl Bend<'_> {
    /// 辺 ab（写り先 a, b、真ん中の写り先 m）を分けるか
    fn curved(&self, a: P3, b: P3, m: P3) -> bool {
        if ![a, b, m].iter().flatten().all(|v| v.is_finite()) {
            return true;
        }
        // 3 点とも画面の同じ側の外なら、曲がりは見えない
        let out = 0.1 * self.size;
        if (0..self.axes).any(|k| [a, b, m].iter().all(|p| p[k] < self.view[2 * k] - out) || [a, b, m].iter().all(|p| p[k] > self.view[2 * k + 1] + out)) {
            return false;
        }
        from_segment(m, a, b) > self.tol
    }

    fn line(&self, run: &[V3]) -> Vec<P3> {
        // (もとの点, 写り先, この点までの辺をもう調べたか)
        let mut now: Vec<(V3, P3, bool)> = run.iter().copied().zip((self.send)(run)).map(|(p, q)| (p, q, false)).collect();
        for depth in 0..14 {
            let mids: Vec<V3> = (1..now.len()).filter(|&k| !now[k].2).map(|k| half(now[k - 1].0, now[k].0)).collect();
            if mids.is_empty() || now.len() > MOST_PIECES {
                break;
            }
            let sent = (self.send)(&mids);
            let mut found = mids.into_iter().zip(sent);
            let mut next = Vec::with_capacity(2 * now.len());
            for k in 0..now.len() {
                let (p, q, done) = now[k];
                match (k > 0 && !done).then(|| found.next()).flatten() {
                    // 初めの 2 回はいつも分ける（真ん中だけが、たまたま弦の上にある曲がり方を見落とさない）
                    Some((m, w)) if depth < 2 || self.curved(now[k - 1].1, q, w) => next.extend([(m, w, false), (p, q, false)]),
                    _ => next.push((p, q, true)),
                }
            }
            now = next;
        }
        // 最後まで分けても遠く離れたままの所（値の飛ぶ所）は切る
        let mut out: Vec<P3> = Vec::with_capacity(now.len());
        for (k, (_, q, done)) in now.iter().enumerate() {
            if k > 0 && !done && from_segment(*q, now[k - 1].1, now[k - 1].1) > 0.2 * self.size {
                out.push(BREAK);
            }
            out.push(*q);
        }
        out
    }

    fn fills(&self, list: &[[V3; 3]], out: &mut Vec<f64>) {
        const DEPTH: usize = 9;
        let flat: Vec<V3> = list.iter().flatten().copied().collect();
        let sent = (self.send)(&flat);
        let mut now: Vec<([V3; 3], [P3; 3])> = list.iter().copied().zip(sent.chunks_exact(3).map(|t| [t[0], t[1], t[2]])).collect();
        for depth in 0..=DEPTH {
            if now.is_empty() {
                return;
            }
            let last = depth == DEPTH || now.len() > MOST_PIECES;
            let mids: Vec<V3> = now.iter().flat_map(|(t, _)| [half(t[0], t[1]), half(t[1], t[2]), half(t[2], t[0])]).collect();
            let sent = (self.send)(&mids);
            let mut next = Vec::new();
            for (k, (t, q)) in now.iter().enumerate() {
                let (m, n) = (&mids[3 * k..3 * k + 3], &sent[3 * k..3 * k + 3]);
                // 辺ごとに決める（隣の三角形と同じ答えになるので、隙間ができない）
                let cut = [0, 1, 2].map(|e| self.curved(q[e], q[(e + 1) % 3], n[e]));
                let count = cut.iter().filter(|c| **c).count();
                if count == 0 || last {
                    // 最後まで曲がったままの大きな三角形は、値の飛ぶ所をまたいでいる
                    let whole = q.iter().flatten().all(|v| v.is_finite());
                    let torn = count > 0 && (0..3).any(|e| from_segment(q[e], q[(e + 1) % 3], q[(e + 1) % 3]) > 0.2 * self.size);
                    if whole && !torn {
                        out.extend(q.iter().flatten());
                    }
                    continue;
                }
                let mut push = |a: [(V3, P3); 3]| next.push((a.map(|p| p.0), a.map(|p| p.1)));
                let v = |e: usize| (t[e % 3], q[e % 3]);
                let w = |e: usize| (m[e % 3], n[e % 3]);
                match count {
                    3 => {
                        push([v(0), w(0), w(2)]);
                        push([w(0), v(1), w(1)]);
                        push([w(2), w(1), v(2)]);
                        push([w(0), w(1), w(2)]);
                    }
                    2 => {
                        // 分けない辺 e の向かいの頂点が e + 2
                        let e = cut.iter().position(|c| !c).unwrap_or(0);
                        push([v(e + 2), w(e + 2), w(e + 1)]);
                        push([v(e), v(e + 1), w(e + 1)]);
                        push([v(e), w(e + 1), w(e + 2)]);
                    }
                    _ => {
                        let e = cut.iter().position(|c| *c).unwrap_or(0);
                        push([v(e), w(e), v(e + 2)]);
                        push([w(e), v(e + 1), v(e + 2)]);
                    }
                }
            }
            now = next;
        }
    }
}

// ---------------------------------------------------------------------------
// 絵
// ---------------------------------------------------------------------------

/// 数の並び（長ければ途中を省く）
fn listed(v: &[usize]) -> String {
    let text = |v: &[usize]| v.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", ");
    if v.len() <= 14 {
        text(v)
    } else {
        format!("{}, …, {}", text(&v[..10]), text(&v[v.len() - 2..]))
    }
}

/// 写しが裏返っているか
fn flipped(image: &Image, word: &[u16], rule: &Rule, shape: &Shape) -> bool {
    match image {
        Image::Affine(a) => a.det() < 0.0,
        Image::Moebius(m) => m.bar,
        Image::Sampled(_) => {
            // 中心の近くの小さな四面体の向き
            let h = 1e-4 * shape.radius;
            let c = [0, 1, 2].map(|k| shape.center[k] + 0.0137 * shape.radius * [1.0, 1.7, 0.6][k]);
            let p = rule.carry(image, word, &[c, [c[0] + h, c[1], c[2]], [c[0], c[1] + h, c[2]], [c[0], c[1], c[2] + h]]);
            let d = |k: usize| [0, 1, 2].map(|j| p[k][j] - p[0][j]);
            Affine { m: [d(1), d(2), d(3)], b: [0.0; 3] }.det() < 0.0
        }
    }
}

fn draw(work: Work, rule: &Rule, steps: &[Step], maps: &[Map], name: &str, title: String, row: &Row) -> Scene {
    let c = &work.closure;
    let count = timing::count_text(c.ends[c.length()] as f64);
    let group = c.is_group(rule);
    let mut scene = Scene::new(if c.closed {
        format!("{title}: {count} 個で閉じた{}", if group { format!("（群の大きさ {count}）") } else { String::new() })
    } else {
        format!("{title}: 語の長さ {} まで {count} 個", c.length())
    });
    let fresh: Vec<usize> = (0..=c.length()).map(|n| c.fresh(n)).collect();
    scene.note(format!("語の長さごとの新しい写し（長さ 0 から）: {}", listed(&fresh)));
    if !c.closed {
        let more = if row.settings.number("length", 0.0) >= 1.0 { "" } else { "。もっと先は ⚙「語の長さ」で" };
        scene.note(format!("まだ閉じていません（次の長さにも新しい写しがあります）{more}"));
    }
    if work.drawn.iter().any(|d| !d.also.is_empty()) {
        let place = if work.hidden > 0 { "画面の中の" } else { "" };
        let shapes = timing::count_text(work.drawn.len() as f64);
        scene.note(format!("写しの数は、点の移し方で数えています。図形として重なる写しがあるので、{place}形は {shapes} 個（重なる写しは 1 回だけ描く）"));
    }
    if work.hidden > 0 {
        scene.note(format!("画面の外か、1 画素より小さい写し {} 個は描いていません", timing::count_text(work.hidden as f64)));
    }
    let once: Vec<&str> = (0..rule.gens.len()).filter(|&k| rule.inverse[k].is_none()).map(|k| maps[steps[k].map].name.as_str()).collect();
    if !once.is_empty() && !group {
        scene.note(format!("{} は逆が求まらないので、逆を使わずに写しています", once.join(", ")));
    }
    if c.lost > 0 {
        scene.note("値の無い所・計算できないほど遠くへ出る写しは除いています");
    }
    if matches!(c.copies[0].image, Image::Sampled(_)) {
        scene.note("1 次でも 1 次分数でもない写像があるので、同じ写しかは、決めた 8 つの検査点の写り先で見分けています");
    }
    if work.drawn.is_empty() {
        return scene;
    }

    // 札: もとの図形からの道（外側に使ったものが左。右から順に使う）
    let step_name = |g: u16| {
        let s = steps[g as usize];
        format!("{}{}", maps[s.map].name, if s.back { "⁻¹" } else { "" })
    };
    let way = |k: u32| {
        if k == 0 {
            return format!("もとの図形 {}", label(name));
        }
        c.word(k as usize).iter().map(|g| step_name(*g)).collect::<Vec<_>>().join(" ")
    };
    let tags: Vec<String> = work
        .drawn
        .iter()
        .map(|d| {
            let more = if d.also.len() > 3 { " = …" } else { "" };
            [d.copy].iter().chain(d.also.iter().take(3)).map(|k| way(*k)).collect::<Vec<_>>().join(" = ") + more
        })
        .collect();
    let color = row.settings.text("color").unwrap_or("length");
    // 画面に写しの出る、いちばん長い語（前の形に重なる写しも入れる）
    let longest = work.drawn.iter().flat_map(|d| d.also.iter().chain([&d.copy])).map(|k| c.copies[*k as usize].length).max().unwrap_or(0) as usize;
    let value = |d: &Drawn| -> f32 {
        let copy = &c.copies[d.copy as usize];
        match color {
            "last" if copy.length > 0 => (steps[copy.last as usize].map + 1) as f32,
            "last" => 0.0,
            "flip" => f32::from(u8::from(flipped(&copy.image, &c.word(d.copy as usize), rule, &work.shape))),
            _ => copy.length as f32,
        }
    };
    let values: Vec<f32> = if color == "none" { Vec::new() } else { work.drawn.iter().map(value).collect() };
    let palette = if color == "length" && longest >= CLASS_COLORS { Palette::Value } else { Palette::Class };
    let mut targets = Vec::new();
    for (l, points) in work.layers.into_iter().enumerate() {
        if points.is_empty() {
            continue;
        }
        let mut layer = Layer { role: if l == 1 { Role::Aux } else { Role::Main }, points, palette, ..Default::default() };
        layer.pieces = work.drawn.iter().map(|d| d.from[l]).collect();
        layer.tags = tags.clone();
        for (d, v) in work.drawn.iter().zip(&values) {
            layer.values.resize(d.to[l] as usize, *v);
        }
        if palette == Palette::Value {
            layer.range = Some((0.0, longest as f64));
        }
        let target = match l {
            0 => Target::Fills(scene.fill(layer)),
            3 => Target::Points(scene.point(layer)),
            _ => Target::Lines(scene.line(layer)),
        };
        targets.push((target, l));
    }
    // ▶: 語の長さを 1 つずつ増やす（画面に新しい写しの出る最後の長さまで）
    if longest > 0 {
        let step = (longest + 1).div_ceil(FRAMES);
        let mut lengths: Vec<usize> = (0..=longest).step_by(step).collect();
        if lengths.last() != Some(&longest) {
            lengths.push(longest);
        }
        let shown = |l: usize, n: usize| {
            let k = work.drawn.partition_point(|d| c.copies[d.copy as usize].length as usize <= n);
            if k == 0 { 0.0 } else { f64::from(work.drawn[k - 1].to[l]) }
        };
        scene.frames = Some(Frames {
            name: "語の長さ".into(),
            times: lengths.iter().map(|n| *n as f64).collect(),
            at: lengths.len() - 1,
            tracks: targets.iter().map(|&(target, l)| Track { target, part: Part::Shown, data: lengths.iter().flat_map(|&n| [0.0, shown(l, n)]).collect() }).collect(),
            texts: lengths.iter().map(|&n| format!("語の長さ {n} まで: 写し {} 個", timing::count_text(c.ends[n.min(c.length())] as f64))).collect(),
        });
    }
    scene
}
