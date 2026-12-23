//! 平面の上の時間発展（文書 25 の FV15）: `u_t = Δu + …, u(x, y, 0) = …`。行の文を読む所は 1 次元と同じ（[`super::read`]）。
//!
//! 流れ: [`build`] が右辺を、係数が定数の偶数階の項（変換で厳密に解く）・保存の形 $(G)_x$, $(G)_y$・残りに分けて [`Problem`] にする
//! → [`Task::solve`] がマスの数 n/2 と n の 2 つの格子で解く（計算の芯は `core/fieldnum/src/pde2.rs`）→ 2D は色の塗り・3D は面 $z = u$
//!
//! - 計算する範囲は、行の中の条件 → ⚙ → 表示範囲（`Scene::keep` で覚えさせる）の順（1 次元と同じ。画面を拡大しても解は変わらない）
//! - 係数が定数の 2 階微分は、端の値が 0 で初めの形がなめらかなら 4 次の精度、跳びがあれば 2 次（揺れて元の値の範囲から出ないように）
//! - コマは $241 \times n^2$ 個の数（128 × 128 で 16 MB）なので、`f32` で持ち、終わった解を覚えるのは [`KEPT`] 個まで
//! - テストは `core/tests/view_evolve2.rs`

use std::cell::RefCell;
use std::rc::Rc;

use fieldnum::pde1::{End, Outcome};
use fieldnum::pde2::{Flux, Fun, Grid, Lin, Model, Solver, Spec, State};

use super::{braced, compile, constant, dv, fold, is_zero, latex, moving, number, potential, pretty, small, tv, vanishes, vars_of, without, Condition, Raw, Unknown, FRAMES};
use crate::diff::{self, diff};
use crate::eval::Program;
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use crate::raster::{Raster, RasterKind};
use crate::scene::{Act, Action, Cells, Follow, Frames, Layer, MiniSeries, Palette, Part, Role, Scene, Series, Target, Track, P3};
use crate::views::Row;

/// 式の中の座標
const SPACE: [&str; 3] = ["x", "y", "t"];
const AXES: [&str; 2] = ["x", "y"];
/// 終わった解を覚えておく数（1 つ 20 MB ほど。画面を動かしても解き直さないため）
const KEPT: usize = 4;

/// 状態 c の $\partial_x^a\partial_y^b$ の、式の中での名前
fn sv(c: usize, [a, b]: [usize; 2]) -> String {
    format!("#s{c}x{a}y{b}")
}

/// [`sv`] の逆
fn state_of(v: &str) -> Option<(usize, [usize; 2])> {
    let (c, rest) = v.strip_prefix("#s")?.split_once('x')?;
    let (a, b) = rest.split_once('y')?;
    Some((c.parse().ok()?, [a.parse().ok()?, b.parse().ok()?]))
}

fn unit(d: usize) -> [usize; 2] {
    [1 - d, d]
}

/// 解く問題（式のまま）
struct Problem {
    unknowns: Vec<Unknown>,
    states: usize,
    lin: Vec<Lin>,
    rest: Vec<Option<Expr>>,
    fluxes: Vec<(Flux, Expr)>,
    speeds: Vec<(usize, usize, usize, Expr)>,
    spreads: Vec<(usize, usize, Expr)>,
    /// 向きを調べる、いちばん高い階の変わる係数（未知の関数, 向き, 係数）
    tops: Vec<(usize, usize, Expr)>,
    waves: Vec<(usize, usize)>,
    /// 状態ごとの初めの形
    start: Vec<Expr>,
    /// 状態ごとの端 [左右, 下上]
    ends: Vec<[[(End, Expr); 2]; 2]>,
    periodic: [bool; 2],
    range: [[f64; 2]; 2],
    time: (f64, f64),
    notes: Vec<String>,
    /// 範囲を表示範囲から決めたか（覚えさせる）
    kept: bool,
}

struct Builder<'a> {
    row: &'a Row<'a>,
    unknowns: Vec<Unknown>,
    /// 流れ $(G)_x$・$(G)_y$（向き, G）。式の中では [`dv`]
    atoms: Vec<(usize, Expr)>,
    /// 解析に使う名前（未知の関数の名前を除いた、利用者の定義）
    defined: Vec<String>,
}

impl Builder<'_> {
    fn find(&self, name: &str) -> Option<usize> {
        self.unknowns.iter().position(|u| u.name == name)
    }

    fn first(&self) -> String {
        pretty(&self.unknowns[0].name)
    }

    /// 文を読んで、未知の関数を変数に替え、展開した式（1 つ）
    fn expr(&mut self, s: &str) -> Result<Expr, String> {
        let e = crate::parser::parse_with(s, &self.defined).map_err(|e| format!("「{}」: {e}", s.trim()))?;
        let e = self.convert(&e, false)?;
        self.single(&e)
    }

    fn single(&self, e: &Expr) -> Result<Expr, String> {
        match self.row.expanded(e)?.as_slice() {
            [Expr::List(..)] => Err("時間発展の式には、リスト [a, b, …] は使えません（行を分けてください）".into()),
            [e] => Ok(e.clone()),
            _ => Err("時間発展の式は、成分 1 つの式にしてください（連立は u_t = …, v_t = … と並べます）".into()),
        }
    }

    /// 未知の関数 k の、時間 a 階・空間 b 階の微分
    fn symbol(&self, k: usize, a: usize, b: [usize; 2]) -> Result<Expr, String> {
        let u = &self.unknowns[k];
        if a < u.order {
            return Ok(Expr::Var(sv(u.base + a, b)));
        }
        if a == u.order && b == [0, 0] {
            return Ok(Expr::Var(tv(k)));
        }
        let n = pretty(&u.name);
        let top = "t".repeat(u.order);
        Err(format!("{n}_{}{}{} は、この式ではまだ使えません（いちばん高い時間の微分は {n}_{top} だけにしてください）", "t".repeat(a), "x".repeat(b[0]), "y".repeat(b[1])))
    }

    /// 添字の文字（`xx`・`xy`・`t`）を、時間と空間の微分の回数に
    fn subscript(&self, k: usize, index: &Expr) -> Result<(usize, [usize; 2]), String> {
        fn letters(e: &Expr, out: &mut String) -> bool {
            match e {
                Expr::Var(v) => {
                    out.push_str(v);
                    true
                }
                Expr::Bin(BinOp::Mul, a, b) => letters(a, out) && letters(b, out),
                _ => false,
            }
        }
        let n = pretty(&self.unknowns[k].name);
        let mut s = String::new();
        if letters(index, &mut s) && s.chars().all(|c| matches!(c, 'x' | 'y' | 't')) {
            return Ok((s.matches('t').count(), [s.matches('x').count(), s.matches('y').count()]));
        }
        Err(format!("{n} の添字は、微分する文字 x・y・t だけにしてください（例: {n}_x・{n}_yy）"))
    }

    /// 未知の関数の名前を使うか（展開の前の式）
    fn mentions(&self, e: &Expr) -> bool {
        let shown = format!("{e:?}");
        self.unknowns.iter().any(|u| shown.contains(&format!("\"{}\"", u.name))) || shown.contains("\"#s")
    }

    /// ∇ を含むベクトルの式（$\nabla u$・$D\nabla u$・$\nabla u + (1, 0)$）の、横と縦の成分
    fn field(&mut self, e: &Expr) -> Result<Option<[Expr; 2]>, String> {
        let zip = |op: BinOp, a: [Expr; 2], b: [Expr; 2]| {
            let ([a0, a1], [b0, b1]) = (a, b);
            [Expr::Bin(op, Box::new(a0), Box::new(b0)), Expr::Bin(op, Box::new(a1), Box::new(b1))]
        };
        Ok(match e {
            Expr::Op { op, args } if op == "grad" && args.len() == 1 => Some([self.derivative(&args[0], 0, 1, true)?, self.derivative(&args[0], 1, 1, true)?]),
            Expr::Tuple(v) if v.len() == 2 => Some([self.convert(&v[0], true)?, self.convert(&v[1], true)?]),
            Expr::Neg(a) => self.field(a)?.map(|v| v.map(|c| Expr::Neg(Box::new(c)))),
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => match (self.field(a)?, self.field(b)?) {
                (Some(a), Some(b)) => Some(zip(*op, a, b)),
                _ => None,
            },
            Expr::Bin(BinOp::Mul, a, b) => match (self.field(a)?, self.field(b)?) {
                (Some(v), None) => {
                    let k = self.convert(b, true)?;
                    Some(v.map(|c| diff::mul(k.clone(), c)))
                }
                (None, Some(v)) => {
                    let k = self.convert(a, true)?;
                    Some(v.map(|c| diff::mul(k.clone(), c)))
                }
                _ => None,
            },
            Expr::Bin(BinOp::Div, a, b) => match self.field(a)? {
                Some(v) => {
                    let k = self.convert(b, true)?;
                    Some(v.map(|c| diff::div(c, k.clone())))
                }
                None => None,
            },
            _ => None,
        })
    }

    /// 内積 $a\cdot\nabla u$・大きさ $|\nabla u|$・$|\nabla u|^2$ なら、その式
    fn with_gradient(&mut self, e: &Expr) -> Result<Option<Expr>, String> {
        if !format!("{e:?}").contains("\"grad\"") {
            return Ok(None);
        }
        let square = |[a, b]: [Expr; 2]| diff::add(diff::pow(a, Expr::Num(2.0)), diff::pow(b, Expr::Num(2.0)));
        let size = |me: &mut Self, e: &Expr| -> Result<Option<Expr>, String> {
            match e {
                Expr::Call(Func::Abs, v) if v.len() == 1 => Ok(me.field(&v[0])?.map(square)),
                Expr::Op { op, args } if op == "norm" && args.len() == 1 => Ok(me.field(&args[0])?.map(square)),
                _ => Ok(None),
            }
        };
        let dot = |[a0, a1]: [Expr; 2], [b0, b1]: [Expr; 2]| diff::add(diff::mul(a0, b0), diff::mul(a1, b1));
        // ∇u·∇v は「(u·∇v) の ∇」と届く。ベクトルの積の ∇ は無いので、内積と読む
        if let Expr::Op { op, args } = e {
            if let ("grad", [Expr::Bin(BinOp::Mul, a, b)]) = (op.as_str(), args.as_slice()) {
                if let Some(v) = self.field(b)? {
                    let own = self.field(&Expr::Op { op: "grad".into(), args: vec![(**a).clone()] })?;
                    return Ok(own.map(|g| dot(g, v)));
                }
            }
        }
        Ok(match e {
            Expr::Bin(BinOp::Mul, a, b) => match (self.field(a)?, self.field(b)?) {
                (Some(a), Some(b)) => Some(dot(a, b)),
                _ => None,
            },
            Expr::Bin(BinOp::Pow, a, b) if matches!(&**b, Expr::Num(n) if *n == 2.0) => size(self, a)?,
            e => size(self, e)?.map(|s| Expr::Call(Func::Sqrt, vec![s])),
        })
    }

    /// 解析した式の、未知の関数とその微分を変数に替える。`inner` は流れ $(G)_x$ の中
    fn convert(&mut self, e: &Expr, inner: bool) -> Result<Expr, String> {
        if let Some(e) = self.with_gradient(e)? {
            return Ok(e);
        }
        Ok(match e {
            Expr::Var(v) => match self.find(v) {
                Some(k) => self.symbol(k, 0, [0, 0])?,
                None => e.clone(),
            },
            Expr::Index { name, index } => match self.find(name) {
                Some(k) => {
                    let (a, b) = self.subscript(k, index)?;
                    self.symbol(k, a, b)?
                }
                None => e.clone(),
            },
            Expr::Prime { name, .. } if self.find(name).is_some() => {
                let n = pretty(name);
                return Err(format!("{n}′ は、時間と空間のどちらの微分か決まりません。{n}_t か {n}_x・{n}_y・{n}_xx と書いてください"));
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                // u(x − 1, y, t) のような、別の場所の値
                if let (Expr::Var(n) | Expr::Index { name: n, .. }, Expr::Tuple(_)) = (&**a, &**b) {
                    if self.find(n).is_some() {
                        let n = pretty(n);
                        return Err(format!("{n}(…, …, …) のような、決まった場所・時刻の値は式の中で使えません（{n} だけを書くと、その場所・その時刻の値です）"));
                    }
                }
                Expr::Bin(BinOp::Mul, Box::new(self.convert(a, inner)?), Box::new(self.convert(b, inner)?))
            }
            Expr::Neg(a) => Expr::Neg(Box::new(self.convert(a, inner)?)),
            Expr::Bin(op, a, b) => Expr::Bin(*op, Box::new(self.convert(a, inner)?), Box::new(self.convert(b, inner)?)),
            Expr::Call(f, args) => Expr::Call(*f, self.convert_all(args, inner)?),
            Expr::Tuple(args) => Expr::Tuple(self.convert_all(args, inner)?),
            Expr::List(args, from) => Expr::List(self.convert_all(args, inner)?, from.clone()),
            Expr::Apply { name, primes, args } => Expr::Apply { name: name.clone(), primes: *primes, args: self.convert_all(args, inner)? },
            Expr::Binder { op, var, args, body } if op == "diff" && self.mentions(body) => {
                let k = match args.as_slice() {
                    [] => 1,
                    [Expr::Num(k)] if *k >= 0.0 && k.fract() == 0.0 => *k as usize,
                    _ => return Err("微分の回数は、数で書いてください".into()),
                };
                match var.as_str() {
                    "x" => self.derivative(body, 0, k, inner)?,
                    "y" => self.derivative(body, 1, k, inner)?,
                    "t" => match self.convert(body, true)? {
                        Expr::Var(v) => {
                            let (c, b) = state_of(&v).ok_or("時間の微分は u_t の形で書いてください")?;
                            let u = self.unknowns.iter().rposition(|u| u.base <= c).unwrap_or(0);
                            self.symbol(u, c - self.unknowns[u].base + k, b)?
                        }
                        _ => return Err("時間の微分は、未知の関数だけに付けてください（(u²)_t は 2u u_t と書けます）".into()),
                    },
                    v => return Err(format!("平面の上の式で微分できるのは x・y・t です（{v} では微分できません）")),
                }
            }
            Expr::Op { op, args } if op == "lap" && args.len() == 1 && self.mentions(&args[0]) => {
                diff::add(self.derivative(&args[0], 0, 2, inner)?, self.derivative(&args[0], 1, 2, inner)?)
            }
            Expr::Op { op, args } if op == "div" && args.len() == 1 && self.mentions(&args[0]) => match self.field(&args[0])? {
                Some([a, b]) => diff::add(self.derivative(&a, 0, 1, inner)?, self.derivative(&b, 1, 1, inner)?),
                None => return Err("∇· の中は、成分 2 つのベクトル（D∇u・(u, 2u) など）にしてください".into()),
            },
            Expr::Binder { op, var, args, body } if self.mentions(e) => {
                if !matches!(op.as_str(), "sum" | "prod") {
                    return Err("積分・極限などの中には、未知の関数を入れられません（その場所の値と微分だけの式にしてください）".into());
                }
                Expr::Binder { op: op.clone(), var: var.clone(), args: self.convert_all(args, inner)?, body: Box::new(self.convert(body, inner)?) }
            }
            Expr::Op { op, args } if self.mentions(e) => {
                let n = self.first();
                match op.as_str() {
                    "grad" => return Err(format!("∇{n} はベクトルなので、このままでは足せません。|∇{n}|²・∇·(D∇{n})・(a, b)·∇{n} か、{n}_x・{n}_y で書いてください")),
                    "rot" | "curl" => return Err(format!("∇× は使えません。{n}_x・{n}_y で書いてください")),
                    _ => Expr::Op { op: op.clone(), args: self.convert_all(args, inner)? },
                }
            }
            Expr::Cond(_) | Expr::Matrix { .. } if self.mentions(e) => return Err("未知の関数を、この形の中では使えません".into()),
            e => e.clone(),
        })
    }

    fn convert_all(&mut self, args: &[Expr], inner: bool) -> Result<Vec<Expr>, String> {
        args.iter().map(|a| self.convert(a, inner)).collect()
    }

    /// 向き d の k 階微分: 記号 1 つなら階数を足し、式なら流れとして覚える（流れの中なら、記号で微分してしまう）
    fn derivative(&mut self, body: &Expr, d: usize, k: usize, inner: bool) -> Result<Expr, String> {
        let g = self.convert(body, true)?;
        if k == 0 {
            return Ok(g);
        }
        if let Expr::Var(v) = &g {
            if let Some((c, mut b)) = state_of(v) {
                b[d] += k;
                return Ok(Expr::Var(sv(c, b)));
            }
        }
        let mut g = fold(&self.single(&g)?);
        if vars_of(&g).iter().any(|v| v.starts_with("#T")) {
            return Err("時間の微分を、空間の微分の中には入れられません".into());
        }
        for _ in 0..if inner { k } else { k - 1 } {
            g = total(&g, d)?;
        }
        if inner {
            return Ok(g);
        }
        self.atoms.push((d, g));
        Ok(Expr::Var(dv(self.atoms.len() - 1)))
    }

    fn constant(&self, e: &Expr) -> Result<Option<f64>, String> {
        Ok(constant(self.row, e, &SPACE)?.map(crate::eval::as_real))
    }

    fn vanishes(&self, e: &Expr) -> Result<bool, String> {
        vanishes(self.row, e, &SPACE)
    }
}

/// 向き d での全微分（未知の関数の微分の階数が上がる）
fn total(e: &Expr, d: usize) -> Result<Expr, String> {
    let mut out = fold(&diff(e, AXES[d])?);
    for v in vars_of(e) {
        if let Some((c, mut b)) = state_of(&v) {
            b[d] += 1;
            out = diff::add(out, diff::mul(fold(&diff(e, &v)?), Expr::Var(sv(c, b))));
        }
    }
    Ok(out)
}

/// 計算する命令にする（使える文字の説明は、平面の上のもの）
fn program(row: &Row, e: &Expr, vars: &[&str]) -> Result<Program, String> {
    compile(row, e, vars).map_err(|m| m.replace("書けるのは x・t・", "書けるのは x・y・t・"))
}

/// 書いていない初めの形を足すボタンの付いた誤り。$\Delta u$ だけの行は 1 次元とも読めるので、そのボタンも並べる
fn missing(row: &Raw, unknowns: &[Unknown], start: &[Option<Expr>]) -> Scene {
    let list: Vec<&Unknown> = unknowns.iter().filter(|u| start[u.base].is_none()).collect();
    let names = |args: &str| list.iter().map(|u| format!("{}({args}) = …", pretty(&u.name))).collect::<Vec<_>>().join("・");
    let mut s = Scene::new("平面の上の時間発展");
    s.problem = Some(format!("初めの形がありません。{} を同じ行の後ろに足してください", names("x, y, 0")));
    let add = |args: &str, bell: &str| Act::Append(list.iter().map(|u| format!(",{}\\left({args}\\right)={}", latex(&u.name), if u.base == 0 { bell } else { "0" })).collect());
    let plain = list.iter().any(|u| u.base > 0);
    let label = |args: &str, bell: &str| if plain { "初めの形を足す".to_string() } else { format!("{} を足す", names(args)).replace("= …", bell) };
    s.actions = vec![Action { label: label("x, y, 0", "= e^(−x²−y²)"), what: add("x,y,0", "e^{-x^2-y^2}") }];
    let open = row.conditions.is_empty() && row.equations.iter().all(|(l, r)| [l, r].iter().all(|s| !s.contains("_(y") && !s.contains("_(xy") && !s.contains("@diff(y") && !s.contains("@div") && !s.contains("@grad")));
    if open && !plain {
        s.actions.push(Action { label: format!("{}（x だけの線の上で）", label("x, 0", "= e^(−x²)")), what: add("x,0", "e^{-x^2}") });
    }
    s
}

/// 行を、解く問題にする。初めの形が足りなければ、足すボタンの付いた誤りの絵
fn build(row: &Row, raw: &Raw) -> Result<Result<Problem, Scene>, String> {
    let mut unknowns = Vec::new();
    let mut states = 0;
    for name in &raw.names {
        let has = |t: usize| {
            let mark = format!("{}_({})", braced(name), "t".repeat(t));
            raw.equations.iter().any(|(l, r)| l.contains(&mark) || r.contains(&mark))
        };
        let n = pretty(name);
        if has(3) || has(4) {
            return Err(format!("時間の微分は 2 階（{n}_tt）までです"));
        }
        let order = if has(2) { 2 } else { 1 };
        unknowns.push(Unknown { name: name.clone(), order, base: states });
        states += order;
    }
    if raw.equations.len() != unknowns.len() {
        let list = unknowns.iter().map(|u| pretty(&u.name)).collect::<Vec<_>>().join("・");
        return Err(format!("時間の式の数（{}）が、未知の関数（{list}）の数と違います。1 つの関数に式を 1 つずつ書いてください", raw.equations.len()));
    }
    let defined = crate::expand::names().into_iter().filter(|n| !raw.names.iter().any(|u| n == u || *n == format!("{u}_"))).collect();
    let mut b = Builder { row, unknowns, atoms: Vec::new(), defined };
    let mut notes: Vec<String> = Vec::new();

    // 条件: 初めの形・端・範囲
    let mut start: Vec<Option<Expr>> = vec![None; states];
    let mut t0: Option<f64> = None;
    let mut ends: Vec<(usize, usize, f64, End, Expr)> = Vec::new();
    let mut span: [[Option<f64>; 2]; 3] = [[None; 2]; 3];
    let mut periodic: [Option<[f64; 2]>; 2] = [None; 2];
    for c in &raw.conditions {
        match c {
            Condition::PlaneStart(name, a, at, r) => {
                let n = pretty(name);
                let Some(k) = b.find(name) else { return Err(format!("{n} の時間の式（{n}_t = …）がありません。同じ行に足してください")) };
                let at = row.number(at, "初めの時刻")?;
                if t0.is_some_and(|t| t != at) {
                    return Err("初めの時刻が 2 通りあります。どの条件も同じ時刻にしてください".into());
                }
                t0 = Some(at);
                if *a >= b.unknowns[k].order {
                    return Err(format!("{n}_t の式が {n}_t = … なので、{n}_t(x, y, 0) は決められません（{n}(x, y, 0) だけを書いてください）"));
                }
                let e = b.expr(r)?;
                if moving(&e) || e.uses_var("t") {
                    return Err(format!("初めの形 {n}(x, y, 0) = … の右は、x と y だけの式にしてください"));
                }
                let slot = &mut start[b.unknowns[k].base + a];
                if slot.is_some() {
                    return Err(format!("{n} の初めの形が 2 つあります"));
                }
                *slot = Some(e);
            }
            Condition::PlaneEnd(name, d, slope, at, r) => {
                let n = pretty(name);
                let Some(k) = b.find(name) else { return Err(format!("{n} の時間の式（{n}_t = …）がありません")) };
                let e = b.expr(r)?;
                if moving(&e) || e.uses_var(AXES[*d]) {
                    let (left, own) = [("…, y", "y"), ("x, …", "x")][*d];
                    return Err(format!("端の条件 {n}({left}, t) = … の右は、数か {own}・t の式にしてください"));
                }
                ends.push((b.unknowns[k].base, *d, row.number(at, "端の場所")?, if *slope { End::Slope } else { End::Fixed }, e));
            }
            Condition::PlanePeriodic(d, p, q) => {
                let (p, q) = (row.number(p, "端の場所")?, row.number(q, "端の場所")?);
                let new = [p.min(q), p.max(q)];
                if p == q || periodic[*d].is_some_and(|old| old != new) {
                    return Err("くり返しの端 u(a, y, t) = u(b, y, t) は、違う 2 つの場所を 1 組だけ書いてください".into());
                }
                periodic[*d] = Some(new);
            }
            Condition::Range(v, lo, hi) => {
                let slot = &mut span[SPACE.iter().position(|s| s.starts_with(*v)).unwrap_or(2)];
                for (s, e) in slot.iter_mut().zip([lo, hi]) {
                    if let Some(e) = e {
                        *s = Some(row.number(e, "範囲")?);
                    }
                }
            }
            Condition::Start(name, ..) | Condition::End(name, ..) => {
                let n = pretty(name);
                return Err(format!("平面の上の式なので、条件は {n}(x, y, 0) = …・{n}(0, y, t) = …・{n}(x, 0, t) = … のように 3 つの場所で書いてください"));
            }
            Condition::Periodic(..) | Condition::Unknown(_) => {
                let n = b.first();
                let what = if let Condition::Unknown(s) = c { format!("「{s}」") } else { "2 つの場所の条件".into() };
                return Err(format!(
                    "{what}は、平面の上の時間発展の条件として読めません。書けるのは {n}(x, y, 0) = …・{n}(0, y, t) = …・{n}_y(x, 0, t) = …・{n}(a, y, t) = {n}(b, y, t)・0 ≤ x ≤ 1・0 ≤ y ≤ 1・0 ≤ t ≤ 5 です"
                ));
            }
        }
    }
    if b.unknowns.iter().any(|u| start[u.base].is_none()) {
        return Ok(Err(missing(raw, &b.unknowns, &start)));
    }
    for u in b.unknowns.iter().filter(|u| u.order == 2 && start[u.base + 1].is_none()) {
        let n = pretty(&u.name);
        notes.push(format!("{n}_t(x, y, 0) は書いていないので 0（止まった形から始まる）"));
    }
    let start: Vec<Expr> = start.into_iter().map(|e| e.unwrap_or(Expr::Num(0.0))).collect();

    // 計算する範囲: 行の条件 → ⚙ → 表示範囲
    let set = |key: &str| row.settings.text(key).and_then(|v| v.trim().parse::<f64>().ok()).filter(|v| v.is_finite());
    let mut range = [[0.0; 2]; 2];
    let mut kept = false;
    for d in 0..2 {
        let v = AXES[d];
        let mut spots: Vec<f64> = ends.iter().filter(|e| e.1 == d).map(|e| e.2).chain(periodic[d].into_iter().flatten()).collect();
        spots.sort_by(f64::total_cmp);
        spots.dedup();
        if spots.len() > 2 {
            return Err(format!("{v} の端の場所が {} か所あります。両側の 2 か所にしてください", spots.len()));
        }
        let own = span[d];
        let other = [own[0].or(set(&format!("{v}0"))).unwrap_or(row.view[2 * d]), own[1].or(set(&format!("{v}1"))).unwrap_or(row.view[2 * d + 1])];
        range[d] = match spots.as_slice() {
            [a, b] => [*a, *b],
            // 1 つだけなら、近いほうの端
            [p] if own[0] == Some(*p) || own[1] != Some(*p) && (*p - other[0]).abs() <= (*p - other[1]).abs() => [*p, other[1]],
            [p] => [other[0], *p],
            _ => other,
        };
        if !(range[d][0] < range[d][1]) || !(range[d][1] - range[d][0]).is_finite() {
            return Err(format!("計算する範囲 {} ≤ {v} ≤ {} の両端が逆か、幅がありません", number(range[d][0]), number(range[d][1])));
        }
        kept |= spots.len() < 2 && (own[0].is_none() || own[1].is_none());
    }
    let t0 = t0.unwrap_or(0.0);
    if span[2][0].is_some_and(|t| t != t0) {
        return Err(format!("時刻の範囲の始まりを、初めの条件の時刻 t = {} にそろえてください", number(t0)));
    }
    let time = (t0, span[2][1].or(set("t1")).unwrap_or(t0 + 5.0));
    if !(time.0 < time.1) {
        return Err(format!("時間の終わり t = {} が、初めの時刻 t = {} より後になっていません", number(time.1), number(time.0)));
    }

    // 端の条件（書いていない端は、⚙ の決まり）
    let turning = row.settings.text("ends") == Some("periodic");
    let wrap = [0, 1].map(|d| periodic[d].is_some() || turning && ends.iter().all(|e| e.1 != d));
    if ends.iter().any(|e| periodic[e.1].is_some()) {
        return Err("同じ向きに、くり返しの端と、値・傾きを決めた端は、一緒には使えません".into());
    }
    let free = if row.settings.text("ends") == Some("zero") { End::Fixed } else { End::Slope };
    let blank = || (free, Expr::Num(0.0));
    let mut sides: Vec<[[(End, Expr); 2]; 2]> = (0..states).map(|_| [[blank(), blank()], [blank(), blank()]]).collect();
    let mut given = vec![[[false; 2]; 2]; states];
    for (state, d, at, kind, e) in ends {
        let side = usize::from(at == range[d][1]);
        if std::mem::replace(&mut given[state][d][side], true) {
            return Err(format!("{} = {} の端の条件が 2 つあります。値か傾きの、どちらか 1 つにしてください", AXES[d], number(at)));
        }
        sides[state][d][side] = (kind, e);
    }
    for u in b.unknowns.iter().filter(|u| u.order == 2) {
        for d in 0..2 {
            for side in 0..2 {
                let (kind, e) = sides[u.base][d][side].clone();
                sides[u.base + 1][d][side] = (kind, fold(&diff(&e, "t")?));
            }
        }
    }
    notes.push(ends_note(&b.unknowns, &given, wrap, free));

    // 右辺
    let mut fs: Vec<Expr> = (0..states).map(|_| Expr::Num(0.0)).collect();
    let mut taken = vec![false; b.unknowns.len()];
    for (l, r) in &raw.equations {
        let (l, r) = (b.expr(l)?, b.expr(r)?);
        let e = fold(&diff::sub(l, r));
        let tops: Vec<usize> = (0..b.unknowns.len()).filter(|&k| e.uses_var(&tv(k))).collect();
        let [k] = tops.as_slice() else {
            return Err("1 つの式には、時間の微分（いちばん高い階のもの）を 1 つの関数の分だけ書いてください".into());
        };
        let (k, n) = (*k, pretty(&b.unknowns[*k].name));
        if std::mem::replace(&mut taken[k], true) {
            return Err(format!("{n} の時間の式が 2 つあります"));
        }
        let a = fold(&diff(&e, &tv(k))?);
        if a.uses_var(&tv(k)) {
            let top = "t".repeat(b.unknowns[k].order);
            return Err(format!("時間の微分 {n}_{top} について解けません（{n}_{top} の 1 次の式にしてください）"));
        }
        let rest = without(&e, &|v| v == tv(k));
        let u = &b.unknowns[k];
        fs[u.base + u.order - 1] = fold(&diff::neg(diff::div(rest, a)));
    }
    let all: Vec<&Expr> = fs.iter().chain(b.atoms.iter().map(|a| &a.1)).chain(&start).chain(sides.iter().flatten().flatten().map(|s| &s.1)).collect();
    if all.iter().any(|e| crate::parser::uses_i(e) || vars_of(e).iter().any(|v| row.params.get(v).is_some_and(|c| c.im != 0.0))) {
        return Err("平面の上の時間発展は、実数の式だけです（虚数 i の入った式は、x と t だけの式なら使えます）".into());
    }

    let waves: Vec<(usize, usize)> = b.unknowns.iter().filter(|u| u.order == 2).map(|u| (u.base, u.base + 1)).collect();
    let mut p = Problem {
        unknowns: Vec::new(),
        states,
        lin: Vec::new(),
        rest: Vec::new(),
        fluxes: Vec::new(),
        speeds: Vec::new(),
        spreads: Vec::new(),
        tops: Vec::new(),
        waves,
        start,
        ends: sides,
        periodic: wrap,
        range,
        time,
        notes,
        kept,
    };
    for (eq, f) in fs.into_iter().enumerate() {
        split(&b, &mut p, eq, f)?;
    }
    p.unknowns = b.unknowns;
    Ok(Ok(p))
}

/// 端の条件の 1 行
fn ends_note(unknowns: &[Unknown], given: &[[[bool; 2]; 2]], wrap: [bool; 2], free: End) -> String {
    let unwritten = if free == End::Fixed { "値 0" } else { "傾き 0" };
    if wrap == [true; 2] {
        return "端は左右・上下がつながる（くり返し）".into();
    }
    let open: Vec<&str> = [(0, 0, "左"), (0, 1, "右"), (1, 0, "下"), (1, 1, "上")]
        .iter()
        .filter(|(d, s, _)| !wrap[*d] && unknowns.iter().any(|u| !given[u.base][*d][*s]))
        .map(|s| s.2)
        .collect();
    let turned = match wrap {
        [true, _] => "左右の端はつながる（くり返し）。",
        [_, true] => "上下の端はつながる（くり返し）。",
        _ => "",
    };
    match open.len() {
        0 => format!("{turned}端は書いた条件"),
        4 if free == End::Slope => "端は傾き 0（条件を書かないときの、流れ出さない端）".into(),
        4 => "端の値は 0".into(),
        _ => format!("{turned}書いていない{}の端は{unwritten}", open.join("・")),
    }
}

/// 式 1 つの右辺を、変換で解く項・流れ・残りに分ける
fn split(b: &Builder, p: &mut Problem, eq: usize, f: Expr) -> Result<(), String> {
    let own = b.unknowns.iter().position(|u| u.base + u.order - 1 == eq);
    let Some(k) = own else {
        // u_t = w の行（波の組）
        p.rest.push(None);
        return Ok(());
    };
    let base = b.unknowns[k].base;
    let wave = b.unknowns[k].order == 2;
    let mut f = f;
    // 流れ (G)_x: 係数が定数なら G にまとめ、でなければ記号で微分する
    let mut g = [Expr::Num(0.0), Expr::Num(0.0)];
    let mut loose = false;
    for (j, (d, atom)) in b.atoms.iter().enumerate() {
        let v = dv(j);
        let scale = fold(&diff(&f, &v)?);
        if is_zero(&scale) {
            continue;
        }
        if b.constant(&scale)?.is_some() {
            g[*d] = diff::add(g[*d].clone(), diff::mul(scale, atom.clone()));
            f = without(&f, &|w| w == v);
        } else {
            let whole = total(atom, *d)?;
            loose |= vars_of(atom).iter().any(|v| state_of(v).is_some());
            f = fold(&f.substitute(&|w| (w == v).then(|| whole.clone())));
        }
    }
    if loose {
        p.notes.push(BENT.into());
    }
    // 流れの中の、係数が定数の微分は、外へ出す（(3u_x)_x → 3u_xx）。2 階より高い微分の残る流れは、記号で微分する
    for d in 0..2 {
        let mut e = fold(&g[d]);
        for v in vars_of(&e) {
            let Some((c, mut o)) = state_of(&v).filter(|s| s.1 != [0, 0]) else { continue };
            let coef = fold(&diff(&e, &v)?);
            if b.constant(&coef)?.is_some() {
                o[d] += 1;
                e = without(&e, &|w| w == v);
                f = diff::add(f, diff::mul(coef, Expr::Var(sv(c, o))));
            }
        }
        if vars_of(&e).iter().any(|v| state_of(v).is_some_and(|(_, o)| o[0] + o[1] > 1)) {
            f = diff::add(f, total(&e, d)?);
            e = Expr::Num(0.0);
        }
        g[d] = fold(&e);
    }
    let mut f = fold(&f);

    // A(u) u_x を保存の形に。波の式と、拡散が勝つ運ぶ項（1 マスを運ぶ速さより広がるほうが速い）は、そのまま中心の差分で
    let spread = |f: &Expr, d: usize| -> Result<f64, String> {
        let mut o = [0, 0];
        o[d] = 2;
        Ok(b.constant(&fold(&diff(f, &sv(base, o))?))?.unwrap_or(0.0))
    };
    for d in (0..2).filter(|_| !wave) {
        let mut a: Vec<(usize, Expr)> = Vec::new();
        for c in 0..p.states {
            let coef = fold(&diff(&f, &sv(c, unit(d)))?);
            if !is_zero(&coef) {
                a.push((c, coef));
            }
        }
        let plain = a.iter().all(|(_, e)| vars_of(e).iter().all(|v| !v.starts_with('#') || state_of(v).is_some_and(|s| s.1 == [0, 0])));
        if !plain || a.is_empty() {
            continue;
        }
        let bent = a.iter().any(|(_, e)| moving(e));
        if let ([(c, e)], false) = (a.as_slice(), bent) {
            if let (true, Some(v)) = (*c == eq, b.constant(e)?) {
                // 粗いほうの格子（64 × 64）での幅
                let h = (p.range[d][1] - p.range[d][0]) / 64.0;
                if v.abs() * h <= 2.0 * spread(&f, d)? {
                    continue;
                }
            }
        }
        let named: Vec<(String, Expr)> = a.iter().map(|(c, e)| (sv(*c, [0, 0]), e.clone())).collect();
        match potential(b.row, &named, &SPACE)? {
            Some(phi) => {
                f = without(&f, &|v| state_of(v).is_some_and(|s| s.1 == unit(d)));
                f = fold(&diff::sub(f, fold(&diff(&phi, AXES[d])?)));
                g[d] = fold(&diff::add(g[d].clone(), phi));
                if bent {
                    p.notes.push(format!("保存則の形 (…)_{} に直して計算", AXES[d]));
                }
            }
            None if bent => p.notes.push(BENT.into()),
            None => {}
        }
    }

    // 流れの残り
    for d in 0..2 {
        if !moving(&g[d]) {
            f = diff::add(f, fold(&diff(&g[d], AXES[d])?));
            continue;
        }
        let e = g[d].clone();
        let still = without(&e, &|v| state_of(v).is_some_and(|s| s.1 != [0, 0]));
        let mut advective = false;
        for c in 0..p.states {
            if !b.vanishes(&fold(&diff(&still, &sv(c, [0, 0]))?))? {
                advective = true;
                p.speeds.push((eq, c, d, fold(&diff(&e, &sv(c, [0, 0]))?)));
            }
        }
        let own = fold(&diff(&e, &sv(eq, unit(d)))?);
        if !is_zero(&own) && !wave {
            p.spreads.push((eq, d, own.clone()));
            p.tops.push((k, d, own));
        }
        p.fluxes.push((Flux { eq, dir: d, advective }, e));
    }
    f = fold(&f);

    // 係数が定数の偶数階の微分は、変換で解く
    let alike = |p: &Problem, c: usize| (0..2).all(|d| p.periodic[d] || (0..2).all(|s| p.ends[c][d][s].0 == p.ends[eq][d][s].0));
    let mut highest = 0;
    for v in vars_of(&f) {
        let Some((c, o)) = state_of(&v).filter(|s| s.1[0] + s.1[1] >= 2) else { continue };
        if o[0] > 4 || o[1] > 4 {
            return Err("空間の微分は、x と y のそれぞれで 4 階までにしてください".into());
        }
        let coef = fold(&diff(&f, &v)?);
        if is_zero(&coef) {
            continue;
        }
        if c == base && (o[0] == 0 || o[1] == 0) {
            highest = highest.max(o[0] + o[1]);
        }
        match b.constant(&coef)? {
            Some(value) if o[0] % 2 == 0 && o[1] % 2 == 0 && alike(p, c) => {
                p.lin.push(Lin { eq, of: c, orders: o, coef: value });
                f = without(&f, &|w| w == v);
            }
            Some(_) => {}
            None => {
                let d = usize::from(o[1] == 2);
                if (o == [2, 0] || o == [0, 2]) && c == base {
                    p.tops.push((k, d, coef.clone()));
                    if !wave {
                        p.spreads.push((eq, d, coef));
                    }
                }
            }
        }
    }
    // 先へ解ける向きか（いちばん高い偶数階の係数の符号）
    if highest > 2 {
        p.tops.retain(|t| t.0 != k);
    }
    for l in p.lin.iter().filter(|l| l.eq == eq && l.of == base && l.orders.contains(&highest) && l.orders.contains(&0)) {
        // u_xx は正、u_xxxx は負なら、細かい波が小さくなる
        let sign = if highest % 4 == 2 { 1.0 } else { -1.0 };
        if sign * l.coef < 0.0 {
            return Err(backwards(&b.unknowns[k], usize::from(l.orders[1] > 0), highest, l.coef, None));
        }
    }
    if !wave {
        for d in 0..2 {
            for c in 0..p.states {
                let s = fold(&diff(&f, &sv(c, unit(d)))?);
                if !b.vanishes(&s)? {
                    p.speeds.push((eq, c, d, s));
                }
            }
        }
    }
    let f = fold(&f);
    p.rest.push((!is_zero(&f)).then_some(f));
    Ok(())
}

const BENT: &str = "保存則の形 (F(u))_x に直せないので、跳び（段）ができた後の速さは正しくないことがあります";

fn backwards(u: &Unknown, d: usize, order: usize, coef: f64, at: Option<[f64; 2]>) -> String {
    let (n, x) = (pretty(&u.name), AXES[d].repeat(order));
    let place = at.map_or(String::new(), |[x, y]| format!("（(x, y) = ({}, {}) で）", number(x), number(y)));
    format!("{n}_{x} の係数が{place} {} なので、初めの形から先へは解けません（細かい波ほど速く大きくなる式です）。{n}_{x} の符号を確かめてください", number(coef))
}

// ---------------------------------------------------------------------------
// 式の値（計算の芯に渡す）
// ---------------------------------------------------------------------------

/// 式 1 つの命令と、使う列（[`Formulas::cols`] の番号。命令の変数は x, y, t の後）
struct Formula {
    program: Program,
    cols: Vec<usize>,
}

/// 問題の全部の式の命令
struct Formulas {
    cols: Vec<[usize; 3]>,
    rest: Vec<Option<Formula>>,
    fluxes: Vec<Formula>,
    speeds: Vec<Formula>,
    spreads: Vec<Formula>,
    tops: Vec<Formula>,
    ends: Vec<[[Formula; 2]; 2]>,
    start: Vec<Formula>,
}

impl Formulas {
    fn new(p: &Problem, row: &Row) -> Result<Formulas, String> {
        let mut cols: Vec<[usize; 3]> = Vec::new();
        // 流れを決める左右の値には、その状態の列がいる
        for (f, _) in p.fluxes.iter().filter(|f| f.0.advective) {
            if !cols.contains(&[f.eq, 0, 0]) {
                cols.push([f.eq, 0, 0]);
            }
        }
        let mut make = |e: &Expr| -> Result<Formula, String> {
            let used: Vec<String> = vars_of(e).into_iter().filter(|v| v.starts_with('#')).collect();
            let mut own = Vec::new();
            for v in &used {
                let (c, o) = state_of(v).ok_or("未知の関数を、この場所では使えません")?;
                let col = [c, o[0], o[1]];
                own.push(cols.iter().position(|k| *k == col).unwrap_or_else(|| {
                    cols.push(col);
                    cols.len() - 1
                }));
            }
            let vars: Vec<&str> = SPACE.into_iter().chain(used.iter().map(String::as_str)).collect();
            Ok(Formula { program: program(row, e, &vars)?, cols: own })
        };
        let rest = p.rest.iter().map(|e| e.as_ref().map(&mut make).transpose()).collect::<Result<_, _>>()?;
        let fluxes = p.fluxes.iter().map(|f| make(&f.1)).collect::<Result<_, _>>()?;
        let speeds = p.speeds.iter().map(|f| make(&f.3)).collect::<Result<_, _>>()?;
        let spreads = p.spreads.iter().map(|f| make(&f.2)).collect::<Result<_, _>>()?;
        let tops = p.tops.iter().map(|f| make(&f.2)).collect::<Result<_, _>>()?;
        let start = p.start.iter().map(&mut make).collect::<Result<_, _>>()?;
        let mut ends = Vec::new();
        for e in &p.ends {
            ends.push([[make(&e[0][0].1)?, make(&e[0][1].1)?], [make(&e[1][0].1)?, make(&e[1][1].1)?]]);
        }
        Ok(Formulas { rest, fluxes, speeds, spreads, tops, ends, start, cols })
    }
}

impl Model for Formulas {
    fn eval(&self, f: Fun, t: f64, x: &[f64], y: &[f64], cols: &[Vec<f64>], out: &mut [f64]) {
        let f = match f {
            Fun::End(c, d, side) => &self.ends[c][d][side],
            Fun::Rest(k) => match &self.rest[k] {
                Some(f) => f,
                None => return out.fill(0.0),
            },
            Fun::Flux(k) => &self.fluxes[k],
            Fun::Speed(k) => &self.speeds[k],
            Fun::Spread(k) => &self.spreads[k],
            Fun::Top(k) => &self.tops[k],
        };
        let ts = vec![t; x.len()];
        let mut inputs: Vec<&[f64]> = vec![x, y, &ts];
        inputs.extend(f.cols.iter().map(|&c| cols[c].as_slice()));
        f.program.eval_batch_real(&inputs, out);
    }
}

// ---------------------------------------------------------------------------
// 解く
// ---------------------------------------------------------------------------

/// 1 つの格子で解いた途中（作業の切れ目で覚える）
#[derive(Debug, Clone)]
struct Run {
    n: usize,
    state: State,
    /// 未知の関数ごとの、コマ × マスの値
    frames: Vec<Vec<f32>>,
    /// 未知の関数ごとの、コマごとの ∬u・∬u²
    sums: Vec<[Vec<f64>; 2]>,
    /// できたコマの数
    count: usize,
    /// 粗い格子の解との差（いちばん大きい所・足したもの・数・値の大きさ）
    gap: (f64, f64, usize, f64),
    start_peak: f64,
    end: Option<Outcome>,
}

/// 粗い格子の解と、細かい格子の解
type Pair = (Rc<Run>, Option<Rc<Run>>);

struct Task<'a> {
    p: &'a Problem,
    f: &'a Formulas,
    /// 見せる格子の、1 つの向きのマスの数
    n: usize,
    refine: bool,
    key: String,
}

thread_local! {
    /// 終わった解の鍵（新しいものが後ろ）
    static DONE: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

impl Task<'_> {
    fn time(&self, k: usize) -> f64 {
        let (a, b) = self.p.time;
        a + (b - a) * k as f64 / FRAMES as f64
    }

    fn spec(&self, n: usize, fourth: bool) -> Spec {
        let p = self.p;
        let sides = || p.ends.iter().flatten().flatten().map(|s| &s.1);
        Spec {
            grid: Grid { span: p.range, n: [n, n], periodic: p.periodic },
            states: p.states,
            ends: p.ends.iter().map(|e| [0, 1].map(|d| [e[d][0].0, e[d][1].0])).collect(),
            edges: sides().any(|e| !is_zero(e)),
            moving_edges: sides().any(|e| e.uses_var("t")),
            lin: p.lin.clone(),
            rest: self.f.rest.iter().map(Option::is_some).collect(),
            fluxes: p.fluxes.iter().map(|f| f.0).collect(),
            speeds: p.speeds.iter().map(|s| (s.0, s.1, s.2)).collect(),
            spreads: p.spreads.iter().map(|s| (s.0, s.1)).collect(),
            waves: p.waves.clone(),
            cols: self.f.cols.clone(),
            fourth,
        }
    }

    /// 初めの形の値
    fn first(&self, spec: &Spec) -> Result<Vec<Vec<f64>>, String> {
        let [xs, ys] = spec.grid.points();
        let ts = vec![self.p.time.0; xs.len()];
        let mut y = Vec::new();
        for (c, f) in self.f.start.iter().enumerate() {
            let mut out = vec![0.0; xs.len()];
            f.program.eval_batch_real(&[&xs, &ys, &ts], &mut out);
            if let Some(k) = out.iter().position(|v| !v.is_finite()) {
                let u = self.p.unknowns.iter().rev().find(|u| u.base <= c).expect("未知の関数");
                let what = if c > u.base { "_t" } else { "" };
                return Err(format!(
                    "初めの形 {}{what}(x, y, {}) が、(x, y) = ({}, {}) で実数の値になりません。計算する範囲（⚙）か、初めの形を直してください",
                    pretty(&u.name),
                    number(self.p.time.0),
                    number(xs[k]),
                    number(ys[k])
                ));
            }
            y.push(out);
        }
        Ok(y)
    }

    /// 係数が定数の 2 階微分を 4 次の精度にしてよいか（端の値が 0 で、どの初めの形も格子の上でなめらか）
    fn smooth(&self, y: &[Vec<f64>]) -> bool {
        let spec = self.spec(self.coarse(), false);
        let solver = Solver::new(&spec, self.f);
        !spec.edges && spec.spreads.is_empty() && y.iter().enumerate().all(|(c, u)| solver.roughness(c, u, self.p.time.0) < 0.3)
    }

    /// 初めに解く格子の、1 つの向きのマスの数
    fn coarse(&self) -> usize {
        if self.refine { self.n / 2 } else { self.n }
    }

    fn begin(&self, spec: &Spec, y: Vec<Vec<f64>>) -> Run {
        let k = self.p.unknowns.len();
        let start_peak = y.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
        let blank = || vec![[Vec::new(), Vec::new()]; k];
        Run { n: spec.grid.n[0], start_peak, state: State::new(y), frames: vec![Vec::new(); k], sums: blank(), count: 0, gap: (0.0, 0.0, 0, 0.0), end: None }
    }

    /// 今の値を、コマに足す。`rough` があれば、その同じコマとの差も取る
    fn record(&self, solver: &Solver, spec: &Spec, run: &mut Run, rough: Option<&Run>) {
        let (cell, t) = (spec.grid.h(0) * spec.grid.h(1), self.time(run.count));
        for (k, u) in self.p.unknowns.iter().enumerate() {
            let y = &run.state.y[u.base];
            run.sums[k][0].push(y.iter().sum::<f64>() * cell);
            run.sums[k][1].push(y.iter().map(|v| v * v).sum::<f64>() * cell);
            if let Some(r) = rough.filter(|r| r.count > run.count) {
                let size = r.n * r.n;
                for (a, b) in solver.halved(u.base, y, t).iter().zip(&r.frames[k][run.count * size..]) {
                    let d = (a - f64::from(*b)).abs();
                    run.gap = (run.gap.0.max(d), run.gap.1 + d, run.gap.2 + 1, run.gap.3.max(a.abs()));
                }
            }
            run.frames[k].extend(y.iter().map(|v| *v as f32));
        }
        run.count += 1;
    }

    /// 1 つの格子で、時間が来るまで進める
    fn proceed(&self, spec: &Spec, run: &mut Run, rough: Option<&Run>, stop: &dyn Fn() -> bool) {
        let mut solver = Solver::new(spec, self.f);
        if run.count == 0 {
            self.record(&solver, spec, run, rough);
        }
        let span = (self.p.time.1 - self.p.time.0) / FRAMES as f64;
        while run.end.is_none() {
            match solver.advance(&mut run.state, self.p.time.0 + (run.count - 1) as f64 * span, span, stop) {
                Outcome::Reached => {
                    self.record(&solver, spec, run, rough);
                    if run.count > FRAMES {
                        run.end = Some(Outcome::Reached);
                    } else if stop() {
                        return;
                    }
                }
                Outcome::Paused => return,
                o => run.end = Some(o),
            }
        }
    }

    /// 2 つの格子で解く。最後まで終わったか
    fn solve(&self) -> Result<(Pair, bool), String> {
        use crate::timing::{job, resume, save, Resumed};
        let made = match resume::<Pair>(&self.key) {
            Resumed::Done(s) => (s, true),
            // この頼みでもう進めた: 覚え直して、途中のものを使う
            Resumed::Paused(s) => {
                save(&self.key, s.clone(), false);
                return Ok((s, false));
            }
            Resumed::Continue(s) => {
                let job = job();
                let stop = || job.out_of_time();
                // どちらの格子も、粗いほうの初めの形で決めた精度で
                let start = self.first(&self.spec(self.coarse(), false))?;
                let fourth = self.smooth(&start);
                let (rough, fine) = (self.spec(self.coarse(), fourth), self.spec(self.n, fourth));
                let (mut a, mut b) = match s {
                    Some(s) => s,
                    None => {
                        self.well_posed(&rough, &start)?;
                        (Rc::new(self.begin(&rough, start)), None)
                    }
                };
                if a.end.is_none() {
                    self.proceed(&rough, Rc::make_mut(&mut a), None, &stop);
                }
                if a.end.is_some() && self.refine {
                    let mut run = match b.take() {
                        Some(b) => b,
                        None => Rc::new(self.begin(&fine, self.first(&fine)?)),
                    };
                    if run.end.is_none() && !stop() {
                        self.proceed(&fine, Rc::make_mut(&mut run), Some(&a), &stop);
                    }
                    b = Some(run);
                }
                let done = a.end.is_some() && (!self.refine || b.as_ref().is_some_and(|b| b.end.is_some()));
                if !done {
                    save(&self.key, (a.clone(), b.clone()), false);
                }
                ((a, b), done)
            }
        };
        if made.1 {
            self.keep(&made.0);
        }
        Ok(made)
    }

    /// 終わった解を覚え、古いものを忘れる（大きいので）
    fn keep(&self, pair: &Pair) {
        crate::timing::save(&self.key, pair.clone(), true);
        DONE.with(|d| {
            let mut d = d.borrow_mut();
            d.retain(|k| *k != self.key);
            d.push(self.key.clone());
            while d.len() > KEPT {
                // 取り出すと、覚えた所から消える
                drop(crate::timing::resume::<Pair>(&d.remove(0)));
            }
        });
    }

    /// 場所や値で変わる係数も、先へ解ける向きか
    fn well_posed(&self, spec: &Spec, y: &Vec<Vec<f64>>) -> Result<(), String> {
        let solver = Solver::new(spec, self.f);
        let [xs, ys] = spec.grid.points();
        for (i, (k, d, _)) in self.p.tops.iter().enumerate() {
            let v = solver.nodes(Fun::Top(i), self.p.time.0, y);
            let high = v.iter().fold(0.0f64, |m, v| m.max(v.abs()));
            if let Some(at) = v.iter().position(|v| *v < -1e-9 * high) {
                return Err(backwards(&self.p.unknowns[*k], *d, 2, v[at], Some([xs[at], ys[at]])));
            }
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// 描く
// ---------------------------------------------------------------------------

pub fn evolve(row: &Row, raw: &Raw) -> Result<Scene, String> {
    let p = match build(row, raw)? {
        Ok(p) => p,
        Err(scene) => return Ok(scene),
    };
    let kind = format!("平面の上の時間発展（{} ≤ t ≤ {}）", number(p.time.0), number(p.time.1));
    let f = Formulas::new(&p, row)?;
    // 絵の要らない頼み
    if !row.draw {
        return Ok(Scene::new(kind));
    }
    // 2 つの格子を使うので、偶数に
    let n = 2 * (row.settings.number("cells", 128.0).round().max(16.0) as usize).div_ceil(2);
    // 動かしている間は粗く、確かめの 2 回目もしない
    let (n, refine) = if row.coarse { (2 * n.div_ceil(8).max(8), false) } else { (n, true) };
    // 解の全部の入力（見せ方・表示範囲は入れない: 画面を動かしても解き直さない）
    let ends = p.ends.iter().flatten().flatten().map(|e| (e.0, &e.1)).collect::<Vec<_>>();
    let key = crate::timing::digest(&[&"evolve2", &p.lin, &p.rest, &p.fluxes, &p.start, &ends, &p.range, &p.time, &p.periodic, &n, &refine, &row.params]);
    let task = Task { p: &p, f: &f, n, refine, key };
    finish(row, &task, kind)
}

fn finish(row: &Row, task: &Task, kind: String) -> Result<Scene, String> {
    let p = task.p;
    let ((rough, fine), done) = task.solve()?;
    let mut s = Scene::new(kind);
    if !done {
        // 粗い格子の絵を先に見せ、細かい格子の続きは次の頼みで
        crate::timing::note_unfinished(&match &fine {
            Some(b) => format!("{0} × {0} の格子で t = {1} まで", b.n, number(task.time(b.count.saturating_sub(1)))),
            None => format!("t = {} まで", number(task.time(rough.count.saturating_sub(1)))),
        });
    }
    if p.kept {
        s.keep = ["x0", "x1", "y0", "y1"].iter().zip(p.range.iter().flatten()).map(|(k, v)| (k.to_string(), v.to_string())).collect();
    }
    let run = fine.as_ref().filter(|_| done).unwrap_or(&rough);
    if fine.as_ref().is_some_and(|b| b.start_peak > 1.5 * rough.start_peak || b.start_peak < rough.start_peak / 1.5) {
        s.note("初めの形に、限りなく大きくなる所か、マスより細かい山があり、値はマスの数で変わります。⚙ で範囲かマスの数を直してください");
    }
    let times: Vec<f64> = (0..run.count).map(|k| task.time(k)).collect();

    // 分かったこと
    match run.end {
        Some(Outcome::Blown(t)) => s.note(format!("t = {} で発散（値が限りなく大きくなるので、そこで止めました）", number(t))),
        Some(Outcome::Undefined(t)) => s.note(format!("t = {} で、右辺が実数の値にならなくなったので、そこで止めました", number(t))),
        _ => {}
    }
    if let Some(b) = fine.as_ref().filter(|b| done && b.gap.2 > 0) {
        let (most, sum, count, size) = b.gap;
        let mean = sum / count as f64;
        // 跳びのある解では、跳びの所の差がいつも大きいので、平均も出す
        let jump = most > 0.02 * size && most > 20.0 * mean;
        let grids = format!("{0} × {0} と {1} × {1}", rough.n, b.n);
        let mut text = if jump { format!("格子の刻みを半分にした差は平均 {}（跳びの所で最大 {}。{grids}）", small(mean), small(most)) } else { format!("格子の刻みを半分にした差 {}（{grids}）", small(most)) };
        if mean > 0.01 * size {
            text.push_str("。差が大きいので、⚙ でマスの数を増やしてください");
        }
        s.note(text);
    }
    s.notes.extend(p.notes.iter().cloned());
    s.notes.dedup();

    // 見せる量は 1 つ（連立では ⚙ で選ぶ）
    let which = (row.settings.number("which", 1.0).max(1.0) as usize).min(p.unknowns.len()) - 1;
    let name = pretty(&p.unknowns[which].name);
    let values = &run.frames[which];
    let (low, high) = values.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(l, h), v| (l.min(*v), h.max(*v)));
    // 幅に比べてとても小さい端は 0 と書く（5.9×10^−9 〜 4 → 0 〜 4）
    let end = |v: f32| number(if v.abs() < 1e-5 * (high - low) { 0.0 } else { f64::from(v) });
    let mut told = format!("色は {name} の値（{} 〜 {}。どの時刻も同じ目盛り）", end(low), end(high));
    if p.unknowns.len() > 1 {
        let others: Vec<String> = p.unknowns.iter().enumerate().filter(|u| u.0 != which).map(|u| pretty(&u.1.name)).collect();
        told.push_str(&format!("。{} は ⚙「見る量」で", others.join("・")));
    }
    let style = row.settings.text("show").unwrap_or(if row.flat { "map" } else { "surface" });
    if row.flat || style == "map" {
        fill(&mut s, p, run.n, values);
        if row.flat {
            told.push_str("。3D 表示では面 z = ");
            told.push_str(&name);
        }
    } else {
        surface(row, &mut s, task, which, run);
    }
    s.note(told);

    // 保つ量のグラフ
    let of = if p.unknowns.len() == 1 { name } else { "u".into() };
    let graph = |title: String, i: usize| MiniSeries {
        title,
        xs: times.clone(),
        series: p.unknowns.iter().zip(&run.sums).map(|(u, v)| Series { name: pretty(&u.name), ys: v[i].clone() }).collect(),
        log: [false; 2],
        follow: Follow::Frames,
    };
    s.graphs = vec![graph(format!("∬{of} dx dy"), 0), graph(format!("∬{of}² dx dy"), 1)];
    if let Some(f) = &mut s.frames {
        f.name = "t".into();
        f.texts = times.iter().map(|t| format!("t = {}", number(*t))).collect();
        f.times = times;
    }
    Ok(s)
}

/// 値の塗り（▶ でマスの値が変わる。色の目盛りは、画面が全部のコマから決める）
fn fill(s: &mut Scene, p: &Problem, n: usize, values: &[f32]) {
    let [[a, b], [c, d]] = p.range;
    let mut r = Raster::new(RasterKind::Value, [a, b, c, d], n, n, 1);
    r.data.copy_from_slice(&values[..n * n]);
    s.cells = Some(Cells { raster: r, numbers: false, texts: Vec::new(), index: None });
    let data = values.iter().map(|v| f64::from(*v)).collect();
    s.frames = Some(Frames { tracks: vec![Track { target: Target::Cells, part: Part::Values, data }], ..Default::default() });
}

/// 面 z = u(x, y, t)（▶ で高さと色が変わる）。マスの真ん中の点に、端の点を足した格子
fn surface(row: &Row, s: &mut Scene, task: &Task, which: usize, run: &Run) {
    let n = run.n;
    let spec = task.spec(n, false);
    let solver = Solver::new(&spec, task.f);
    let state = task.p.unknowns[which].base;
    // 160 点より多ければ、点を飛ばす
    let step = n.div_ceil(160);
    let inner: Vec<usize> = (0..n).step_by(step).collect();
    let w = inner.len() + 2;
    let line = |d: usize| -> Vec<f64> {
        let c = spec.grid.centers(d);
        std::iter::once(spec.grid.span[d][0]).chain(inner.iter().map(|&i| c[i])).chain(std::iter::once(spec.grid.span[d][1])).collect()
    };
    let (xs, ys) = (line(0), line(1));
    let mut heights: Vec<f64> = Vec::with_capacity(run.count * w * w);
    let (cx, cy) = (spec.grid.centers(0), spec.grid.centers(1));
    for k in 0..run.count {
        let u = &run.frames[which][k * n * n..][..n * n];
        let t = task.time(k);
        let at = |i: usize, j: usize| f64::from(u[j * n + i]);
        // 端の値: 値を決めた端はその値、傾きを決めた端は半マス延ばした値、くり返しは両側の平均
        let edge = |d: usize, side: usize| -> Vec<f64> {
            let last = side * (n - 1);
            let near = |i: usize, q: usize| if d == 0 { at(q, i) } else { at(i, q) };
            if spec.grid.periodic[d] {
                return (0..n).map(|i| 0.5 * (near(i, 0) + near(i, n - 1))).collect();
            }
            let g = if spec.edges { solver.edge(state, d, side, t, [&cy, &cx][d]) } else { vec![0.0; n] };
            match spec.ends[state][d][side] {
                End::Fixed => g,
                End::Slope => (0..n).map(|i| near(i, last) + g[i] * spec.grid.h(d) * [-0.5, 0.5][side]).collect(),
            }
        };
        let (left, right, low, high) = (edge(0, 0), edge(0, 1), edge(1, 0), edge(1, 1));
        let rim = |v: &[f64], heights: &mut Vec<f64>| {
            heights.push(v[0]);
            heights.extend(inner.iter().map(|&i| v[i]));
            heights.push(v[n - 1]);
        };
        rim(&low, &mut heights);
        for &j in &inner {
            heights.push(left[j]);
            heights.extend(inner.iter().map(|&i| at(i, j)));
            heights.push(right[j]);
        }
        rim(&high, &mut heights);
    }
    let place = |k: usize, z: f64| -> P3 { row.place(&[xs[k % w], ys[(k / w) % w], z]) };
    let size = w * w;
    let first: Vec<P3> = (0..size).map(|k| place(k, heights[k])).collect();
    let mut layer = Layer::new(Role::Main, &first).colored(heights[..size].iter().map(|v| *v as f32).collect(), Palette::Value);
    layer.grid = Some([w, w]);
    let target = Target::Fills(s.fill(layer));
    // 高さがそのまま画面の高さなら、渡す数は 1/4
    let (o, up) = (row.place(&[0.0; 3]), row.place(&[0.0, 0.0, 1.0]));
    let tracks = if o == [0.0; 3] && up == [0.0, 0.0, 1.0] {
        vec![Track { target, part: Part::Raised, data: heights }]
    } else {
        let all = heights.iter().enumerate().flat_map(|(k, z)| place(k % size, *z)).collect();
        vec![Track { target, part: Part::All, data: all }, Track { target, part: Part::Values, data: heights }]
    };
    s.frames = Some(Frames { tracks, ..Default::default() });
}
