//! 軌跡の行 `@locus(M, t)`・`@locus(M, t, a, b)`（`docs/plan-locus-complex-integral.md` の L2）。
//!
//! 点 M（組か、定義した点の名前）の媒介変数 t を動かした曲線を描く。答えは 3 つ:
//! - 曲線: 今の媒介変数の曲線と同じ道（適応サンプリング）。範囲は引数か、媒介変数の範囲の欄
//! - 今の点: t と同じ名前のスライダーがあれば、その値の所の M（▶ で動かすと、画面が残像を残す）
//! - 作図の線: M の定義に出てくる名前付きの点（A・P）と、図形の関数の引数・2 点の差から決めた線分（`mid(A, P)` なら AP。
//!   自作の関数 `M(A, P)` は、値の決まり方から同じ線。[`crate::views::construct`]）
//!
//! 交点が 2 つある点（円・2 次曲線との交点 `@meet(x^2 + y^2 = 1, y = t)` と、それを使った点。L7）は、交点の選び方ごとの式を
//! 枝の値の集合にして、枝を追ってつないだ曲線で描く（[`branches`]）。

pub mod branches;

use crate::eval::{Params, Program};
use crate::expand::{Def, Defs};
use crate::parser::{BinOp, Expr};
use num_complex::Complex64 as C;

/// 軌跡の行（[`crate::equation::Plot::Locus`]）
#[derive(Clone)]
pub struct Locus {
    /// 曲線の成分（座標の順に、空間の次元の数。リストがあれば組み合わせの数だけ）。変数は `var`
    pub sets: Vec<Vec<Program>>,
    /// 媒介変数の名前
    pub var: String,
    /// 引数で書いた範囲（無ければ範囲の欄）。端は ±∞ でもよい（文書 6 の L5）
    pub range: Option<(f64, f64)>,
    /// 範囲の端を含まないか（始め, 終わり）。`0 < t < π` と書いたとき・±∞ の端（文書 6 の L5）
    pub open: (bool, bool),
    /// `var` と同じ名前のスライダーの値（無ければ None）
    pub now: Option<f64>,
    /// 作図の点（名前と、成分。変数は `var`）
    pub named: Vec<(String, Vec<Program>)>,
    /// 結ぶ線分（`named` の番号の組）
    pub segments: Vec<(usize, usize)>,
    /// 動く点の名前（組で書いたなら空）
    pub label: String,
    /// 方程式（文書 6 の L4）を求める成分の式（展開した後。書いた成分の数だけ。リストで点が 2 つ以上なら None）
    pub exprs: Option<Vec<Expr>>,
    /// 方程式の式のパラメータの値（範囲で重ねるパラメータは除く）
    pub consts: Params,
    /// 直線の族の包絡線 `@envelope(F, a)` を、接点の軌跡として描くもの（文書 6 の L6）
    pub envelope: bool,
    /// `sets` が、交点が 2 つ以上ある 1 つの点の値（交点の選び方ごと）。曲線は枝を追ってつなぐ（文書 6 の L7。[`branches`]）
    pub branches: bool,
}

impl Locus {
    pub fn kind_label(&self) -> String {
        if self.envelope {
            return format!("包絡線（{} を動かした直線の族の、接点の曲線）", self.var);
        }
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
        // 媒介変数は、スライダーがまだ無くても使う名前に入れる（後から同じ名前のスライダーを足したら描き直し、今の点を出す。
        // 式の行がスライダーの行より先に描かれると、今の点が出ないままになっていた）
        if !out.contains(&self.var) {
            out.push(self.var.clone());
        }
        out
    }

    /// 作図の線と今の点を計算する媒介変数の値（スライダーが無ければ範囲の始め。始めが −∞ なら終わり、両方 ∞ なら 0）
    pub fn t_now(&self, range: (f64, f64)) -> f64 {
        self.now.unwrap_or(if range.0.is_finite() {
            range.0
        } else if range.1.is_finite() {
            range.1
        } else {
            0.0
        })
    }

    /// 軌跡の曲線（[`crate::mesh::parametric_curve_nd_ts`] と同じ）。範囲の端が ±∞ なら、t = tan τ（|τ| < π/2）で描く
    pub fn curve_ts(sets: &[Vec<Program>], range: (f64, f64), n: usize, tol: f64) -> (crate::mesh::NdShape, Vec<f64>) {
        if range.0.is_finite() && range.1.is_finite() {
            return crate::mesh::parametric_curve_nd_ts(sets, range, n, tol);
        }
        crate::mesh::parametric_curve_nd_ts_warped(sets, warp_range(range), n, tol, &|tau: f64| tau.tan())
    }

    /// 軌跡の曲線と、頂点ごとの媒介変数の値。交点が 2 つ以上ある点（[`Locus::branches`]）は枝を追ってつなぐ（L7）。
    /// ほかは [`Locus::curve_ts`]
    pub fn curve(&self, range: (f64, f64), n: usize, tol: f64) -> (crate::mesh::NdShape, Vec<f64>) {
        if self.branches {
            if let Some(c) = branches::curve(&self.sets, range, n, tol) {
                return c;
            }
        }
        Self::curve_ts(&self.sets, range, n, tol)
    }

    /// 範囲の中の、割合 `frac`（0〜1）の所の媒介変数の値（端が ±∞ なら t = tan τ で）
    pub fn t_at(range: (f64, f64), frac: f64) -> f64 {
        if range.0.is_finite() && range.1.is_finite() {
            return range.0 + (range.1 - range.0) * frac;
        }
        let (a, b) = warp_range(range);
        (a + (b - a) * frac).tan()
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
    if op != "locus" || !(2..=4).contains(&args.len()) {
        return Err(USAGE.into());
    }
    let Expr::Var(var) = &args[1] else { return Err(USAGE.into()) };
    if crate::equation::coord_index(var).is_some() {
        return Err(format!("座標の {var} は軌跡の動かす文字にできません（t・a など、ほかの文字にしてください）"));
    }
    let var = var.clone();
    let (range, open) = range_args(&args, &var, params)?;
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
    let point_error = || format!("軌跡の点には、組 (x, y) か、定義した点の名前（M = (A + P)/2 など）を書いてください（{} 次元まで）", space.dims);
    // 交点が 2 つある点（円との交点。L7）は、交点の選び方ごとの式（同じ式になる選び方は 1 つ）
    let (variants, given, branches) = match meet_variants(&args[0], &defs)? {
        Some(alts) => {
            let mut out: Vec<Vec<Expr>> = Vec::new();
            let mut given = 2;
            for alt in &alts {
                let Expr::Tuple(mut items) = crate::expand::expand(alt, params)? else { return Err(point_error()) };
                if items.len() < 2 || items.len() > space.dims {
                    return Err(point_error());
                }
                given = items.len();
                items.resize(space.dims, Expr::Num(0.0));
                for v in crate::equation::expand_lists(&items)? {
                    if !out.contains(&v) {
                        out.push(v);
                    }
                }
            }
            if out.len() > branches::MAX_SHEETS {
                return Err(format!("交点の選び方の組み合わせが多すぎます（{} 個まで）", branches::MAX_SHEETS));
            }
            let many = out.len() >= 2;
            (out, given, many)
        }
        None => {
            let (items, given) = point_items_given(&args[0], params, space).ok_or_else(point_error)?;
            (crate::equation::expand_lists(&items)?, given, false)
        }
    };
    if !variants.iter().flatten().any(|e| e.uses_var(&var)) {
        crate::expand::add_note(&format!("点が {var} を使っていないので、軌跡は 1 点です"));
    }
    let exprs = match variants.as_slice() {
        [one] => Some(one[..given].to_vec()),
        _ => None,
    };
    let mut sets = Vec::new();
    for variant in variants {
        // 動かす文字は変数なので、同じ名前のスライダーより優先される
        sets.push(variant.iter().map(|e| Program::compile_with(e, &[var.as_str()], &consts)).collect::<Result<Vec<_>, _>>()?);
    }
    // 作図の点と線分
    let mut at = params.clone();
    at.entry(var.clone()).or_insert_with(|| 0.5.into());
    let mut walk = Walk { defs: &defs, params, at, space, skip: label.clone(), names: Vec::new(), items: Vec::new(), segments: Vec::new(), visited: Vec::new() };
    walk.walk(&tree);
    let mut named = Vec::new();
    for (name, items) in walk.names.iter().zip(walk.items) {
        let progs = items.iter().map(|e| Program::compile_with(e, &[var.as_str()], &consts)).collect::<Result<Vec<_>, _>>()?;
        named.push((name.clone(), progs));
    }
    let now = params.get(&var).map(|c| c.re).filter(|v| v.is_finite());
    Ok(Some(crate::equation::Plot::Locus(Box::new(Locus {
        sets, var, range, open, now, named, segments: walk.segments, label, exprs, consts, envelope: false, branches,
    }))))
}

/// 交点が 2 つある `@meet`（引数に等式の曲線があるもの。円・2 次曲線との交点）を含む点の式を、交点の選び方ごとの式にする（L7）。
/// 中にそういう `@meet` がある定義の名前は、定義の式に置き換える（`M = mid(A, Q)`・`Q = meet(…)` の M も 2 つの値になる）。
/// 同じ引数の `@meet` は同じ選び方（同じ点 Q を 2 回使った式で、別々の根を組み合わせない）。無ければ None
fn meet_variants(e: &Expr, defs: &Defs) -> Result<Option<Vec<Expr>>, String> {
    /// 2 つの値の `@meet` の数の上限（選び方は 2⁴ = 16 通り）
    const MAX_MEETS: usize = 4;
    let inlined = inline_meets(e, defs, 0);
    let found = std::cell::RefCell::new(Vec::<Vec<Expr>>::new());
    inlined.rewrite(&|node| {
        if let Expr::Op { op, args } = node {
            if op == "meet" && curve_meet(args) && !found.borrow().contains(args) {
                found.borrow_mut().push(args.clone());
            }
        }
        None
    });
    let found = found.into_inner();
    if found.is_empty() {
        return Ok(None);
    }
    if found.len() > MAX_MEETS {
        return Err(format!("円・2 次曲線との交点（2 つの値の点）は、1 つの軌跡に {MAX_MEETS} つまでにしてください"));
    }
    Ok(Some((0..1usize << found.len()).map(|mask| choose_meets(&inlined, &found, mask)).collect()))
}

/// `@meet` の引数に等式の曲線があるか（交点が 2 つになりうる。直線どうしの等式なら、選び方によらず同じ点になる）
fn curve_meet(args: &[Expr]) -> bool {
    args.iter().any(|a| matches!(a, Expr::Op { op, .. } if op.starts_with("rel:")))
}

/// 中に [`curve_meet`] の `@meet` がある定義の名前を、定義の式に置き換える（入れ子は 8 段まで）
fn inline_meets(e: &Expr, defs: &Defs, depth: usize) -> Expr {
    if depth > 8 {
        return e.clone();
    }
    e.rewrite(&|node| match node {
        Expr::Var(n) => match defs.get(n) {
            Some(Def::Value(body)) if has_curve_meet(body, defs, depth + 1) => Some(inline_meets(body, defs, depth + 1)),
            _ => None,
        },
        _ => None,
    })
}

fn has_curve_meet(e: &Expr, defs: &Defs, depth: usize) -> bool {
    if depth > 8 {
        return false;
    }
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|node| {
        match node {
            Expr::Op { op, args } if op == "meet" && curve_meet(args) => hit.set(true),
            Expr::Var(n) => {
                if let Some(Def::Value(body)) = defs.get(n) {
                    if has_curve_meet(body, defs, depth + 1) {
                        hit.set(true);
                    }
                }
            }
            _ => {}
        }
        None
    });
    hit.get()
}

/// `found[j]` の引数の `@meet` を、`mask` の j ビットが 0 なら `meet+`、1 なら `meet-` にする（引数の中の `@meet` も）
fn choose_meets(e: &Expr, found: &[Vec<Expr>], mask: usize) -> Expr {
    use crate::expand::geometry::{MEET_MINUS, MEET_PLUS};
    e.rewrite(&|node| match node {
        Expr::Op { op, args } if op == "meet" && curve_meet(args) => {
            let j = found.iter().position(|f| f == args)?;
            let op = if mask >> j & 1 == 0 { MEET_PLUS } else { MEET_MINUS };
            Some(Expr::Op { op: op.into(), args: args.iter().map(|a| choose_meets(a, found, mask)).collect() })
        }
        _ => None,
    })
}

/// 軌跡・包絡線の引数の範囲（3 つ目・4 つ目。数とパラメータだけで、端は ±∞ でもよい）と、端を含まないか。書かなければ None
fn range_args(args: &[Expr], var: &str, params: &Params) -> Result<(Option<(f64, f64)>, (bool, bool)), String> {
    let number = |e: &Expr, what: &str| -> Result<f64, String> {
        if let Some(s) = e.infinity_sign() {
            return Ok(s as f64 * f64::INFINITY);
        }
        let p = Program::compile_with(&crate::expand::expand(e, params)?, &[], params).map_err(|err| crate::eval::param_error(err, || format!("範囲の{what}は、数とパラメータだけで書いてください")))?;
        crate::expand::note_params(p.used_params());
        let mut o = [C::new(0.0, 0.0)];
        p.eval_batch(&[], &mut o);
        if o[0].im.abs() > 1e-12 || o[0].re.is_nan() {
            return Err(format!("範囲の{what}は実数にしてください"));
        }
        Ok(o[0].re)
    };
    Ok(match args.len() {
        4 => {
            let (a, b) = (number(&args[2], "始め")?, number(&args[3], "終わり")?);
            if !(a < b) {
                return Err("範囲は、始め < 終わり にしてください".into());
            }
            // ±∞ の端は含まない
            (Some((a, b)), (a.is_infinite(), b.is_infinite()))
        }
        3 => {
            let (a, b, open) = range_chain(&args[2], var, &number)?;
            (Some((a, b)), open)
        }
        _ => (None, (false, false)),
    })
}

const ENVELOPE_USAGE: &str = "包絡線は envelope(F, a)・envelope(F, a, 0 ≤ a ≤ 1)（F は x, y と動かす文字 a の等式か式）の形で書いてください";

/// `@envelope(F, a)` の行なら包絡線にする（そうでなければ None。文書 6 の L6）。
/// - 直線の族 A(a) x + B(a) y + C(a) = 0 は、F = 0 と ∂F/∂a = 0 の連立 1 次方程式の解（接点）を a の式にし、その軌跡として描く
///   （範囲は引数か、書かなければ実数全体。方程式・除く所は軌跡と同じ道（L4・L5））
/// - 直線でない族は、媒介変数を消した多項式（[`crate::eliminate::envelope::envelope_equation`]）の陰関数として描く
pub fn envelope_line(source: &str, params: &Params, space: &crate::equation::Space) -> Result<Option<crate::equation::Plot>, String> {
    let s = source.trim_start();
    if !s.starts_with("@envelope") || s["@envelope".len()..].trim_start().chars().next() != Some('(') {
        return Ok(None);
    }
    let expr = crate::parser::parse_with(source, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Expr::Op { op, args } = expr else { return Err(ENVELOPE_USAGE.into()) };
    if op != "envelope" || !(2..=4).contains(&args.len()) {
        return Err(ENVELOPE_USAGE.into());
    }
    let Expr::Var(var) = &args[1] else { return Err(ENVELOPE_USAGE.into()) };
    if crate::equation::coord_index(var).is_some() {
        return Err(format!("座標の {var} は包絡線の動かす文字にできません（a・t など、ほかの文字にしてください）"));
    }
    let var = var.clone();
    let (given, open) = range_args(&args, &var, params)?;
    // 族の式 F（= 0 の左辺）。動かす文字は、同じ名前のスライダーがあっても文字のまま
    let mut ps = params.clone();
    ps.remove(&var);
    let f = match &args[0] {
        Expr::Op { op, args: sides } if op == "rel:=" && sides.len() == 2 => Expr::Bin(BinOp::Sub, Box::new(sides[0].clone()), Box::new(sides[1].clone())),
        Expr::Op { op, .. } if op.starts_with("rel:") => return Err("包絡線の族は、等式 1 つ（y = 2ax − a² など）で書いてください".into()),
        e => e.clone(),
    };
    let f = crate::expand::expand(&f, &ps)?;
    let mut consts = params.clone();
    for (n, _, _) in &space.param_ranges {
        consts.remove(n);
    }
    consts.remove(&var);
    let (xn, yn) = ("x", "y");
    let mut used = Vec::new();
    f.collect_vars(&mut used);
    if let Some(c) = used.iter().find(|v| crate::equation::coord_index(v).is_some_and(|k| k >= 2)) {
        return Err(format!("包絡線の族は x, y の式にしてください（{c} は使えません）"));
    }
    if !f.uses_var(&var) {
        return Err(format!("族の式が {var} を使っていません"));
    }
    if !f.uses_var(xn) && !f.uses_var(yn) {
        return Err("族の式が x, y を使っていません".into());
    }
    match line_family(&f, &var, &consts)? {
        Some([px, py]) => {
            let mut items = vec![px, py];
            let exprs = Some(items.clone());
            while items.len() < space.dims {
                items.push(Expr::Num(0.0));
            }
            let sets = vec![items.iter().map(|e| Program::compile_with(e, &[var.as_str()], &consts)).collect::<Result<Vec<_>, _>>()?];
            // 範囲を書かなければ、族の直線全部（a は実数全体。三角関数だけの周期的な族は 1 周期 0 ≤ a ≤ 2π/g）
            let (range, open) = match given {
                Some(r) => (Some(r), open),
                None => match crate::eliminate::period(&items[..2], &var, &consts) {
                    Some(p) => (Some((0.0, p)), (false, false)),
                    None => (Some((f64::NEG_INFINITY, f64::INFINITY)), (true, true)),
                },
            };
            let now = params.get(&var).map(|c| c.re).filter(|v| v.is_finite());
            Ok(Some(crate::equation::Plot::Locus(Box::new(Locus {
                sets, var, range, open, now, named: Vec::new(), segments: Vec::new(), label: String::new(), exprs, consts, envelope: true, branches: false,
            }))))
        }
        None => {
            if given.is_some() {
                crate::expand::add_note("直線でない族の包絡線は、範囲によらず族全体で求めます");
            }
            let hidden = space.with_hidden(&consts);
            let fam = crate::eliminate::envelope::Family::new(&f, &var, [xn, yn], &hidden)?;
            let eq = crate::eliminate::envelope::envelope_equation(&fam, crate::timing::now_ms() + 1000.0)?;
            let g = crate::eliminate::envelope::poly_expr(&eq.polys[0], [xn, yn]);
            let chain = crate::parser::Chain { exprs: vec![g, Expr::Num(0.0)], rels: vec![crate::parser::Rel::Eq], pos: vec![0, 0] };
            let inner = crate::equation::compile_chains(vec![chain], &consts, space)?;
            Ok(Some(crate::equation::Plot::Envelope { inner: Box::new(inner), label: format!("包絡線（{var} を動かした曲線の族）"), equation: eq }))
        }
    }
}

/// 族 F が x, y の 1 次式（直線の族 A(a) x + B(a) y + C(a)）なら、接点（F = 0 と ∂F/∂a = 0 の解）の式 (X(a), Y(a))。
/// 1 次式でなければ None。平行な直線の族・1 点を通る直線の族（包絡線が無い）は、理由
fn line_family(f: &Expr, var: &str, consts: &Params) -> Result<Option<[Expr; 2]>, String> {
    use crate::diff::{div, mul, sub};
    let Ok(prog) = Program::compile_with(f, &["x", "y", var], consts) else { return Ok(None) };
    let val = |x: f64, y: f64, a: f64| -> Option<f64> {
        let mut o = [C::new(0.0, 0.0)];
        prog.eval_batch(&[&[x][..], &[y][..], &[a][..]], &mut o);
        (o[0].re.is_finite() && o[0].im.abs() <= 1e-9 * (1.0 + o[0].re.abs())).then_some(o[0].re)
    };
    // 1 次式か（数値で: F(x, y) = F(0, 0) + x (F(1, 0) − F(0, 0)) + y (F(0, 1) − F(0, 0))）
    let mut checked = 0;
    for a in [0.37, 1.31, -0.83, 2.9, -2.2] {
        let (Some(c), Some(ca), Some(cb)) = (val(0.0, 0.0, a), val(1.0, 0.0, a), val(0.0, 1.0, a)) else { continue };
        for (x, y) in [(0.7, -1.3), (-2.1, 0.4), (3.3, 2.6)] {
            let Some(v) = val(x, y, a) else { continue };
            let lin = c + x * (ca - c) + y * (cb - c);
            if (v - lin).abs() > 1e-9 * (1.0 + v.abs() + c.abs() + (x * (ca - c)).abs() + (y * (cb - c)).abs()) {
                return Ok(None);
            }
            checked += 1;
        }
    }
    // 点での値だけでは決めない（sin 10πx は、どの点でも 0）: 次数は式の形で
    let names = ["x", "y", var];
    let shape = |e: &Expr, coords: &[&str]| crate::solve::form::degree(e, coords, &names, consts);
    if checked == 0 || shape(f, &names[..2]).is_none_or(|d| d > 1) {
        return Ok(None);
    }
    let a = crate::diff::diff(f, "x")?;
    let b = crate::diff::diff(f, "y")?;
    let c = f.substitute(&|v| (v == "x" || v == "y").then_some(Expr::Num(0.0)));
    let (da, db, dc) = (crate::diff::diff(&a, var)?, crate::diff::diff(&b, var)?, crate::diff::diff(&c, var)?);
    let det = sub(mul(a.clone(), db.clone()), mul(b.clone(), da.clone()));
    let px = div(sub(mul(b.clone(), dc.clone()), mul(c.clone(), db)), det.clone());
    let py = div(sub(mul(c, da), mul(a, dc)), det.clone());
    // 平行な直線の族（行列式がどこでも 0）・1 点を通る直線の族（接点が動かない）
    let at = |e: &Expr, t: f64| -> Option<f64> {
        let p = Program::compile_with(e, &[var], consts).ok()?;
        let mut o = [C::new(0.0, 0.0)];
        p.eval_batch(&[&[t][..]], &mut o);
        (o[0].re.is_finite() && o[0].im.abs() <= 1e-9 * (1.0 + o[0].re.abs())).then_some(o[0].re)
    };
    let ts = [0.37, 1.31, -0.83, 2.9, -2.2];
    let dets: Vec<f64> = ts.iter().filter_map(|&t| at(&det, t)).collect();
    let sure = |e: &Expr| shape(e, &[var]) == Some(0);
    if dets.is_empty() || dets.iter().all(|d| d.abs() <= 1e-12) && sure(&det) {
        return Err("平行な直線の族なので、包絡線はありません".into());
    }
    let pts: Vec<[f64; 2]> = ts.iter().filter_map(|&t| Some([at(&px, t)?, at(&py, t)?])).collect();
    if pts.len() >= 2 && pts.iter().all(|p| (p[0] - pts[0][0]).abs() <= 1e-9 * (1.0 + p[0].abs()) && (p[1] - pts[0][1]).abs() <= 1e-9 * (1.0 + p[1].abs())) && sure(&px) && sure(&py) {
        return Err(format!("直線がすべて点 ({}, {}) を通るので、包絡線はありません", short(pts[0][0]), short(pts[0][1])));
    }
    Ok(Some([px, py]))
}

/// 数を短く（整数ならそのまま、そうでなければ小数 4 桁）
fn short(v: f64) -> String {
    if (v - v.round()).abs() < 1e-9 { format!("{}", v.round() as i64) } else { format!("{v:.4}") }
}

/// ±∞ の端のある範囲を描く τ の範囲（t = tan τ。端の ±π/2 は、t が大きくなりすぎないよう少し内側。t は ±10⁸ まで）
fn warp_range(range: (f64, f64)) -> (f64, f64) {
    const EDGE: f64 = std::f64::consts::FRAC_PI_2 - 1e-8;
    (range.0.atan().max(-EDGE), range.1.atan().min(EDGE))
}

/// 範囲の関係の連鎖（`0 < t < π`・`0 ≤ t < 2π`・`t ≥ 0`・`π > t > 0`・`t ∈ ℝ` を読んだ `-∞ < t < ∞`）を、
/// 始め・終わりと、端を含まないか（始め, 終わり）にする（文書 6 の L5）
fn range_chain(e: &Expr, var: &str, number: &dyn Fn(&Expr, &str) -> Result<f64, String>) -> Result<(f64, f64, (bool, bool)), String> {
    const CHAIN: &str = "軌跡の範囲は 0 < t < π・0 ≤ t ≤ 1・t ≥ 0 のように、動かす文字を真ん中（か片側）に書いてください";
    let Expr::Op { op, args } = e else { return Err(USAGE.into()) };
    let Some(rels) = op.strip_prefix("rel:") else { return Err(USAGE.into()) };
    let rels: Vec<char> = rels.chars().collect();
    let is_var = |e: &Expr| matches!(e, Expr::Var(n) if n == var);
    // 小さい側から大きい側へ並べ直す（> の連鎖は逆向き）
    let (lo_args, lo_rels): (Vec<&Expr>, Vec<char>) = if rels.iter().all(|r| matches!(r, '<' | '≤')) {
        (args.iter().collect(), rels.clone())
    } else if rels.iter().all(|r| matches!(r, '>' | '≥')) {
        (args.iter().rev().collect(), rels.iter().rev().map(|r| if *r == '>' { '<' } else { '≤' }).collect())
    } else {
        return Err(CHAIN.into());
    };
    let strict = |r: char| r == '<';
    let (a, b, open) = match (lo_args.as_slice(), lo_rels.as_slice()) {
        ([a, t, b], [r1, r2]) if is_var(t) => (number(a, "始め")?, number(b, "終わり")?, (strict(*r1), strict(*r2))),
        // 片側だけ: t < b・a < t
        ([t, b], [r]) if is_var(t) => (f64::NEG_INFINITY, number(b, "終わり")?, (true, strict(*r))),
        ([a, t], [r]) if is_var(t) => (number(a, "始め")?, f64::INFINITY, (strict(*r), true)),
        _ => return Err(CHAIN.into()),
    };
    if !(a < b) {
        return Err("軌跡の範囲は、始め < 終わり にしてください".into());
    }
    // ±∞ の端は含まない
    Ok((a, b, (open.0 || a.is_infinite(), open.1 || b.is_infinite())))
}

/// 点の式を展開して、空間の次元の数の成分にする（組でなければ None）
fn point_items(e: &Expr, params: &Params, space: &crate::equation::Space) -> Option<Vec<Expr>> {
    point_items_given(e, params, space).map(|(items, _)| items)
}

/// [`point_items`] と、書いた成分の数（足りない成分は 0 で埋める）
fn point_items_given(e: &Expr, params: &Params, space: &crate::equation::Space) -> Option<(Vec<Expr>, usize)> {
    let Ok(Expr::Tuple(mut items)) = crate::expand::expand(e, params) else { return None };
    if items.len() < 2 || items.len() > space.dims {
        return None;
    }
    let given = items.len();
    while items.len() < space.dims {
        items.push(Expr::Num(0.0));
    }
    Some((items, given))
}

/// 作図の点と線分を集める（定義の式の木をたどる。名前付きの点の定義の中にも入る）
struct Walk<'a> {
    defs: &'a crate::expand::Defs,
    params: &'a Params,
    /// `params` に、動かす文字の値も入れたもの（自作の関数の引数を結ぶ線を決めるとき）
    at: Params,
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
            // 自作の関数 M(A, P): 値の決まり方から、専用の名前と同じ線（文書 33 の TS5）
            Expr::Apply { name, primes: 0, args } if matches!(self.defs.get(name), Some(Def::Function { .. })) => {
                // 名前の付いた点を渡した呼び出しだけ（数の関数 f(t) を余分に計算しない）
                if args.iter().any(|a| matches!(a, Expr::Index { .. }) || self.point(a).is_some()) {
                    for (a, b) in crate::views::construct::links(e, &self.at) {
                        let (p, q) = (self.point(&Expr::Var(a)), self.point(&Expr::Var(b)));
                        self.segment(p, q);
                    }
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
            Expr::Call(_, args) | Expr::Tuple(args) | Expr::List(args, ..) | Expr::Apply { args, .. } | Expr::Op { args, .. } => {
                args.iter().for_each(|a| self.walk(a));
            }
            Expr::Binder { args, body, .. } => {
                args.iter().for_each(|a| self.walk(a));
                self.walk(body);
            }
            Expr::Matrix { items, .. } => items.iter().for_each(|a| self.walk(a)),
            Expr::Index { index, .. } => self.walk(index),
            Expr::Num(_) | Expr::Const(_) | Expr::Prime { .. } | Expr::Cond(_) | Expr::Text(_) => {}
        }
    }
}

// ---- ドラッグの取っ手（文書 6 の N4・D5）----

/// ドラッグの取っ手（N4）。画面の点の位置と、動かしたときに変えるスライダー
#[derive(Debug, Clone)]
pub struct Handle {
    /// 今の位置（表示中の座標。2D は縦 0）
    pub at: [f64; 3],
    pub kind: HandleKind,
}

#[derive(Debug, Clone)]
pub enum HandleKind {
    /// 1 つのパラメータで決まる点: その値を変えると曲線の上を動く。curve は (値, 点) を細かく取った列（線の切れ目は値も点も NaN）
    Along { param: String, curve: Vec<(f64, [f64; 3])> },
    /// 2 つ（3D は 3 つ）のパラメータの 1 次式で決まる点: p = p0 + J (a − a0)。`values` は今の値 a0、
    /// `jacobian` は表示中の座標についての 3 × k の行列（行ごと）
    Free { params: Vec<String>, values: Vec<f64>, jacobian: Vec<f64> },
    /// 動かせない点（パラメータを 2 つ以上使う曲がった式・4 つ以上のパラメータ）。押すと札に理由を出す
    Fixed { params: Vec<String> },
}

/// 曲線に沿って動く取っ手の、パラメータを動かす点の数
const ALONG_SAMPLES: usize = 256;

/// 行の取っ手（無ければ空）。点の行 `(a, b)`・点の定義の行 `A = (a, b)`・軌跡の行の今の点。
/// `sliders` はスライダーの (名前, 最小, 最大)
pub fn handles_of(source: &str, s: &crate::pick::Setting, sliders: &[(String, f64, f64)]) -> Result<Vec<Handle>, String> {
    let slider = |n: &str| sliders.iter().find(|(m, _, _)| m == n);
    let consts = s.params;
    // 軌跡の行: 今の点は、軌跡の曲線に沿って動く（曲線は L2 と同じ道。頂点ごとの媒介変数の値も同じ）
    let head = source.trim_start();
    if head.starts_with("@locus") || head.starts_with("@envelope") {
        let plot = if head.starts_with("@locus") { locus_line(source, consts, s.space)? } else { envelope_line(source, consts, s.space)? };
        let Some(crate::equation::Plot::Locus(l)) = plot else { return Ok(Vec::new()) };
        let (Some(now), Some(_), Some(first)) = (l.now, slider(&l.var), l.sets.first()) else { return Ok(Vec::new()) };
        let range = l.range.unwrap_or_else(|| (s.range)(&l.var));
        let (shape, ts) = Locus::curve_ts(std::slice::from_ref(first), range, 400, s.size * 1e-4);
        let d = shape.dims.max(1);
        let curve = shape
            .points
            .chunks_exact(d)
            .zip(&ts)
            .map(|(p, &t)| if t.is_finite() && p.iter().all(|v| v.is_finite()) { (t, s.show(p)) } else { (f64::NAN, [f64::NAN; 3]) })
            .collect();
        let at = s.show(&Locus::eval(first, now));
        return Ok(vec![Handle { at, kind: HandleKind::Along { param: l.var.clone(), curve } }]);
    }
    // 同値類の行 [a]_R（文書 13 の QT0）: 点 a を動かす（実数の台の a は横軸の上の点 (a, 0)）
    let class_point = crate::relation::class::class_of_line(source).map(|(a, _, _)| match a {
        Expr::Tuple(_) => a,
        e => Expr::Tuple(vec![e, Expr::Num(0.0)]),
    });
    // 点の行・点の定義の行
    let names = crate::expand::names();
    let chains;
    let point = match &class_point {
        Some(p) => p,
        None => {
            let Ok(c) = crate::parser::parse_system_with(source, &names) else { return Ok(Vec::new()) };
            chains = c;
            let [chain] = chains.as_slice() else { return Ok(Vec::new()) };
            match (chain.rels.as_slice(), chain.exprs.as_slice()) {
                ([], [e]) => e,
                ([crate::parser::Rel::Eq], [Expr::Var(n), e]) if crate::equation::coord_index(n).is_none() => e,
                _ => return Ok(Vec::new()),
            }
        }
    };
    let Some(items) = point_items(point, consts, s.space) else { return Ok(Vec::new()) };
    // リストの点（組み合わせが 2 つ以上）は動かさない
    let Ok(variants) = crate::equation::expand_lists(&items) else { return Ok(Vec::new()) };
    let [items] = variants.as_slice() else { return Ok(Vec::new()) };
    let mut vars = Vec::new();
    for e in items {
        e.collect_vars(&mut vars);
    }
    // スライダーでない文字（座標・媒介変数）を使う行は、点ではなく曲線・図形
    if vars.is_empty() || vars.iter().any(|v| slider(v).is_none()) {
        return Ok(Vec::new());
    }
    // スライダーの順にそろえる
    let params: Vec<String> = sliders.iter().map(|(n, _, _)| n.clone()).filter(|n| vars.contains(n)).collect();
    let vs: Vec<&str> = params.iter().map(String::as_str).collect();
    let progs = items.iter().map(|e| Program::compile_with(e, &vs, consts)).collect::<Result<Vec<_>, _>>()?;
    let eval = |a: &[f64]| -> Vec<f64> {
        let inputs: Vec<&[f64]> = a.iter().map(std::slice::from_ref).collect();
        progs
            .iter()
            .map(|p| {
                let mut o = [C::new(0.0, 0.0)];
                p.eval_batch(&inputs, &mut o);
                if o[0].im.abs() > 1e-9 * (1.0 + o[0].re.abs()) { f64::NAN } else { o[0].re }
            })
            .collect()
    };
    let now: Vec<f64> = params.iter().map(|n| consts.get(n).map_or(0.0, |c| c.re)).collect();
    let p0 = eval(&now);
    if p0.iter().any(|v| !v.is_finite()) {
        return Ok(Vec::new());
    }
    let at = s.show(&p0);
    if params.len() == 1 {
        let (_, lo, hi) = slider(&params[0]).cloned().unwrap_or_default();
        let curve = (0..ALONG_SAMPLES)
            .map(|k| {
                let a = lo + (hi - lo) * k as f64 / (ALONG_SAMPLES - 1) as f64;
                let p = eval(&[a]);
                if p.iter().all(|v| v.is_finite()) { (a, s.show(&p)) } else { (f64::NAN, [f64::NAN; 3]) }
            })
            .collect();
        return Ok(vec![Handle { at, kind: HandleKind::Along { param: params[0].clone(), curve } }]);
    }
    // 2〜3 個: 成分がパラメータの 1 次式か（記号微分が、どのパラメータも使わない定数か）
    let linear = params.len() <= 3
        && items.iter().all(|e| {
            params.iter().all(|p| match crate::diff::diff(e, p) {
                Ok(d) => !params.iter().any(|q| d.uses_var(q)),
                Err(_) => false,
            })
        });
    if !linear {
        return Ok(vec![Handle { at, kind: HandleKind::Fixed { params } }]);
    }
    // 表示中の座標についてのヤコビ行列（表示の写し方は 1 次なので、各パラメータを 1 だけ動かした差）
    let k = params.len();
    let mut jacobian = vec![0.0; 3 * k];
    for c in 0..k {
        let mut a = now.clone();
        a[c] += 1.0;
        let q = s.show(&eval(&a));
        for r in 0..3 {
            jacobian[r * k + c] = q[r] - at[r];
        }
    }
    if jacobian.iter().any(|v| !v.is_finite()) {
        return Ok(Vec::new());
    }
    Ok(vec![Handle { at, kind: HandleKind::Free { params, values: now, jacobian } }])
}

/// 取っ手を画面に渡す形にする: 取っ手ごとに [種類, x, y, z, パラメータの数 k, (スライダーの番号) × k, データの数 m, データ × m]。
/// 種類 0: 曲線に沿って（データは [値, x, y, z] の列）、1: 自由（データは今の値 k 個とヤコビ行列 3k 個）、2: 動かせない（データなし）
pub fn encode_handles(handles: &[Handle], sliders: &[(String, f64, f64)]) -> Vec<f64> {
    let index = |n: &String| sliders.iter().position(|(m, _, _)| m == n).map_or(-1.0, |k| k as f64);
    let mut out = Vec::new();
    for h in handles {
        let (kind, params, data): (f64, Vec<&String>, Vec<f64>) = match &h.kind {
            HandleKind::Along { param, curve } => (0.0, vec![param], curve.iter().flat_map(|(v, p)| [*v, p[0], p[1], p[2]]).collect()),
            HandleKind::Free { params, values, jacobian } => (1.0, params.iter().collect(), values.iter().chain(jacobian).copied().collect()),
            HandleKind::Fixed { params } => (2.0, params.iter().collect(), Vec::new()),
        };
        out.extend([kind, h.at[0], h.at[1], h.at[2], params.len() as f64]);
        out.extend(params.into_iter().map(index));
        out.push(data.len() as f64);
        out.extend(data);
    }
    out
}
