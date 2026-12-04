//! 軌跡の行 `@locus(M, t)`・`@locus(M, t, a, b)`（`docs/plan-locus-complex-integral.md` の L2）。
//!
//! 点 M（組か、定義した点の名前）の媒介変数 t を動かした曲線を描く。答えは 3 つ:
//! - 曲線: 今の媒介変数の曲線と同じ道（適応サンプリング）。範囲は引数か、媒介変数の範囲の欄
//! - 今の点: t と同じ名前のスライダーがあれば、その値の所の M（▶ で動かすと、画面が残像を残す）
//! - 作図の線: M の定義に出てくる名前付きの点（A・P）と、図形の関数の引数・2 点の差から決めた線分（`mid(A, P)` なら AP）

use crate::eval::{Params, Program};
use crate::expand::Def;
use crate::parser::{BinOp, Expr};
use num_complex::Complex64 as C;

/// 軌跡の行（[`crate::equation::Plot::Locus`]）
pub struct Locus {
    /// 曲線の成分（座標の順に、空間の次元の数。リストがあれば組み合わせの数だけ）。変数は `var`
    pub sets: Vec<Vec<Program>>,
    /// 媒介変数の名前
    pub var: String,
    /// 引数で書いた範囲（無ければ範囲の欄）
    pub range: Option<(f64, f64)>,
    /// `var` と同じ名前のスライダーの値（無ければ None）
    pub now: Option<f64>,
    /// 作図の点（名前と、成分。変数は `var`）
    pub named: Vec<(String, Vec<Program>)>,
    /// 結ぶ線分（`named` の番号の組）
    pub segments: Vec<(usize, usize)>,
    /// 動く点の名前（組で書いたなら空）
    pub label: String,
}

impl Locus {
    pub fn kind_label(&self) -> String {
        if self.label.is_empty() {
            format!("軌跡（{} を動かした点の曲線）", self.var)
        } else {
            format!("軌跡（{} を動かした点 {} の曲線）", self.var, self.label)
        }
    }

    /// 使ったパラメータ（スライダーの今の点を出すなら、媒介変数と同じ名前のスライダーも）
    pub fn used_params(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let progs = self.sets.iter().flatten().chain(self.named.iter().flat_map(|(_, p)| p));
        for n in progs.flat_map(|p| p.used_params()) {
            if !out.contains(n) {
                out.push(n.clone());
            }
        }
        if self.now.is_some() && !out.contains(&self.var) {
            out.push(self.var.clone());
        }
        out
    }

    /// 作図の線と今の点を計算する媒介変数の値（スライダーが無ければ範囲の始め）
    pub fn t_now(&self, range: (f64, f64)) -> f64 {
        self.now.unwrap_or(range.0)
    }

    /// 媒介変数の値 t での点（座標の順）。複素数の値・定義されない所は NaN
    pub fn eval(progs: &[Program], t: f64) -> Vec<f64> {
        progs
            .iter()
            .map(|p| {
                let mut o = [C::new(0.0, 0.0)];
                p.eval_batch(&[&[t][..]], &mut o);
                if o[0].im.abs() > 1e-9 * (1.0 + o[0].re.abs()) {
                    f64::NAN
                } else {
                    o[0].re
                }
            })
            .collect()
    }

    /// 作図の線の組の名前（"AP" など。テストと画面の説明用）
    pub fn segment_names(&self) -> Vec<String> {
        self.segments.iter().map(|&(a, b)| format!("{}{}", self.named[a].0, self.named[b].0)).collect()
    }
}

const USAGE: &str = "軌跡は locus(M, t)・locus(M, t, a, b)（M は点の名前か組、t は動かす文字、a ≤ t ≤ b は範囲）の形で書いてください";

/// `@locus(…)` の行なら軌跡にする（そうでなければ None）
pub fn locus_line(source: &str, params: &Params, space: &crate::equation::Space) -> Result<Option<crate::equation::Plot>, String> {
    let s = source.trim_start();
    if !s.starts_with("@locus") || s["@locus".len()..].trim_start().chars().next() != Some('(') {
        return Ok(None);
    }
    let expr = crate::parser::parse_with(source, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Expr::Op { op, args } = expr else { return Err(USAGE.into()) };
    if op != "locus" || !(args.len() == 2 || args.len() == 4) {
        return Err(USAGE.into());
    }
    let Expr::Var(var) = &args[1] else { return Err(USAGE.into()) };
    if crate::equation::coord_index(var).is_some() {
        return Err(format!("座標の {var} は軌跡の動かす文字にできません（t・a など、ほかの文字にしてください）"));
    }
    let var = var.clone();
    // 範囲（数とパラメータだけ）
    let range = if args.len() == 4 {
        let number = |e: &Expr, what: &str| -> Result<f64, String> {
            let p = Program::compile_with(&crate::expand::expand(e, params)?, &[], params).map_err(|_| format!("軌跡の範囲の{what}は、数とパラメータだけで書いてください"))?;
            crate::expand::note_params(p.used_params());
            let mut o = [C::new(0.0, 0.0)];
            p.eval_batch(&[], &mut o);
            if o[0].im.abs() > 1e-12 || !o[0].re.is_finite() {
                return Err(format!("軌跡の範囲の{what}は実数にしてください"));
            }
            Ok(o[0].re)
        };
        Some((number(&args[2], "始め")?, number(&args[3], "終わり")?))
    } else {
        None
    };
    // 点（名前なら定義の式の木を残す。作図の線に使う）
    let defs = crate::expand::current_defs();
    let (label, tree) = match &args[0] {
        Expr::Var(n) => match defs.get(n) {
            Some(Def::Value(e)) => (n.clone(), e.clone()),
            _ => (String::new(), args[0].clone()),
        },
        e => (String::new(), e.clone()),
    };
    let mut consts = params.clone();
    for (n, _, _) in &space.param_ranges {
        consts.remove(n);
    }
    let items = point_items(&args[0], params, space).ok_or_else(|| {
        format!("軌跡の点には、組 (x, y) か、定義した点の名前（M = (A + P)/2 など）を書いてください（{} 次元まで）", space.dims)
    })?;
    if !items.iter().any(|e| e.uses_var(&var)) {
        crate::expand::add_note(&format!("点が {var} を使っていないので、軌跡は 1 点です"));
    }
    let mut sets = Vec::new();
    for variant in crate::equation::expand_lists(&items)? {
        // 動かす文字は変数なので、同じ名前のスライダーより優先される
        sets.push(variant.iter().map(|e| Program::compile_with(e, &[var.as_str()], &consts)).collect::<Result<Vec<_>, _>>()?);
    }
    // 作図の点と線分
    let mut walk = Walk { defs: &defs, params, space, skip: label.clone(), names: Vec::new(), items: Vec::new(), segments: Vec::new(), visited: Vec::new() };
    walk.walk(&tree);
    let mut named = Vec::new();
    for (name, items) in walk.names.iter().zip(walk.items) {
        let progs = items.iter().map(|e| Program::compile_with(e, &[var.as_str()], &consts)).collect::<Result<Vec<_>, _>>()?;
        named.push((name.clone(), progs));
    }
    let now = params.get(&var).map(|c| c.re).filter(|v| v.is_finite());
    Ok(Some(crate::equation::Plot::Locus(Box::new(Locus { sets, var, range, now, named, segments: walk.segments, label }))))
}

/// 点の式を展開して、空間の次元の数の成分にする（組でなければ None）
fn point_items(e: &Expr, params: &Params, space: &crate::equation::Space) -> Option<Vec<Expr>> {
    let Ok(Expr::Tuple(mut items)) = crate::expand::expand(e, params) else { return None };
    if items.len() < 2 || items.len() > space.dims {
        return None;
    }
    while items.len() < space.dims {
        items.push(Expr::Num(0.0));
    }
    Some(items)
}

/// 作図の点と線分を集める（定義の式の木をたどる。名前付きの点の定義の中にも入る）
struct Walk<'a> {
    defs: &'a crate::expand::Defs,
    params: &'a Params,
    space: &'a crate::equation::Space,
    /// 動く点そのもの（作図の点には入れない）
    skip: String,
    names: Vec<String>,
    /// 名前付きの点の成分（`names` と同じ順。リストのある点は最初の組み合わせ）
    items: Vec<Vec<Expr>>,
    segments: Vec<(usize, usize)>,
    /// 定義の中に入った名前（同じ定義に 2 度入らない）
    visited: Vec<String>,
}

impl Walk<'_> {
    /// 名前付きの点なら、その番号（初めてなら足す）
    fn point(&mut self, e: &Expr) -> Option<usize> {
        let Expr::Var(n) = e else { return None };
        if *n == self.skip || !matches!(self.defs.get(n), Some(Def::Value(_))) {
            return None;
        }
        if let Some(k) = self.names.iter().position(|m| m == n) {
            return Some(k);
        }
        let items = point_items(e, self.params, self.space)?;
        let first = crate::equation::expand_lists(&items).ok()?.into_iter().next()?;
        self.names.push(n.clone());
        self.items.push(first);
        Some(self.names.len() - 1)
    }

    fn segment(&mut self, a: Option<usize>, b: Option<usize>) {
        let (Some(a), Some(b)) = (a, b) else { return };
        if a == b || self.segments.iter().any(|&(p, q)| (p, q) == (a, b) || (p, q) == (b, a)) {
            return;
        }
        self.segments.push((a, b));
    }

    fn walk(&mut self, e: &Expr) {
        match e {
            Expr::Op { op, args } if crate::expand::geometry::is_name(op) || (op == "angle" && args.len() == 3) => {
                let pts: Vec<Option<usize>> = args.iter().map(|a| self.point(a)).collect();
                // 図形の関数ごとの、結ぶ点の組（引数の番号）
                let pairs: &[(usize, usize)] = match (op.as_str(), args.len()) {
                    ("mid" | "divide" | "dist", _) => &[(0, 1)],
                    ("foot", _) | ("reflect", 3) => &[(1, 2)],
                    ("reflect", _) => &[(0, 1)],
                    ("rotate", _) => &[(1, 0)],
                    ("meet", _) => &[(0, 1), (2, 3)],
                    ("angle", _) => &[(1, 0), (1, 2)],
                    // 三角形の重心・外心・内心・垂心は 3 辺
                    _ => &[(0, 1), (1, 2), (2, 0)],
                };
                for &(i, j) in pairs {
                    self.segment(pts.get(i).copied().flatten(), pts.get(j).copied().flatten());
                }
                args.iter().for_each(|a| self.walk(a));
            }
            // 2 点の差 P − A は線分 AP
            Expr::Bin(BinOp::Sub, a, b) => {
                let (p, q) = (self.point(a), self.point(b));
                self.segment(q, p);
                self.walk(a);
                self.walk(b);
            }
            Expr::Var(n) => {
                if self.point(e).is_some() && !self.visited.contains(n) {
                    self.visited.push(n.clone());
                    if let Some(Def::Value(body)) = self.defs.get(n) {
                        let body = body.clone();
                        self.walk(&body);
                    }
                }
            }
            Expr::Neg(a) => self.walk(a),
            Expr::Bin(_, a, b) => {
                self.walk(a);
                self.walk(b);
            }
            Expr::Call(_, args) | Expr::Tuple(args) | Expr::List(args) | Expr::Apply { args, .. } | Expr::Op { args, .. } => {
                args.iter().for_each(|a| self.walk(a));
            }
            Expr::Binder { args, body, .. } => {
                args.iter().for_each(|a| self.walk(a));
                self.walk(body);
            }
            Expr::Matrix { items, .. } => items.iter().for_each(|a| self.walk(a)),
            Expr::Index { index, .. } => self.walk(index),
            Expr::Num(_) | Expr::Const(_) | Expr::Prime { .. } | Expr::Cond(_) => {}
        }
    }
}
