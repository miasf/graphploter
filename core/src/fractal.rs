//! 式から描くフラクタル（文書 3 `docs/plan-fractal-hyperbolic.md`）。
//!
//! F0: 脱出時間の基準の実装（CPU）。平面の点ごとに、同じ規則 $z_{n+1} = R(z_n, x, y)$ を何度もくり返し、
//! $\lvert z_n\rvert$ が脱出半径 $R$ を超えた回数で色を付ける（超えない点は内側）。
//! くり返しは**くり返しのまま**計算する（項を式に展開しない。2.3）。規則と初項は、$z_n$ を $u + iv$ に置き換えた
//! 変数 $(u, v, x, y)$ の命令列（[`Program`]）にし、まだ脱出していない画素だけを詰めて [`Program::eval_batch`] で 1 回ずつ進める。
//!
//! 回数の数え方: 初項を $z_0$ として、$\lvert z_n\rvert > R$ になった最初の $n$（$0 \le n \le N$。$z_N$ まで調べる）。
//! $c = 1$・$R = 2$ なら $z_1 = 1$、$z_2 = 2$、$z_3 = 5$ で $n = 3$。値が NaN・$\infty$ になった画素も、その回で脱出したとみなす。
//! GPU の材質（F2）は同じ数え方にする。
//!
//! F2: 2D 表示の画素ごとの図。規則と初項を F1 の複素数の GLSL（[`crate::eval::glsl_complex_bundle`]）にし、
//! 決まった名前の関数 `vec2 fStart(vec2 q)`・`vec2 fStep(vec2 z, vec2 q)`（文書 3 の 2.5）を作る（[`escape_gpu`]）。
//! スライダーは定数に畳まずに uniform の `uParam` にする（$c$ を動かしても GLSL を作り直さない）。複素数のスライダーは実部・虚部の 2 つ。
//! 回数の上限・脱出半径・次数も uniform（画面の材質 `web/src/lib/fractalMaterial.ts`）。GLSL に移せない式は、
//! `plot` が CPU の基準の実装で予備の画像を作る（[`fallback_size`]）。
//!
//! F3・F4 は下の区切り（ニュートン法の図・ジュリア集合の小窓）。F5: 反復の写像で点の群を動かす（[`IterMap`]・[`iterate_path`]。いちばん下の区切り）。
//!
//! F7 の 1: 組の状態 `@escape(u_0, v_0, N)`（2〜4 本の実数の漸化式）と、前の 2 項を使う漸化式 $z_{n+1} = R(z_n, z_{n-1})$（割線法）。
//! 実数の 2 本の組は $u + iv$ の 1 つの複素数に詰める（1 レーン。今までの道のまま）。3〜4 本の組と 2 項の漸化式は、
//! 2 つ目のレーン（[`EscapeRule::wide`]）を足した `vec4` の状態にする（命令列の変数は [`STATE4_VARS`]、GLSL は `iStart`・`iStep`）。
//! 脱出の判定は状態のユークリッドの長さ。CPU の道は、まだ動いている点だけを詰めた [`Batch`] で進める

use crate::eval::{Params, Program};
use num_complex::Complex64 as C;
use crate::expand::{StateForm, ESCAPE_VARS, STATE4_VARS};
use crate::parser::{BinOp, Constant, Expr};
use std::cell::RefCell;
use std::fmt::Write;

/// 脱出時間の規則（[`escape_rule`]）。命令列の変数はどちらも $(u, v, x, y)$（[`ESCAPE_VARS`]）で、スライダーは定数に畳んである
#[derive(Debug, Clone)]
pub struct EscapeRule {
    /// 数列の名前（`z`）
    pub name: String,
    /// 規則 $z_{n+1} = R(z_n, x, y)$（$z_n = u + iv$）
    pub step: Program,
    /// 初項 $z_0$（$u$・$v$ は使わない）
    pub start: Program,
    /// 式に書いた最大の回数 N
    pub max_iter: u32,
    /// 2 つ目のレーン（状態の成分 2・3）の規則と初項（文書 3 の F7 の 1。実数の 3〜4 本の組・2 項の漸化式 $(z_n, z_{n-1})$）。
    /// あるときは、`step`・`start` も含めて全部の命令列の変数が [`STATE4_VARS`]（[成分 0, 成分 1, $x$, $y$, 成分 2, 成分 3]）
    pub wide: Option<(Program, Program)>,
    /// 2 項の漸化式（F7）: 前の 2 項が同じ点（$z_n = z_{n-1}$。収束した点）で次の値が出ないときは、その点に留まる
    /// （割線法は収束した次の回に $0/0$ になり、点の群を動かす見せ方で着いた点が消えるため）
    pub hold: bool,
}

impl EscapeRule {
    /// 状態の成分の数（1 レーンなら 2、2 レーンなら 4。文書 3 の F7）
    pub fn dim(&self) -> usize {
        if self.wide.is_some() {
            4
        } else {
            2
        }
    }
}

/// 規則と初項の式を命令列にする（スライダーは定数に畳む）
fn compile_parts(parts: &crate::expand::EscapeParts, params: &Params) -> Result<EscapeRule, String> {
    let vars: &[&str] = if parts.wide.is_some() { &STATE4_VARS } else { &ESCAPE_VARS };
    let step = Program::compile_with(&parts.step, vars, params)?;
    let start = Program::compile_with(&parts.start, vars, params)?;
    crate::expand::note_params(step.used_params());
    crate::expand::note_params(start.used_params());
    let wide = match &parts.wide {
        Some((s, t)) => {
            let (s, t) = (Program::compile_with(s, vars, params)?, Program::compile_with(t, vars, params)?);
            crate::expand::note_params(s.used_params());
            crate::expand::note_params(t.used_params());
            Some((s, t))
        }
        None => None,
    };
    Ok(EscapeRule { name: parts.name.clone(), step, start, max_iter: parts.max_iter, wide, hold: parts.form == StateForm::TwoTerm })
}

/// 状態の形の説明（行の説明に出す。文書 3 の F7）
fn form_label(parts: &crate::expand::EscapeParts) -> String {
    match parts.form {
        StateForm::One => format!("{} の漸化式", parts.name),
        StateForm::Pair | StateForm::Tuple(_) => format!("組 ({}) の漸化式", parts.name),
        StateForm::TwoTerm => format!("{} の 2 項の漸化式", parts.name),
    }
}

/// 脱出時間の画像（[`escape_raster`]）。画素 $(i, j)$ の値は `nu[j * w + i]`、$j = 0$ が下端（$y_0$ の側）の行
#[derive(Debug, Clone)]
pub struct EscapeRaster {
    pub w: usize,
    pub h: usize,
    /// 表示範囲 $[x_0, x_1, y_0, y_1]$
    pub rect: [f64; 4],
    /// なめらかにした回数 $\nu$（2.2）。脱出しない画素は $-1$
    pub nu: Vec<f32>,
}

/// `@escape(z_0, N)` の初項と回数から、規則と初項の命令列を作る（定義は [`crate::expand::install`] したもの）
pub fn escape_rule(start: &Expr, steps: &Expr, params: &Params) -> Result<EscapeRule, String> {
    escape_rule_parts(start, steps, params).map(|(r, _)| r)
}

/// [`escape_rule`] と、取り出した規則・初項の式（スライダーは名前のまま。[`escape_gpu`] が uniform にする）
fn escape_rule_parts(start: &Expr, steps: &Expr, params: &Params) -> Result<(EscapeRule, crate::expand::EscapeParts), String> {
    let parts = crate::expand::escape_parts(start, steps, params)?;
    Ok((compile_parts(&parts, params)?, parts))
}

/// 初項の並び（組の状態。文書 3 の F7）から、規則と初項の命令列（`what` は `escape`・`converge`）
fn tuple_rule_parts(starts: &[Expr], steps: &Expr, params: &Params, what: &str) -> Result<(EscapeRule, crate::expand::EscapeParts), String> {
    let parts = crate::expand::rule_parts(starts, steps, params, what)?;
    Ok((compile_parts(&parts, params)?, parts))
}

/// 行 `@escape(z_0, N)`・`@escape(u_0, v_0, N)`（組の状態。文書 3 の F7）の初項の並びと回数の引数
fn escape_args(source: &str) -> Result<(Vec<Expr>, Expr), String> {
    let usage = "脱出時間は escape(z_0, 100) のように、初項と最大の回数を書いてください（組の状態なら escape(u_0, v_0, 100)）";
    let expr = crate::parser::parse_with(source, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Expr::Op { op, args } = expr else { return Err(usage.into()) };
    let Some((steps, starts)) = args.split_last() else { return Err(usage.into()) };
    if op != "escape" || starts.is_empty() {
        return Err(usage.into());
    }
    Ok((starts.to_vec(), steps.clone()))
}

/// 行 `@escape(z_0, N)` から [`escape_rule`]
pub fn escape_rule_of_line(source: &str, params: &Params) -> Result<EscapeRule, String> {
    let (starts, steps) = escape_args(source)?;
    tuple_rule_parts(&starts, &steps, params, "escape").map(|(r, _)| r)
}

/// 行 `@escape(z_0, N)`（文書 3 の F0・F2）。図形のメッシュは作らない。2D 表示なら、画素ごとの図（[`EscapeScene`]）を
/// [`take_scene`] で `plot` に渡す。3D 表示では描かずに説明だけ
pub(crate) fn escape_line(source: &str, params: &Params, space: &crate::equation::Space) -> Result<crate::equation::Plot, String> {
    let (starts, steps) = escape_args(source)?;
    let (rule, parts) = tuple_rule_parts(&starts, &steps, params, "escape")?;
    let d = rule_degree(&rule);
    let order = if d >= 2 { format!("次数 {d}") } else { "次数なし".into() };
    crate::expand::set_kind(format!("脱出時間（{}・{} 回まで・{order}）", form_label(&parts), rule.max_iter));
    if !crate::equation::flat_view() {
        crate::expand::add_note("脱出時間の図は 2D 表示で描きます");
        return Ok(crate::equation::Plot::Multi(Vec::new()));
    }
    let gpu = parts_gpu(&parts, params, &space.complex_params, "脱出時間の規則 fStep と初項 fStart（計算エンジンが作った。文書 3 の F2）");
    if gpu.is_err() {
        crate::expand::add_note("GPU に移せない関数を使うので、粗い画像で描きます");
    }
    // ジュリア集合の小窓（F4）: 初項が座標を使わず、規則が座標を使う行（マンデルブロ集合の形）で、GPU で描けるとき。
    // 2 レーンの状態（F7）は小窓の材質が回せないので出さない（実数の 2 本の組は 1 レーンなので出せる: z₀ = q が (u₀, v₀) = q）
    let julia = gpu.is_ok() && parts.wide.is_none() && julia_ready(&parts.step, &parts.start, params);
    // 臨界点の案内（F7 の 3）: マンデルブロ集合の形（規則が座標を使う 1 本の漸化式）で、初項がどの臨界点とも違えば候補
    let critical = (parts.form == StateForm::One && uses_coords(&parts.step, params)).then(|| Critical::list(&parts, critical_points(&rule, VIEW_RECT.with(|r| r.get()))));
    SCENE.with(|s| *s.borrow_mut() = Some(EscapeScene { rule, degree: d, gpu, roots: None, julia, iterate: None, converge: None, critical }));
    Ok(crate::equation::Plot::Multi(Vec::new()))
}

/// 2D 表示の脱出時間の図（F2。[`escape_line`] が作り、`plot` が [`take_scene`] で受け取る）
#[derive(Debug, Clone)]
pub struct EscapeScene {
    /// CPU の基準の実装（スライダーは定数に畳んである。予備の画像・カーソルの下の点の値）
    pub rule: EscapeRule,
    /// 写像の次数（[`degree`]。0 なら整数の回数で塗る）
    pub degree: u32,
    /// GPU の GLSL。移せない式なら理由（`plot` が予備の画像を作る）
    pub gpu: Result<EscapeGpu, String>,
    /// ニュートン法の図（F3）なら、材質が色を分ける根（[`newton_roots`]）。脱出時間の図なら None
    pub roots: Option<Vec<C>>,
    /// ジュリア集合の小窓（F4）に使える行か（[`julia_ready`]。GPU で描けるときだけ）
    pub julia: bool,
    /// 反復の写像の行 `@iterate(g, N)`（F5）なら状態の形。固定の見せ方は無く、いつも点の群を動かす。脱出時間・ニュートン法の行なら None
    pub iterate: Option<IterShape>,
    /// 収束で塗る行 `@converge(z_0, N)`（F6 の 3）なら、収束先の点（`roots`）ごとの軌道の番号と、点ごとに収束先が違う形か（[`ConvergeInfo`]）
    pub converge: Option<ConvergeInfo>,
    /// 臨界点の案内（F7 の 3。マンデルブロ集合の形の脱出時間の行だけ）。初項の数列の名前・添字と、初項がどれとも違うときの候補（同じなら空）
    pub critical: Option<CriticalHint>,
}

/// 臨界点の案内（[`EscapeScene::critical`]）
#[derive(Debug, Clone, PartialEq)]
pub struct CriticalHint {
    /// 初項の数列の名前と添字（画面が `z_0 = …` の行を探す）
    pub name: String,
    pub first: i64,
    pub points: Vec<Critical>,
}

impl Critical {
    fn list(parts: &crate::expand::EscapeParts, points: Vec<Critical>) -> CriticalHint {
        CriticalHint { name: parts.name.clone(), first: parts.first, points }
    }
}

/// 脱出時間の GPU の GLSL（[`escape_gpu`]）
#[derive(Debug, Clone, PartialEq)]
pub struct EscapeGpu {
    /// `fStart`・`fStep` と、その下請け・uniform の宣言（`#version`・`precision` は付けない）
    pub glsl: String,
    /// uniform `uParam` の並び（複素数のスライダー `c` は `c`・`c.im` の 2 つ）
    pub params: Vec<String>,
    /// その今の値
    pub values: Vec<f64>,
}

thread_local! {
    /// 今の `plot` の脱出時間の図（[`escape_line`] が入れる）
    static SCENE: RefCell<Option<EscapeScene>> = const { RefCell::new(None) };
}

/// [`escape_line`] が作った図を取り出す（`plot` が、コンパイルの前に空にし、後で受け取る）
pub fn take_scene() -> Option<EscapeScene> {
    SCENE.with(|s| s.borrow_mut().take())
}

/// 脱出半径の既定（文書 3 の D3）
pub const DEFAULT_RADIUS: f64 = 256.0;

/// 予備の画像の画素の数（表示範囲の縦横の比に合わせ、約 400 × 300 = 12 万画素）
pub fn fallback_size(rect: [f64; 4]) -> (usize, usize) {
    let [x0, x1, y0, y1] = rect;
    let aspect = ((y1 - y0) / (x1 - x0)).abs();
    let aspect = if aspect.is_finite() && aspect > 0.0 { aspect.clamp(0.05, 20.0) } else { 0.75 };
    let w = (120_000.0 / aspect).sqrt().round().clamp(16.0, 1600.0);
    let h = (w * aspect).round().clamp(16.0, 1600.0);
    (w as usize, h as usize)
}

/// 規則と初項の式（[`crate::expand::EscapeParts`] の `step`・`start`。スライダーは名前のまま）を、GPU の GLSL にする（文書 3 の 2.5）。
/// 使っているスライダーは uniform の `uParam` にする（複素数のスライダー・値が複素数の名前は $p = p_{re} + i\,p_{im}$ の 2 つ）。
/// GLSL に移せない関数を使う式は `Err`
pub fn escape_gpu(step: &Expr, start: &Expr, params: &Params, complex: &[String]) -> Result<EscapeGpu, String> {
    fractal_gpu(step, start, None, params, complex, "脱出時間の規則 fStep と初項 fStart（計算エンジンが作った。文書 3 の F2）")
}

/// 取り出した規則と初項（2 レーンの状態も。文書 3 の F7）の GLSL
fn parts_gpu(parts: &crate::expand::EscapeParts, params: &Params, complex: &[String], title: &str) -> Result<EscapeGpu, String> {
    let wide = parts.wide.as_ref().map(|w| (w, parts.form == StateForm::TwoTerm));
    fractal_gpu(&parts.step, &parts.start, wide, params, complex, title)
}

/// 展開済みの命令列で (u + iv)² + x + iy を認識する。項の順序や括弧は問わない。
/// 多項式の簡約で巨大な項どうしの打消しまで同一視すると、GPU の丸めで別の式になる。
fn mandelbrot_step(step: &Program) -> bool {
    use crate::eval::OpView::*;
    let (ops, out) = step.view();
    let imaginary = |i: usize, k: usize| match ops[i] {
        Bin(BinOp::Mul, a, b) => [(a, b), (b, a)].iter().any(|&(v, j)| {
            matches!(ops[v], Var(n) if n == k) && matches!(ops[j], Const(c) if c == C::i())
        }),
        _ => false,
    };
    let state = |i: usize| match ops[i] {
        Bin(BinOp::Add, a, b) => matches!(ops[a], Var(0)) && imaginary(b, 1)
            || matches!(ops[b], Var(0)) && imaginary(a, 1),
        _ => false,
    };
    let mut terms = vec![out];
    let mut seen = 0;
    while let Some(i) = terms.pop() {
        let bit = match ops[i] {
            Bin(BinOp::Add, a, b) if terms.len() < 2 => {
                terms.extend([a, b]);
                continue;
            }
            Bin(BinOp::Pow, z, n) if state(z) && matches!(ops[n], Const(c) if c == C::new(2.0, 0.0)) => 1,
            Bin(BinOp::Mul, a, b) if state(a) && state(b) => 1,
            Var(2) => 2,
            _ if imaginary(i, 3) => 4,
            _ => return false,
        };
        if seen & bit != 0 { return false; }
        seen |= bit;
    }
    seen == 7
}

/// [`escape_gpu`] の中身（`title` は GLSL の頭のコメント。ニュートン法（F3）も同じ形の `fStart`・`fStep` を作る）。
/// `wide` は 2 つ目のレーンの規則と初項（文書 3 の F7。式の変数は [`STATE4_VARS`]）。あれば `fStart`・`fStep` の代わりに
/// `vec4 iStart(vec2 q)`・`vec4 iStep(vec4 s, vec2 q)` を作り、`#define F_STATE4`・`I_STATE4` を付ける（材質が `vec4` の状態で回す）。
/// 組の 2 つ目の真偽は 2 項の漸化式の留まり（[`EscapeRule::hold`]）
fn fractal_gpu(step: &Expr, start: &Expr, wide: Option<(&(Expr, Expr), bool)>, params: &Params, complex: &[String], title: &str) -> Result<EscapeGpu, String> {
    let base: &[&str] = if wide.is_some() { &STATE4_VARS } else { &ESCAPE_VARS };
    let mut used = Vec::new();
    step.collect_vars(&mut used);
    start.collect_vars(&mut used);
    if let Some(((s, t), _)) = wide {
        s.collect_vars(&mut used);
        t.collect_vars(&mut used);
    }
    used.sort();
    used.dedup();
    used.retain(|n| params.contains_key(n) && !base.contains(&n.as_str()));
    // uniform の名前・値と、命令列の変数の名前（複素数は 2 つの実数の変数に置き換える）
    let mut names = Vec::new();
    let mut values = Vec::new();
    let mut vars: Vec<String> = base.iter().map(|s| s.to_string()).collect();
    let mut swap: Vec<(String, Expr)> = Vec::new();
    for n in &used {
        let v = params[n];
        if complex.contains(n) || v.im != 0.0 {
            let (re, im) = (format!("#re {n}"), format!("#im {n}"));
            let z = Expr::Bin(
                BinOp::Add,
                Box::new(Expr::Var(re.clone())),
                Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Var(im.clone())), Box::new(Expr::Const(Constant::I)))),
            );
            swap.push((n.clone(), z));
            names.extend([n.clone(), format!("{n}.im")]);
            values.extend([v.re, v.im]);
            vars.extend([re, im]);
        } else {
            names.push(n.clone());
            values.push(v.re);
            vars.push(n.clone());
        }
    }
    let put = |e: &Expr| {
        e.rewrite(&|x| match x {
            Expr::Var(v) => swap.iter().find(|(n, _)| n == v).map(|(_, z)| z.clone()),
            _ => None,
        })
    };
    let mut consts = params.clone();
    for n in &used {
        consts.remove(n);
    }
    let var_refs: Vec<&str> = vars.iter().map(String::as_str).collect();
    let step = Program::compile_with(&put(step), &var_refs, &consts)?;
    let start = Program::compile_with(&put(start), &var_refs, &consts)?;
    let idx: Vec<usize> = (base.len()..vars.len()).collect();
    if let Some(((s, t), hold)) = wide {
        let step2 = Program::compile_with(&put(s), &var_refs, &consts)?;
        let start2 = Program::compile_with(&put(t), &var_refs, &consts)?;
        let list = [(&step, "fpStep"), (&step2, "fpStep2"), (&start, "fpStart"), (&start2, "fpStart2")];
        let (body, lens) = crate::eval::glsl_complex_bundle(&list, &idx)?;
        if lens.iter().any(|&n| n != STATE4_VARS.len()) {
            return Err("内部エラー: 脱出時間の GLSL の引数の数が合いません".into());
        }
        let mut glsl = format!("// {title}（状態は vec4。文書 3 の F7）\n#define F_STATE4 1\n#define I_STATE4 1\n");
        if !names.is_empty() {
            let _ = writeln!(glsl, "uniform float uParam[{}];", names.len());
        }
        glsl.push_str(&body);
        glsl.push_str("vec4 iStart(vec2 q) {\n  float p[6];\n  p[0] = 0.0;\n  p[1] = 0.0;\n  p[2] = q.x;\n  p[3] = q.y;\n  p[4] = 0.0;\n  p[5] = 0.0;\n  return vec4(fpStart(p), fpStart2(p));\n}\n");
        glsl.push_str("vec4 iStep(vec4 s, vec2 q) {\n  float p[6];\n  p[0] = s.x;\n  p[1] = s.y;\n  p[2] = q.x;\n  p[3] = q.y;\n  p[4] = s.z;\n  p[5] = s.w;\n  vec4 r = vec4(fpStep(p), fpStep2(p));\n");
        if hold {
            // 2 項の漸化式: 前の 2 項が同じ点（収束した点）で値が出なければ、その点に留まる（EscapeRule::hold と同じ）
            glsl.push_str("  if (s.xy == s.zw && (any(isnan(r)) || any(isinf(r)))) return s;\n");
        }
        glsl.push_str("  return r;\n}\n");
        return Ok(EscapeGpu { glsl, params: names, values });
    }
    let (body, lens) = crate::eval::glsl_complex_bundle(&[(&step, "fpStep"), (&start, "fpStart")], &idx)?;
    if lens.iter().any(|&n| n != ESCAPE_VARS.len()) {
        return Err("内部エラー: 脱出時間の GLSL の引数の数が合いません".into());
    }
    let mut glsl = format!("// {title}\n");
    if mandelbrot_step(&step) {
        glsl.push_str("#define F_MANDELBROT 1\n");
    }
    if !names.is_empty() {
        let _ = writeln!(glsl, "uniform float uParam[{}];", names.len());
    }
    glsl.push_str(&body);
    glsl.push_str("vec2 fStart(vec2 q) {\n  float p[4];\n  p[0] = 0.0;\n  p[1] = 0.0;\n  p[2] = q.x;\n  p[3] = q.y;\n  return fpStart(p);\n}\n");
    glsl.push_str("vec2 fStep(vec2 z, vec2 q) {\n  float p[4];\n  p[0] = z.x;\n  p[1] = z.y;\n  p[2] = q.x;\n  p[3] = q.y;\n  return fpStep(p);\n}\n");
    Ok(EscapeGpu { glsl, params: names, values })
}

/// 行 `@escape(z_0, N)` の GPU の GLSL（テスト・道具用。定義は [`crate::expand::install`] したもの）。
/// `complex` は複素数のスライダーの名前
pub fn escape_gpu_of_line(source: &str, params: &Params, complex: &[String]) -> Result<EscapeGpu, String> {
    let (starts, steps) = escape_args(source)?;
    let parts = crate::expand::rule_parts(&starts, &steps, params, "escape")?;
    parts_gpu(&parts, params, complex, "脱出時間の規則 fStep と初項 fStart（計算エンジンが作った。文書 3 の F2）")
}

/// 写像の次数 $d$（2.2）。$\lvert Z\rvert = 10^6$ と $10^7$ の同じ偏角の 2 点で $f(Z)$ を求め、
/// 傾き $\dfrac{\ln\lvert f(Z_2)\rvert - \ln\lvert f(Z_1)\rvert}{\ln 10}$ を偏角 8 つで調べる（$x = y = 0.1$）。
/// 8 つが $10^{-3}$ 以内でそろい、整数に $10^{-2}$ 以内なら、その整数。そろわなければ（$e^z + c$ など）0
/// （画面は整数の回数で塗る）。
///
/// 計画の $\dfrac{\ln\lvert f(Z)\rvert}{\ln\lvert Z\rvert}$（1 点）では、係数の分だけずれる（$0.5 z^5$ で $5 - \dfrac{\ln 2}{6 \ln 10} \approx 4.95$）ので、
/// 2 つの半径の差にした
pub fn degree(step: &Program) -> u32 {
    let (r1, r2) = (1e6_f64, 1e7_f64);
    let angles: Vec<f64> = (0..8).map(|j| std::f64::consts::TAU * (j as f64 + 0.25) / 8.0).collect();
    let mut us = Vec::with_capacity(16);
    let mut vs = Vec::with_capacity(16);
    for &r in &[r1, r2] {
        for &a in &angles {
            us.push(r * a.cos());
            vs.push(r * a.sin());
        }
    }
    let xs = vec![0.1; us.len()];
    let mut out = vec![C::new(0.0, 0.0); us.len()];
    step.eval_batch(&[&us, &vs, &xs, &xs], &mut out);
    let slopes: Vec<f64> = (0..8).map(|j| (out[8 + j].norm().ln() - out[j].norm().ln()) / (r2 / r1).ln()).collect();
    if slopes.iter().any(|s| !s.is_finite()) {
        return 0;
    }
    let lo = slopes.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = slopes.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let mean = slopes.iter().sum::<f64>() / 8.0;
    if hi - lo > 1e-3 || (mean - mean.round()).abs() > 1e-2 || mean.round() < 0.0 || mean.round() > 1e6 {
        return 0;
    }
    mean.round() as u32
}

/// 規則全体の次数（文書 3 の F7）。1 レーンなら [`degree`]。2 レーン（`vec4` の状態）なら、4 次元の 8 つの向き $d$ で
/// $\lvert F(r d)\rvert$ を $r = 10^6$・$10^7$ で求め、[`degree`] と同じく傾きがそろって整数に近いときだけその整数（$x = y = 0.1$）
pub fn rule_degree(rule: &EscapeRule) -> u32 {
    if rule.wide.is_none() {
        return degree(&rule.step);
    }
    let (r1, r2) = (1e6_f64, 1e7_f64);
    let mut s: Vec<Vec<f64>> = vec![Vec::with_capacity(16); 4];
    for &r in &[r1, r2] {
        for j in 0..8 {
            let a = std::f64::consts::TAU * (j as f64 + 0.25) / 8.0;
            let k = r / std::f64::consts::SQRT_2;
            for (c, w) in s.iter_mut().zip([a.cos(), a.sin(), (a + 1.0).cos(), (a + 1.0).sin()]) {
                c.push(k * w);
            }
        }
    }
    let xs = vec![0.1; 16];
    let mut b = Batch::new(s, xs.clone(), xs);
    b.advance(rule);
    let norm = |i: usize| b.r2(i).sqrt();
    let slopes: Vec<f64> = (0..8).map(|j| (norm(8 + j).ln() - norm(j).ln()) / (r2 / r1).ln()).collect();
    if slopes.iter().any(|s| !s.is_finite()) {
        return 0;
    }
    let lo = slopes.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = slopes.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let mean = slopes.iter().sum::<f64>() / 8.0;
    if hi - lo > 1e-3 || (mean - mean.round()).abs() > 1e-2 || mean.round() < 0.0 || mean.round() > 1e6 {
        return 0;
    }
    mean.round() as u32
}

/// 2 項の漸化式の留まり（[`EscapeRule::hold`]）: 前の状態 $(z_n, z_{n-1})$ が同じ点で、次の状態に有限でない成分があるか
fn held(old: &[f64; 4], new: &[f64; 4]) -> bool {
    old[0] == old[2] && old[1] == old[3] && new.iter().any(|c| !c.is_finite())
}

/// 点の群の状態（文書 3 の F7）。まだ動いている点だけを詰めて持ち、規則を 1 回ずつ進める（脱出時間・ニュートン法の値・収束の CPU の道）。
/// 状態はレーン 0（成分 0・1 = 描く位置・根と比べる複素数 $z$）と、2 レーンならレーン 1（成分 2・3）。規則に渡す座標は `x`・`y`
struct Batch {
    /// 元の点の番号
    idx: Vec<usize>,
    /// 状態の成分の列（2 つか 4 つ）
    s: Vec<Vec<f64>>,
    x: Vec<f64>,
    y: Vec<f64>,
    out: Vec<C>,
    out2: Vec<C>,
}

impl Batch {
    /// 状態の列 `s` と座標から（点の番号は 0, 1, …）
    fn new(s: Vec<Vec<f64>>, x: Vec<f64>, y: Vec<f64>) -> Batch {
        let n = x.len();
        Batch { idx: (0..n).collect(), s, x, y, out: vec![C::new(0.0, 0.0); n], out2: Vec::new() }
    }

    /// 点 $(x_k, y_k)$ ごとの初項の状態から（規則の座標も $(x_k, y_k)$）
    fn start(rule: &EscapeRule, xs: &[f64], ys: &[f64]) -> Batch {
        assert_eq!(xs.len(), ys.len());
        let n = xs.len();
        let zeros = vec![0.0; n];
        let mut out = vec![C::new(0.0, 0.0); n];
        let ins: [&[f64]; 6] = [&zeros, &zeros, xs, ys, &zeros, &zeros];
        let ins = &ins[..if rule.wide.is_some() { 6 } else { 4 }];
        let mut s = Vec::with_capacity(rule.dim());
        rule.start.eval_batch(ins, &mut out);
        s.push(out.iter().map(|z| z.re).collect());
        s.push(out.iter().map(|z| z.im).collect());
        if let Some((_, start2)) = &rule.wide {
            start2.eval_batch(ins, &mut out);
            s.push(out.iter().map(|z| z.re).collect());
            s.push(out.iter().map(|z| z.im).collect());
        }
        Batch::new(s, xs.to_vec(), ys.to_vec())
    }

    fn len(&self) -> usize {
        self.idx.len()
    }

    /// 点 `i` のレーン 0 の値
    fn z(&self, i: usize) -> C {
        C::new(self.s[0][i], self.s[1][i])
    }

    /// 点 `i` の状態のユークリッドの長さの 2 乗
    fn r2(&self, i: usize) -> f64 {
        self.s.iter().map(|c| c[i] * c[i]).sum()
    }

    /// `keep[i]` が真の点だけを残して詰める
    fn retain(&mut self, keep: &[bool]) {
        let mut m = 0;
        for i in 0..self.idx.len() {
            if keep[i] {
                self.idx[m] = self.idx[i];
                for c in self.s.iter_mut() {
                    c[m] = c[i];
                }
                self.x[m] = self.x[i];
                self.y[m] = self.y[i];
                m += 1;
            }
        }
        self.idx.truncate(m);
        for c in self.s.iter_mut() {
            c.truncate(m);
        }
        self.x.truncate(m);
        self.y.truncate(m);
    }

    /// すべての点を規則で 1 回進める（どのレーンも前の状態から計算してから書き換える）
    fn advance(&mut self, rule: &EscapeRule) {
        let m = self.idx.len();
        if self.out.len() < m {
            self.out.resize(m, C::new(0.0, 0.0));
        }
        match &rule.wide {
            None => {
                let ins: [&[f64]; 4] = [&self.s[0], &self.s[1], &self.x, &self.y];
                rule.step.eval_batch(&ins, &mut self.out[..m]);
                for (i, z) in self.out[..m].iter().enumerate() {
                    self.s[0][i] = z.re;
                    self.s[1][i] = z.im;
                }
            }
            Some((step2, _)) => {
                if self.out2.len() < m {
                    self.out2.resize(m, C::new(0.0, 0.0));
                }
                let ins: [&[f64]; 6] = [&self.s[0], &self.s[1], &self.x, &self.y, &self.s[2], &self.s[3]];
                rule.step.eval_batch(&ins, &mut self.out[..m]);
                step2.eval_batch(&ins, &mut self.out2[..m]);
                for i in 0..m {
                    let (a, b) = (self.out[i], self.out2[i]);
                    if rule.hold && held(&[self.s[0][i], self.s[1][i], self.s[2][i], self.s[3][i]], &[a.re, a.im, b.re, b.im]) {
                        continue;
                    }
                    self.s[0][i] = a.re;
                    self.s[1][i] = a.im;
                    self.s[2][i] = b.re;
                    self.s[3][i] = b.im;
                }
            }
        }
    }
}

/// 脱出した回数 $n$ と $\lvert z_n\rvert^2$ から、なめらかにした回数 $\nu = n + 1 - \log_d\!\left(\dfrac{\ln\lvert z_n\rvert}{\ln R}\right)$（2.2）。
/// $d < 2$・$R \le 1$・値が有限でないときは整数の $n$
fn smooth(n: u32, r2: f64, radius: f64, degree: u32) -> f32 {
    if degree < 2 || radius <= 1.0 || !r2.is_finite() {
        return n as f32;
    }
    let ratio = 0.5 * r2.ln() / radius.ln();
    (f64::from(n) + 1.0 - ratio.ln() / f64::from(degree).ln()) as f32
}

/// 点 $(x_k, y_k)$ ごとの $\nu$（[`EscapeRaster::nu`] と同じ値。脱出しなければ $-1$）。
/// まだ脱出していない点だけを詰めた配列で、規則を 1 回ずつ進める
pub fn escape_values(rule: &EscapeRule, xs: &[f64], ys: &[f64], max_iter: u32, radius: f64, degree: u32) -> Vec<f32> {
    escape_loop(rule, Batch::start(rule, xs, ys), max_iter, radius, degree)
}

/// [`escape_values`] の芯: 点ごとの初項の状態と、規則に渡す座標 $(x, y)$ の [`Batch`] から、$s_0, s_1, \ldots$ を調べて $\nu$ を返す
/// （状態の長さは成分のユークリッドの長さ。1 レーンなら $\lvert z\rvert$）。
/// まだ脱出していない点だけを詰めた配列で、規則を 1 回ずつ進める（ジュリア集合の小窓の [`julia_values`] も使う）
fn escape_loop(rule: &EscapeRule, mut b: Batch, max_iter: u32, radius: f64, degree: u32) -> Vec<f32> {
    let mut nu = vec![-1.0_f32; b.len()];
    let r2max = radius * radius;
    let mut keep = Vec::with_capacity(b.len());
    for k in 0..=max_iter {
        // s_k を調べ、脱出した点を外す（NaN も外す: !(r2 <= R²)）
        keep.clear();
        for i in 0..b.len() {
            let r2 = b.r2(i);
            let stay = r2 <= r2max;
            if !stay {
                nu[b.idx[i]] = smooth(k, r2, radius, degree);
            }
            keep.push(stay);
        }
        b.retain(&keep);
        if b.len() == 0 || k == max_iter {
            break;
        }
        b.advance(rule);
    }
    nu
}

/// 表示範囲 `rect` $= [x_0, x_1, y_0, y_1]$ を $w \times h$ 画素に分け、画素の中心で $\nu$ を計算する（2.2）
pub fn escape_raster(rule: &EscapeRule, rect: [f64; 4], w: usize, h: usize, max_iter: u32, radius: f64, degree: u32) -> EscapeRaster {
    let [x0, x1, y0, y1] = rect;
    let (dx, dy) = ((x1 - x0) / w as f64, (y1 - y0) / h as f64);
    let mut xs = Vec::with_capacity(w * h);
    let mut ys = Vec::with_capacity(w * h);
    for j in 0..h {
        let y = y0 + (j as f64 + 0.5) * dy;
        for i in 0..w {
            xs.push(x0 + (i as f64 + 0.5) * dx);
            ys.push(y);
        }
    }
    let nu = escape_values(rule, &xs, &ys, max_iter, radius, degree);
    EscapeRaster { w, h, rect, nu }
}

/// 1 点 $(x, y)$ の $\nu$（カーソルの下の点の値。脱出しなければ $-1$）
pub fn escape_at(rule: &EscapeRule, x: f64, y: f64, max_iter: u32, radius: f64, degree: u32) -> f64 {
    f64::from(escape_values(rule, &[x], &[y], max_iter, radius, degree)[0])
}

/// 1 点 $(x, y)$ の、脱出した回数 $n$ と $\nu$（カーソルの下の点の値。F2）。脱出しなければ `None`
pub fn escape_count_at(rule: &EscapeRule, x: f64, y: f64, max_iter: u32, radius: f64, degree: u32) -> Option<(u32, f64)> {
    let n = escape_at(rule, x, y, max_iter, radius, 0);
    (n >= 0.0).then(|| (n as u32, escape_at(rule, x, y, max_iter, radius, degree)))
}

// ---- F3: ニュートン法の図 ----
//
// 方程式 $f(z) = 0$ の解をニュートン法 $z_{k+1} = z_k - \dfrac{f(z_k)}{f'(z_k)}$ で探すと、始点 $z_0$ によってどの解に着くかが変わる。
// 画素の平面の点 $q$ を始点にし、着いた根で色相、着くまでの回数で明るさを変える（文書 3 の F3）。
// 規則は脱出時間と同じ形（変数 $(u, v, x, y)$ の命令列、初項 $z_0 = x + iy$）にするので、GLSL の `fStart`・`fStep` も F2 と同じ組み立て。
// 回数の数え方も F0 と同じ: $z_0, z_1, \ldots, z_N$ を順に調べ、どれかの根との距離が $\varepsilon$ 未満になった最初の $k$（$0 \le k \le N$）。

/// 根に着いたとみなす距離 $\varepsilon$（画面の材質と同じ）
pub const NEWTON_EPS: f64 = 1e-4;
/// 色を分ける根の数の上限（材質の uniform の配列の長さ）
pub const MAX_ROOTS: usize = 16;
/// 根を探す始点の格子（表示範囲の $64 \times 64$ と、表示範囲によらない $[-4, 4]^2$ の $32 \times 32$）と、1 つの始点から回す回数の上限
const ROOT_GRID: usize = 64;
const ROOT_FIXED_GRID: usize = 32;
const ROOT_FIXED_HALF: f64 = 4.0;
const ROOT_ITER: usize = 100;
/// 根とみなす $\lvert f\rvert$ の上限と、同じ根にまとめる距離（$\max(1, \lvert z\rvert)$ 倍）
const ROOT_TOL: f64 = 1e-10;
const ROOT_MERGE: f64 = 1e-6;

/// ニュートン法の規則（[`newton_rule_of_line`]）
#[derive(Debug, Clone)]
pub struct NewtonRule {
    /// 規則 $z_{k+1} = z_k - a\,f(z_k)/f'(z_k)$ と初項 $z_0 = x + iy$（変数 $(u, v, x, y)$。スライダーは定数に畳んである）。
    /// `name` は関数の名前、`max_iter` は式の $N$
    pub rule: EscapeRule,
    /// $f(u + iv)$（根の判定 $\lvert f\rvert < 10^{-10}$ に使う）。2 変数のニュートン法では $X + iY$
    pub f: Program,
    /// 緩和係数 $a$ を 1 にした規則（ふつうのニュートン法。根を探す・押した点の根を詰めるのに使う。$a = 1$ なら `rule.step` と同じ）
    pub plain: Program,
    /// 緩和係数 $a$（文書 3 の F6 の 1。省略で 1）
    pub relax: C,
}

/// 行 `@newton(f, N, a)` から取り出した式（スライダーは名前のまま。GLSL は [`escape_gpu`] と同じ組み立て）
struct NewtonParts {
    /// 関数の名前（2 変数なら `(X, Y)`）
    name: String,
    step: Expr,
    /// 緩和係数を 1 にした規則
    plain: Expr,
    start: Expr,
    f: Expr,
    max_iter: u32,
    relax: C,
    /// 2 変数のニュートン法（F6 の 2）なら 2 つの関数の名前（$X = 0$・$Y = 0$ の曲線を重ねる）
    pair: Option<[String; 2]>,
    /// 式の形 `newton(z^3 - 1, z)`（文書 21 の RD11）で書いたか（`name` は式の文字）
    written: bool,
}

/// `@newton(1 つ目, …)` の 1 つ目の引数の文字（式の形 `newton(z^3 - 1, z)` の説明に出す。文書 21 の RD11）
fn first_arg_text(source: &str) -> Option<String> {
    let rest = &source[source.find("newton")? + "newton".len()..];
    let rest = rest.trim_start().strip_prefix('(')?;
    let mut depth = 0i32;
    for (k, c) in rest.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => return Some(rest[..k].trim().to_string()),
            _ => {}
        }
    }
    None
}

/// $z$ について微分できない（正則でない）関数。ニュートン法の $f$ には使えない
fn not_holomorphic(f: crate::functions::Func) -> bool {
    use crate::functions::Func::*;
    matches!(f, Abs | Floor | Ceil | Round | Sign | Heaviside | Dirac | Mod | Min | Max | Re | Im | Conj | Arg | Gcd | Lcm | Totient | ModInv | Stirling2 | Stirling1 | IsPrime | Moebius | Mangoldt | DivisorSigma | PrimeOmega
        | PrimeBigOmega | PrimePi | Cantor | LegendreSymbol | JacobiSymbol)
}

/// 行 `@newton(f, N)`（文書 3 の F3）の関数と回数から、規則・初項・$f$ の式を作る（定義は [`crate::expand::install`] したもの）。
/// $f'$ は $f$ の本体を仮引数で微分した式（`diff.rs`）。$z = u + iv$ に置き換える
fn newton_parts(source: &str, params: &Params) -> Result<NewtonParts, String> {
    let usage = "ニュートン法は newton(f, 50) のように、1 変数の関数の名前と最大の回数を書いてください（f(z) = z^3 - 1 は別の行で定義します。\
                 3 つ目に緩和係数 a を書けます: newton(f, 50, 0.5)。2 変数なら newton((X, Y), 50)）";
    let expr = crate::parser::parse_with(source, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Expr::Op { op, args } = expr else { return Err(usage.into()) };
    if op != "newton" {
        return Err(usage.into());
    }
    // 式の形 newton(z^3 - 1, z)（文書 21 の RD11）: 1 つ目が式・2 つ目がその式の変数の名前。f(z) = 式 と newton(f, 50) と同じ
    // （3 つ目に回数、4 つ目に緩和係数を書ける）。1 つ目が名前・名前の組なら今までどおり関数の名前
    let written = match args.as_slice() {
        [body, Expr::Var(v), ..] if args.len() <= 4 && !matches!(body, Expr::Var(_) | Expr::Tuple(_)) && body.uses_var(v) => Some((body.clone(), v.clone())),
        _ => None,
    };
    let fifty = Expr::Num(50.0);
    let (fun, steps, relax_expr) = match (args.as_slice(), &written) {
        ([_, _], Some(_)) => (&args[0], &fifty, None),
        ([_, _, steps], Some(_)) => (&args[0], steps, None),
        ([_, _, steps, a], Some(_)) => (&args[0], steps, Some(a)),
        ([fun, steps], None) => (fun, steps, None),
        ([fun, steps, a], None) => (fun, steps, Some(a)),
        _ => return Err(usage.into()),
    };
    let names: Vec<String> = match (fun, &written) {
        // 式の形の名前は、説明に出す式の文字（「z^(3)-1 = 0」）
        (_, Some(_)) => vec![first_arg_text(source).unwrap_or_else(|| "f".into())],
        (Expr::Var(name), None) => vec![name.clone()],
        (Expr::Tuple(items), None) if items.len() == 2 && items.iter().all(|e| matches!(e, Expr::Var(_))) => {
            items.iter().map(|e| if let Expr::Var(n) = e { n.clone() } else { unreachable!() }).collect()
        }
        _ => return Err(usage.into()),
    };
    let want = names.len();
    for name in names.iter().filter(|_| written.is_none()) {
        match crate::expand::function_arity(name) {
            Some(k) if k == want => {}
            Some(k) if want == 1 => return Err(format!("ニュートン法の {name} は 1 変数の関数にしてください（引数が {k} 個あります）。2 変数なら newton((X, Y), 50) のように 2 つの関数の組を書きます")),
            Some(k) => return Err(format!("2 変数のニュートン法の {name} は 2 変数の関数にしてください（引数が {k} 個あります）")),
            None if want == 1 => return Err(format!("ニュートン法の {name} が関数として定義されていません（{name}(z) = z^3 - 1 のように定義してください）")),
            None => return Err(format!("2 変数のニュートン法の {name} が関数として定義されていません（{name}(x, y) = x^2 + y - 1 のように定義してください）")),
        }
    }
    let max_iter = newton_steps(steps, params)?;
    // 緩和係数 a（F6 の 1。省略で 1。複素数・スライダー可。座標は使えない）
    let (a_expr, relax) = match relax_expr {
        None => (Expr::Num(1.0), C::new(1.0, 0.0)),
        Some(a) => {
            let what = "ニュートン法の緩和係数 a は、数とスライダーだけで書いてください（newton(f, 50, 0.5) のように）";
            let e = crate::expand::expand(a, params)?;
            let p = Program::compile_with(&e, &[], params).map_err(|err| crate::eval::param_error(err, || what.to_string()))?;
            crate::expand::note_params(p.used_params());
            let mut o = [C::new(0.0, 0.0)];
            p.eval_batch(&[], &mut o);
            if !(o[0].re.is_finite() && o[0].im.is_finite()) {
                return Err(what.into());
            }
            if o[0].norm() < 1e-12 {
                return Err("ニュートン法の緩和係数 a は 0 以外にしてください（a = 0 では点が動きません）".into());
            }
            (e, o[0])
        }
    };
    let [u, v, x, y] = ESCAPE_VARS;
    let complex = |re: Expr, im: Expr| Expr::Bin(BinOp::Add, Box::new(re), Box::new(Expr::Bin(BinOp::Mul, Box::new(im), Box::new(Expr::Const(Constant::I)))));
    let var = |n: &str| Expr::Var(n.into());
    // 1 回の進み Δ（ふつうのニュートン法なら z − Δ）から、規則 z − aΔ と、a = 1 の規則 z − Δ を作る
    let relaxed = |z: Expr, delta: Expr| {
        let plain = crate::diff::sub(z.clone(), delta.clone());
        let step = if relax_expr.is_none() { plain.clone() } else { crate::diff::sub(z, crate::diff::mul(a_expr.clone(), delta)) };
        (step, plain)
    };
    if want == 1 {
        let name = &names[0];
        // f(#w) を展開し、#w で微分する
        const W: &str = "#w";
        let fw = match &written {
            // 式の形: 書いた変数を #w に置いてから展開する
            Some((body, v)) => crate::expand::expand(&body.substitute(&|n| (n == v).then(|| var(W))), params)?,
            None => crate::expand::expand(&Expr::Apply { name: name.clone(), primes: 0, args: vec![var(W)] }, params)?,
        };
        let bad = std::cell::Cell::new(None);
        fw.rewrite(&|e| {
            if let Expr::Call(g, _) = e {
                if not_holomorphic(*g) && bad.get().is_none() {
                    bad.set(Some(*g));
                }
            }
            None
        });
        if let Some(g) = bad.get() {
            let shown = g.names().first().copied().unwrap_or("この関数");
            return Err(format!("ニュートン法の {name} に {shown} は使えません（z で微分できる関数（多項式・exp・sin など）で書いてください）"));
        }
        if uses_coords(&fw, params) {
            let shown = if written.is_some() { name.clone() } else { format!("{name}(z)") };
            return Err(format!("ニュートン法の {shown} に座標 x・y は使えません（z とスライダーだけの式にしてください）"));
        }
        if !fw.uses_var(W) {
            return Err(format!("ニュートン法の {name} が変数を使っていません（定数の関数には根がありません）"));
        }
        let dfw = crate::diff::diff(&fw, W)?;
        let (stepw, plainw) = relaxed(var(W), crate::diff::div(fw.clone(), dfw));
        let z = complex(var(u), var(v));
        let put = |e: &Expr| e.rewrite(&|t| matches!(t, Expr::Var(n) if n == W).then(|| z.clone()));
        return Ok(NewtonParts {
            name: name.clone(),
            step: put(&stepw),
            plain: put(&plainw),
            start: complex(var(x), var(y)),
            f: put(&fw),
            max_iter,
            relax,
            pair: None,
            written: written.is_some(),
        });
    }
    // 2 変数のニュートン法（F6 の 2）: x_{n+1} = x_n − a J⁻¹ (X, Y)。J はヤコビ行列（記号の微分）。
    // 平面の点 (x, y) を複素数 u + iv に詰め、進み J⁻¹(X, Y) も Δx + iΔy に詰める（a が複素数なら回す。X + iY が正則なら 1 変数の f/f′ と同じ）
    const A: &str = "#a";
    const B: &str = "#b";
    let mut comps = Vec::with_capacity(2);
    for name in &names {
        let e = crate::expand::expand(&Expr::Apply { name: name.clone(), primes: 0, args: vec![var(A), var(B)] }, params)?;
        if matches!(e, Expr::Tuple(_)) {
            return Err(format!("2 変数のニュートン法の {name}(x, y) の値は 1 つの数にしてください"));
        }
        if uses_coords(&e, params) {
            return Err(format!("2 変数のニュートン法の {name} に座標 x・y は使えません（引数とスライダーだけの式にしてください）"));
        }
        comps.push(e);
    }
    let (fx, fy) = (&comps[0], &comps[1]);
    if !(fx.uses_var(A) || fx.uses_var(B) || fy.uses_var(A) || fy.uses_var(B)) {
        return Err(format!("2 変数のニュートン法の ({}, {}) が変数を使っていません（定数の関数には根がありません）", names[0], names[1]));
    }
    let re = |e: Expr| Expr::Call(crate::functions::Func::Re, vec![e]);
    let d = |e: &Expr, w: &str| crate::diff::diff(e, w).map(re);
    let (xa, xb, ya, yb) = (d(fx, A)?, d(fx, B)?, d(fy, A)?, d(fy, B)?);
    let (fxr, fyr) = (re(fx.clone()), re(fy.clone()));
    use crate::diff::{div, mul, sub};
    let det = sub(mul(xa.clone(), yb.clone()), mul(xb.clone(), ya.clone()));
    let dx = div(sub(mul(yb, fxr.clone()), mul(xb, fyr.clone())), det.clone());
    let dy = div(sub(mul(xa, fyr.clone()), mul(ya, fxr.clone())), det);
    let (stepw, plainw) = relaxed(complex(var(A), var(B)), complex(dx, dy));
    let put = |e: &Expr| {
        e.rewrite(&|t| match t {
            Expr::Var(n) if n == A => Some(var(u)),
            Expr::Var(n) if n == B => Some(var(v)),
            _ => None,
        })
    };
    Ok(NewtonParts {
        name: format!("({}, {})", names[0], names[1]),
        step: put(&stepw),
        plain: put(&plainw),
        start: complex(var(x), var(y)),
        f: put(&complex(fxr, fyr)),
        max_iter,
        relax,
        pair: Some([names[0].clone(), names[1].clone()]),
        written: false,
    })
}

/// ニュートン法の回数 $N$（1〜[`crate::expand::MAX_ESCAPE_ITER`] の整数。スライダーでもよい）
fn newton_steps(e: &Expr, params: &Params) -> Result<u32, String> {
    iter_count(e, params, "ニュートン法の回数")
}

/// 回数 $N$（1〜[`crate::expand::MAX_ESCAPE_ITER`] の整数。スライダーでもよい）。`what` は誤りの文の頭（「ニュートン法の回数」）
fn iter_count(e: &Expr, params: &Params, what: &str) -> Result<u32, String> {
    let p = Program::compile_with(&crate::expand::expand(e, params)?, &[], params)
        .map_err(|err| crate::eval::param_error(err, || format!("{what}は、数とスライダーだけで書いてください")))?;
    crate::expand::note_params(p.used_params());
    let mut o = [C::new(0.0, 0.0)];
    p.eval_batch(&[], &mut o);
    let n = o[0].re;
    if o[0].im.abs() > 1e-12 || !n.is_finite() || (n - n.round()).abs() > 1e-9 {
        return Err(format!("{what}は整数にしてください（スライダーなら、刻みを 1 にしてください）"));
    }
    let max = crate::expand::MAX_ESCAPE_ITER;
    if n.round() < 1.0 {
        return Err(format!("{what}は 1 以上の整数にしてください"));
    }
    if n.round() > max as f64 {
        return Err(format!("{what}は {max} までです（回数を 32 ビットの整数で数えます）"));
    }
    Ok(n.round() as u32)
}

/// 取り出した式を命令列にする
fn newton_compile(parts: &NewtonParts, params: &Params) -> Result<NewtonRule, String> {
    let step = Program::compile_with(&parts.step, &ESCAPE_VARS, params)?;
    let start = Program::compile_with(&parts.start, &ESCAPE_VARS, params)?;
    let f = Program::compile_with(&parts.f, &ESCAPE_VARS, params)?;
    let plain = if parts.relax == C::new(1.0, 0.0) { step.clone() } else { Program::compile_with(&parts.plain, &ESCAPE_VARS, params)? };
    crate::expand::note_params(step.used_params());
    Ok(NewtonRule { rule: EscapeRule { name: parts.name.clone(), step, start, max_iter: parts.max_iter, wide: None, hold: false }, f, plain, relax: parts.relax })
}

/// 行 `@newton(f, N)` から [`NewtonRule`]（定義は [`crate::expand::install`] したもの）
pub fn newton_rule_of_line(source: &str, params: &Params) -> Result<NewtonRule, String> {
    newton_compile(&newton_parts(source, params)?, params)
}

/// 行 `@newton(f, N)` の GPU の GLSL（テスト・道具用。`fStart` は $z_0 = q$、`fStep` は $z - f/f'$）
pub fn newton_gpu_of_line(source: &str, params: &Params, complex: &[String]) -> Result<EscapeGpu, String> {
    let parts = newton_parts(source, params)?;
    newton_gpu(&parts, params, complex)
}

fn newton_gpu(parts: &NewtonParts, params: &Params, complex: &[String]) -> Result<EscapeGpu, String> {
    fractal_gpu(&parts.step, &parts.start, None, params, complex, "ニュートン法の規則 fStep（z − f/f′）と初項 fStart（z₀ = q）（計算エンジンが作った。文書 3 の F3）")
}

/// 値を 1 回ずつ進める下請け: (u, v) を規則で進め、値が有限でなくなった点は元の値のまま
fn newton_advance(step: &Program, u: &mut [f64], v: &mut [f64], x: &[f64], y: &[f64], out: &mut [C]) {
    step.eval_batch(&[&*u, &*v, x, y], out);
    for (i, z) in out.iter().enumerate() {
        if z.re.is_finite() && z.im.is_finite() {
            u[i] = z.re;
            v[i] = z.im;
        }
    }
}

/// 根を先に求める（文書 3 の F3 の 2）: 表示範囲 `rect` $= [x_0, x_1, y_0, y_1]$ の $64 \times 64$ と $[-4, 4]^2$ の $32 \times 32$ の始点から CPU でニュートン法を 100 回まで回し、
/// $\lvert f\rvert < 10^{-10}$ で止まった点（最後の 1 回の変化が $\varepsilon \max(1, \lvert z\rvert)$ 未満）を、距離 $10^{-6} \max(1, \lvert z\rvert)$ でまとめる（まとまりの代表は $\lvert f\rvert$ の最も小さい点）。
/// 16 個を超えたら表示範囲の中心に近い順に 16 個。並びは偏角の順（$(-\pi, \pi]$。同じ偏角なら絶対値の順）で、材質はこの順に色相を等分する。
/// 実部・虚部の $10^{-12} \max(1, \lvert z\rvert)$ 未満は 0 にそろえる（実軸の上の根の偏角が $\pm\pi$ で揺れないように）。
/// 表示範囲によらない始点も使うのは、1 つの根の引き込みの中を拡大したとき、ほかの根が見つからずに根の数（色相の割り当て）が変わらないように
/// （$z^3 - 1$ の $[0.9, 1.1]^2$ の始点だけでは根は 1 つ）
pub fn newton_roots(nr: &NewtonRule, rect: [f64; 4]) -> Vec<C> {
    let [x0, x1, y0, y1] = rect;
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    let (h, fixed) = (ROOT_FIXED_HALF, ROOT_FIXED_GRID);
    for (g, [a0, a1, b0, b1]) in [(ROOT_GRID, rect), (fixed, [-h, h, -h, h])] {
        for j in 0..g {
            for i in 0..g {
                xs.push(a0 + (i as f64 + 0.5) * (a1 - a0) / g as f64);
                ys.push(b0 + (j as f64 + 0.5) * (b1 - b0) / g as f64);
            }
        }
    }
    let n = xs.len();
    let zeros = vec![0.0; n];
    let mut out = vec![C::new(0.0, 0.0); n];
    nr.rule.start.eval_batch(&[&zeros, &zeros, &xs, &ys], &mut out);
    let mut u: Vec<f64> = out.iter().map(|z| z.re).collect();
    let mut v: Vec<f64> = out.iter().map(|z| z.im).collect();
    // 動かなくなった点（1 回の変化が 10⁻¹⁵ |z| 以下）は外して、残りだけ進める
    let mut idx: Vec<usize> = (0..n).collect();
    let (mut fu, mut fv) = (u.clone(), v.clone());
    let (mut ax, mut ay) = (xs.clone(), ys.clone());
    // 最後の 1 回の変化（止まらずに進み続ける点（e^z の z → −∞）を根にしない）
    let mut last = vec![0.0_f64; n];
    for _ in 0..ROOT_ITER {
        let m = idx.len();
        if m == 0 {
            break;
        }
        let (pu, pv) = (u[..m].to_vec(), v[..m].to_vec());
        newton_advance(&nr.plain, &mut u[..m], &mut v[..m], &ax[..m], &ay[..m], &mut out[..m]);
        let mut k = 0;
        for i in 0..m {
            let moved = (u[i] - pu[i]).hypot(v[i] - pv[i]);
            last[idx[i]] = moved;
            if moved <= 1e-15 * (1.0 + u[i].hypot(v[i])) {
                fu[idx[i]] = u[i];
                fv[idx[i]] = v[i];
            } else {
                idx[k] = idx[i];
                u[k] = u[i];
                v[k] = v[i];
                ax[k] = ax[i];
                ay[k] = ay[i];
                k += 1;
            }
        }
        idx.truncate(k);
    }
    for (i, &p) in idx.iter().enumerate() {
        fu[p] = u[i];
        fv[p] = v[i];
    }
    let mut fz = vec![C::new(0.0, 0.0); n];
    nr.f.eval_batch(&[&fu, &fv, &xs, &ys], &mut fz);
    // まとめる: (根, |f|)
    let mut found: Vec<(C, f64)> = Vec::new();
    for i in 0..n {
        let z = C::new(fu[i], fv[i]);
        let r = fz[i].norm();
        if !(r < ROOT_TOL) || !(last[i] < NEWTON_EPS * z.norm().max(1.0)) || !z.re.is_finite() || !z.im.is_finite() {
            continue;
        }
        match found.iter_mut().find(|(c, _)| (c - z).norm() < ROOT_MERGE * c.norm().max(1.0)) {
            Some(c) if r < c.1 => *c = (z, r),
            Some(_) => {}
            None => found.push((z, r)),
        }
    }
    let mut roots: Vec<C> = found
        .into_iter()
        .map(|(z, _)| {
            let s = 1e-12 * z.norm().max(1.0);
            // 0.0 を足して −0 を +0 にそろえる
            C::new(if z.re.abs() < s { 0.0 } else { z.re } + 0.0, if z.im.abs() < s { 0.0 } else { z.im } + 0.0)
        })
        .collect();
    // 緩和係数 a ≠ 1（F6 の 1）: 根は a = 1 の規則で探し、a を入れた規則が引き付ける根だけを残す
    // （単根の乗数は 1 − a なので |1 − a| ≥ 1 の単根は点を引き付けない。m 重根は 1 − a/m）
    if nr.relax != C::new(1.0, 0.0) {
        let keep = attracting(&nr.rule.step, &roots);
        roots = roots.into_iter().zip(keep).filter_map(|(r, k)| k.then_some(r)).collect();
    }
    if roots.len() > MAX_ROOTS {
        let center = C::new((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        roots.sort_by(|a, b| (a - center).norm().total_cmp(&(b - center).norm()));
        roots.truncate(MAX_ROOTS);
    }
    roots.sort_by(|a, b| a.arg().total_cmp(&b.arg()).then(a.norm().total_cmp(&b.norm())));
    roots
}

/// 根を引き付けるかを調べる回数の上限（乗数 0.99 でも、10⁻³ から 10⁻¹⁰ まで約 1,600 回）
const ATTRACT_ITER: usize = 5000;

/// 規則 `step` が根 `roots` のそれぞれに近くの点を引き付けるか（F6 の 1）。根から $\delta = 10^{-3}\max(1, \lvert r\rvert)$ 離れた 4 点を回し、
/// 1 回の変化が $10^{-10}\max(1, \lvert r\rvert)$ 未満まで縮み（根の近くに留まったまま）になった点が 2 つ以上なら引き付ける。
/// 根から $0.1\max(1, \lvert r\rvert)$ より離れた・値が有限でなくなった点は離れたとみなす。$\lvert 1 - a\rvert = 1$（中立）の根は縮まないので引き付けない
fn attracting(step: &Program, roots: &[C]) -> Vec<bool> {
    let dirs = [C::new(1.0, 1.0), C::new(-1.0, 1.0), C::new(-1.0, -1.0), C::new(1.0, -1.0)].map(|d| d / d.norm());
    let n = roots.len() * dirs.len();
    let scale: Vec<f64> = roots.iter().map(|r| r.norm().max(1.0)).collect();
    let mut u = Vec::with_capacity(n);
    let mut v = Vec::with_capacity(n);
    for (r, s) in roots.iter().zip(&scale) {
        for d in &dirs {
            let z = r + d * (1e-3 * s);
            u.push(z.re);
            v.push(z.im);
        }
    }
    // 0: まだ, 1: 縮んだ, 2: 離れた
    let mut state = vec![0_u8; n];
    let zeros = vec![0.0; n];
    let mut out = vec![C::new(0.0, 0.0); n];
    for _ in 0..ATTRACT_ITER {
        if state.iter().all(|&s| s != 0) {
            break;
        }
        step.eval_batch(&[&u, &v, &zeros, &zeros], &mut out);
        for i in 0..n {
            if state[i] != 0 {
                continue;
            }
            let (r, s) = (roots[i / dirs.len()], scale[i / dirs.len()]);
            let z = out[i];
            if !(z.re.is_finite() && z.im.is_finite()) || (z - r).norm() > 0.1 * s {
                state[i] = 2;
                continue;
            }
            if (z - C::new(u[i], v[i])).norm() < 1e-10 * s {
                state[i] = 1;
            }
            u[i] = z.re;
            v[i] = z.im;
        }
    }
    state.chunks(dirs.len()).map(|c| c.iter().filter(|&&s| s == 1).count() >= 2).collect()
}

/// ニュートン法の画素ごとの値（[`newton_values`]）。点 $k$ の値は 3 つの配列の $k$ 番目
#[derive(Debug, Clone, Default)]
pub struct NewtonValues {
    /// 着いた根の番号（[`newton_roots`] の並び）。$N$ 回までに着かなければ $-1$
    pub root: Vec<i32>,
    /// 着いた回数 $k$（$\lvert z_k - r\rvert < \varepsilon$ になった最初の $k$。$0 \le k \le N$）。着かなければ $-1$
    pub count: Vec<i32>,
    /// なめらかにした回数 $\nu = k - \log_2\dfrac{\ln\lvert z_k - r\rvert}{\ln\varepsilon}$（$[\max(k - 1, 0), k]$ に収める。2 次の収束で $\lvert z_k - r\rvert \approx \lvert z_{k-1} - r\rvert^2$ なので、
    /// $\varepsilon$ をまたぐ所で続く）。着かなければ $-1$
    pub nu: Vec<f32>,
}

/// なめらかにした回数（[`NewtonValues::nu`]）。`d2` は根との距離の 2 乗（$10^{-30}$ より小さい値はそこで止める）
fn newton_smooth(k: u32, d2: f64) -> f32 {
    let ratio = 0.5 * d2.max(1e-30).ln() / NEWTON_EPS.ln();
    let lo = if k == 0 { 0.0 } else { f64::from(k) - 1.0 };
    (f64::from(k) - ratio.log2()).clamp(lo, f64::from(k)) as f32
}

/// 点 $(x_k, y_k)$ を始点にしたニュートン法の、着いた根の番号・回数（基準の実装。材質と同じ数え方）。
/// $z_0, \ldots, z_N$ を順に調べ、最も近い根との距離が $\varepsilon$ 未満になった所で止める。値が有限でなくなった点は着かない
pub fn newton_values(rule: &EscapeRule, roots: &[C], xs: &[f64], ys: &[f64], max_iter: u32) -> NewtonValues {
    let n = xs.len();
    let mut res = NewtonValues { root: vec![-1; n], count: vec![-1; n], nu: vec![-1.0; n] };
    let mut b = Batch::start(rule, xs, ys);
    let eps2 = NEWTON_EPS * NEWTON_EPS;
    let mut keep = Vec::with_capacity(n);
    for k in 0..=max_iter {
        keep.clear();
        for i in 0..b.len() {
            // 根と比べるのはレーン 0（2 項の漸化式（F7）では z_n）
            let z = b.z(i);
            let mut best = (-1_i32, f64::INFINITY);
            for (r, root) in roots.iter().enumerate() {
                let d2 = (z.re - root.re).powi(2) + (z.im - root.im).powi(2);
                if d2 < best.1 {
                    best = (r as i32, d2);
                }
            }
            let gone = !(z.re.is_finite() && z.im.is_finite());
            if best.1 < eps2 {
                let p = b.idx[i];
                res.root[p] = best.0;
                res.count[p] = k as i32;
                res.nu[p] = newton_smooth(k, best.1);
                keep.push(false);
            } else {
                keep.push(!gone);
            }
        }
        b.retain(&keep);
        if b.len() == 0 || k == max_iter {
            break;
        }
        b.advance(rule);
    }
    res
}

/// 表示範囲 `rect` を $w \times h$ 画素に分け、画素の中心でニュートン法の値を計算する（GPU に移せない式の予備の画像）。
/// [`EscapeRaster::nu`] は画素ごとに 2 つずつ並べる: 画素 $(i, j)$ の根の番号が `nu[2 (j w + i)]`、$\nu$ が `nu[2 (j w + i) + 1]`（着かなければ両方 $-1$）
pub fn newton_raster(rule: &EscapeRule, roots: &[C], rect: [f64; 4], w: usize, h: usize, max_iter: u32) -> EscapeRaster {
    let [x0, x1, y0, y1] = rect;
    let (dx, dy) = ((x1 - x0) / w as f64, (y1 - y0) / h as f64);
    let mut xs = Vec::with_capacity(w * h);
    let mut ys = Vec::with_capacity(w * h);
    for j in 0..h {
        let y = y0 + (j as f64 + 0.5) * dy;
        for i in 0..w {
            xs.push(x0 + (i as f64 + 0.5) * dx);
            ys.push(y);
        }
    }
    let vals = newton_values(rule, roots, &xs, &ys, max_iter);
    let nu = vals.root.iter().zip(&vals.nu).flat_map(|(&r, &nu)| [r as f32, nu]).collect();
    EscapeRaster { w, h, rect, nu }
}

/// GPU に移せない $f$ の予備の画像（`plot` が使う）。画素の数は [`fallback_size`]（約 12 万）を上限に、計算の時間で決める:
/// 小さな試しの画像で時間を測り、全体が約 1 秒（[`NEWTON_FALLBACK_MS`]）に収まる画素の数で計算し直す（[`timed_fallback`]）
/// （着かない画素は毎回 $N$ 回まで回すので、特殊関数の $f$ では 12 万画素に 10 秒を超えることがある。誤差関数で 12.6 秒だった）
pub fn newton_fallback(rule: &EscapeRule, roots: &[C], rect: [f64; 4], max_iter: u32) -> EscapeRaster {
    timed_fallback(rect, |w, h| newton_raster(rule, roots, rect, w, h, max_iter))
}

/// 予備の画像の画素の数を、計算の時間で決める（[`newton_fallback`]・[`escape_fallback`]）。`make(w, h)` が $w \times h$ 画素の画像を作る。
/// まず縦横 1/16（約 470 画素）で時間を測り、残りの時間（目安 [`NEWTON_FALLBACK_MS`] から試しの時間を引いた分）で作れる画素の数で作り直す
/// （F4 で、試しを縦横 1/4 から 1/16 にした: 誤差関数の規則・$N = 4000$ では、1/4 の試しだけで 2.7 秒かかったため）。
/// 試しの画像の 2 倍に届かないほど遅ければ、試しの画像をそのまま返す
fn timed_fallback(rect: [f64; 4], make: impl Fn(usize, usize) -> EscapeRaster) -> EscapeRaster {
    let (w, h) = fallback_size(rect);
    let (pw, ph) = ((w / 16).max(4), (h / 16).max(4));
    let t0 = crate::timing::now_ms();
    let probe = make(pw, ph);
    let ms = (crate::timing::now_ms() - t0).max(1e-3);
    let probe_px = (pw * ph) as f64;
    let px = (probe_px * (NEWTON_FALLBACK_MS - ms).max(0.0) / ms).min((w * h) as f64);
    if px < 2.0 * probe_px {
        return probe;
    }
    let scale = (px / (w * h) as f64).sqrt();
    let (fw, fh) = (((w as f64 * scale).round() as usize).max(pw), ((h as f64 * scale).round() as usize).max(ph));
    make(fw, fh)
}

/// 予備の画像にかける時間の目安（ミリ秒。[`newton_fallback`]・[`escape_fallback`]。名前は F3 で作ったときのまま）
pub const NEWTON_FALLBACK_MS: f64 = 1000.0;

/// 1 点 $(x, y)$ を始点にしたニュートン法の行き先（押した点の値）: (着いた根, 回数 $k$, $\nu$)。$N$ 回までに根に着かなければ None。
/// 根は先に探した一覧を使わず、この点の列をさらに 100 回まで進めて $\lvert f\rvert < 10^{-10}$ になった値（材質の根の一覧に入る値と同じ）。
/// 緩和係数 $a \ne 1$（F6 の 1）では、$a$ を入れた規則で $N$ 回進めた後の 100 回を $a = 1$ の規則で詰める（1 次の収束では 100 回で $10^{-10}$ に届かないため）。
/// 着いたかどうか・回数は $a$ を入れた規則で数える
pub fn newton_at(nr: &NewtonRule, x: f64, y: f64) -> Option<(C, u32, f64)> {
    let max_iter = nr.rule.max_iter;
    let mut out = [C::new(0.0, 0.0)];
    nr.rule.start.eval_batch(&[&[0.0], &[0.0], &[x], &[y]], &mut out);
    let (mut u, mut v) = ([out[0].re], [out[0].im]);
    let mut moved = f64::INFINITY;
    for k in 0..(max_iter as usize + ROOT_ITER) {
        let (pu, pv) = (u[0], v[0]);
        let step = if k < max_iter as usize { &nr.rule.step } else { &nr.plain };
        newton_advance(step, &mut u, &mut v, &[x], &[y], &mut out);
        moved = (u[0] - pu).hypot(v[0] - pv);
        if moved <= 1e-15 * (1.0 + u[0].hypot(v[0])) && (k + 1 >= max_iter as usize || nr.relax == C::new(1.0, 0.0)) {
            break;
        }
    }
    nr.f.eval_batch(&[&u, &v, &[x], &[y]], &mut out);
    if !(out[0].norm() < ROOT_TOL) || !(moved < NEWTON_EPS * u[0].hypot(v[0]).max(1.0)) {
        return None;
    }
    let s = 1e-12 * u[0].hypot(v[0]).max(1.0);
    let root = C::new(if u[0].abs() < s { 0.0 } else { u[0] } + 0.0, if v[0].abs() < s { 0.0 } else { v[0] } + 0.0);
    let vals = newton_values(&nr.rule, &[root], &[x], &[y], max_iter);
    (vals.root[0] >= 0).then(|| (root, vals.count[0] as u32, f64::from(vals.nu[0])))
}

thread_local! {
    /// 今の `plot` の表示範囲 $[x_0, x_1, y_0, y_1]$（[`set_view_rect`]。ニュートン法の根を探す範囲）
    static VIEW_RECT: std::cell::Cell<[f64; 4]> = const { std::cell::Cell::new([-2.0, 2.0, -2.0, 2.0]) };
}

/// 今の `plot` の表示範囲（`lib.rs` の `plot` が、コンパイルの前に入れる）
pub fn set_view_rect(rect: [f64; 4]) {
    let ok = rect.iter().all(|v| v.is_finite()) && rect[1] > rect[0] && rect[3] > rect[2];
    VIEW_RECT.with(|r| r.set(if ok { rect } else { [-2.0, 2.0, -2.0, 2.0] }));
}

/// 行 `@newton(f, N)`（文書 3 の F3）。2D 表示なら、表示範囲から根を探し、画素ごとの図（[`EscapeScene`] の `roots`）を [`take_scene`] で `plot` に渡し、
/// 根の位置に点を描く（`Plot::Points`）。3D 表示では描かずに説明だけ
pub(crate) fn newton_line(source: &str, params: &Params, space: &crate::equation::Space) -> Result<crate::equation::Plot, String> {
    let parts = newton_parts(source, params)?;
    let nr = newton_compile(&parts, params)?;
    let one = C::new(1.0, 0.0);
    let what = match &parts.pair {
        None if parts.written => format!("{} = 0", parts.name),
        None => format!("{}(z) = 0", parts.name),
        Some([a, b]) => format!("{a} = {b} = 0・2 変数"),
    };
    let relax = if parts.relax == one { String::new() } else { format!("・a = {}", show_complex(parts.relax)) };
    let head = format!("ニュートン法（{what}・{} 回まで{relax}", parts.max_iter);
    if !crate::equation::flat_view() {
        crate::expand::set_kind(format!("{head}）"));
        crate::expand::add_note("ニュートン法の図は 2D 表示で描きます");
        return Ok(crate::equation::Plot::Multi(Vec::new()));
    }
    let roots = newton_roots(&nr, VIEW_RECT.with(|r| r.get()));
    // 緩和係数の一言（F6 の 1）: 単根では g′(r) = 1 − a、m 重根では 1 − a/m
    let rho = (one - parts.relax).norm();
    if parts.relax != one {
        let r = fmt_num(rho);
        if rho < 1.0 {
            crate::expand::add_note(&format!(
                "単根では誤差が 1 回ごとに |1 − a| = {r} 倍になる 1 次の収束です（a = 1 なら 2 次の収束）。回数の段が縞になります。m 重根では |1 − a/m| 倍で、a = m なら 2 次の収束に戻ります"
            ));
        } else {
            crate::expand::add_note(&format!(
                "|1 − a| = {r} ≥ 1 なので、単根は点を引き付けません（m 重根は |1 − a/m| < 1 なら引き付けます）"
            ));
        }
    }
    let attracting_lost = roots.is_empty() && parts.relax != one && !newton_roots(&NewtonRule { relax: one, ..nr.clone() }, VIEW_RECT.with(|r| r.get())).is_empty();
    crate::expand::set_kind(format!("{head}・根 {} 個）", roots.len()));
    if attracting_lost {
        crate::expand::add_note(&format!("根に着く点がありません（|1 − a| = {} ≥ 1）", fmt_num(rho)));
    } else if roots.is_empty() {
        crate::expand::add_note("根が見つかりません（表示範囲の 64 × 64 の点から 100 回まで探しました）");
    }
    let gpu = newton_gpu(&parts, params, &space.complex_params);
    if gpu.is_err() {
        crate::expand::add_note("GPU に移せない関数を使うので、粗い画像で描きます");
    }
    let points: Vec<[f64; 3]> = roots.iter().map(|z| [z.re, z.im, 0.0]).collect();
    let count = roots.len();
    SCENE.with(|s| *s.borrow_mut() = Some(EscapeScene { rule: nr.rule, degree: 0, gpu, roots: Some(roots), julia: false, iterate: None, converge: None, critical: None }));
    let Some([a, b]) = &parts.pair else {
        return Ok(crate::equation::Plot::Points { points, line: false, sequence: None });
    };
    // 2 変数（F6 の 2）: X = 0・Y = 0 の曲線と根（交点）を重ねる（⚙ の切り替え。既定は入）
    if !NEWTON_CURVES.with(|c| c.get()) {
        return Ok(crate::equation::Plot::Multi(Vec::new()));
    }
    let shown = space.shown();
    let mut plots = Vec::with_capacity(3);
    // `X(x, y) = 0` と書くと関数の定義の行になるので、`0 = X(x, y)` の陰関数にする
    for name in [a, b] {
        plots.push(crate::equation::compile_with(&format!("0 = {name}({}, {})", shown[0], shown[1]), params, space)?);
    }
    plots.push(crate::equation::Plot::Points { points, line: false, sequence: None });
    // 曲線の行の説明（陰関数など）は、ニュートン法の行の説明に戻す
    crate::expand::set_kind(format!("{head}・根 {count} 個）"));
    Ok(crate::equation::Plot::Multi(plots))
}

thread_local! {
    /// 2 変数のニュートン法の X = 0・Y = 0 の曲線と根を重ねるか（`lib.rs` の `newton_style`。`plot` の 1 回だけ効く。既定は入）
    static NEWTON_CURVES: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    /// フラクタルの行だけが使う定義の名前（`lib.rs` の `fractal_defs`。`plot` の 1 回だけ効く。文書 3 の F7 の 2）
    static FRACTAL_DEFS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 次の `plot` で描かない定義の名前（フラクタルの行だけが使う定義。`lib.rs` の `plot` が毎回入れる。文書 3 の F7 の 2）
pub fn set_fractal_defs(names: Vec<String>) {
    FRACTAL_DEFS.with(|d| *d.borrow_mut() = names);
}

/// 定義 `name` がフラクタルの行だけで使われているか（[`set_fractal_defs`]）。そうなら定義の行は図を描かない
pub fn fractal_def(name: &str) -> bool {
    FRACTAL_DEFS.with(|d| d.borrow().iter().any(|n| n == name))
}

/// 定義 `name` を、ほかの行が使っているか（[`fractal_def`] の名前と、画面が `~名前` で渡した「ほかの行も使う」名前。文書 21 の D13）。
/// 使われていない、座標を使う漸化式の行だけが、脱出時間の図を自分で描く
pub fn used_by_other_rows(name: &str) -> bool {
    FRACTAL_DEFS.with(|d| d.borrow().iter().any(|n| n == name || n.strip_prefix('~') == Some(name)))
}

/// 次の `plot` で、2 変数のニュートン法の $X = 0$・$Y = 0$ の曲線と根を重ねるか（`lib.rs` の `plot` が毎回入れる）
pub fn set_newton_curves(on: bool) {
    NEWTON_CURVES.with(|c| c.set(on));
}

/// 説明に出す数（有効数字 4 桁ほど。整数ならそのまま）
fn fmt_num(v: f64) -> String {
    if (v - v.round()).abs() < 1e-12 {
        return format!("{}", v.round());
    }
    let s = format!("{v:.4}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// 説明に出す複素数（$0.7 + 0.9i$）
fn show_complex(z: C) -> String {
    if z.im == 0.0 {
        return fmt_num(z.re);
    }
    let im = if (z.im.abs() - 1.0).abs() < 1e-12 { String::new() } else { fmt_num(z.im.abs()) };
    if z.re == 0.0 {
        return format!("{}{im}i", if z.im < 0.0 { "−" } else { "" });
    }
    format!("{} {} {im}i", fmt_num(z.re), if z.im < 0.0 { "−" } else { "+" })
}

// ---- F4: マンデルブロ集合の点 c のジュリア集合（小窓） ----
//
// マンデルブロ集合の形の行（初項が座標を使わず、規則が座標を使う。`z_{n+1} = z_n^2 + x + iy`・`z_0 = 0`）では、
// 規則の座標 $(x, y)$ を 1 点 $c$ に決め、初項を画素の点にすると、ジュリア集合 $J_c$ の図になる（文書 3 の F4）。
// GPU では F2 の GLSL をそのまま使い、材質が `fStep(z, c)`（$q = c$）を呼んで、`fStart` の代わりに $z_0 = q_{画素}$ にする
// （`web/src/lib/fractalMaterial.ts` の `#define F_JULIA`）。ここは基準の実装（`test:gpu` の比べ）と、小窓に使える行かの判定。
// 回数の数え方は F0 と同じ（$z_0$ から調べ、$\lvert z_n\rvert > R$ になった最初の $n$。$0 \le n \le N$）。

/// 座標 $x$・$y$ を使う式か（同じ名前のスライダーは座標ではない）
fn uses_coords(e: &Expr, params: &Params) -> bool {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    vars.iter().any(|v| (v == "x" || v == "y") && !params.contains_key(v.as_str()))
}

/// ジュリア集合の小窓に使える行か: 初項 `start` が座標を使わず、規則 `step` が座標を使う（マンデルブロ集合の形）。
/// 初項が座標を使う行（ジュリア集合そのもの）・座標を使わない規則（どの画素も同じ点）は false
pub fn julia_ready(step: &Expr, start: &Expr, params: &Params) -> bool {
    !uses_coords(start, params) && uses_coords(step, params)
}

/// 行 `@escape(z_0, N)` が小窓に使える形か（テスト用。定義は [`crate::expand::install`] したもの。GPU に移せるかは見ない）
pub fn julia_ready_of_line(source: &str, params: &Params) -> Result<bool, String> {
    let (starts, steps) = escape_args(source)?;
    let parts = crate::expand::rule_parts(&starts, &steps, params, "escape")?;
    Ok(parts.wide.is_none() && julia_ready(&parts.step, &parts.start, params))
}

/// 点 $(x_k, y_k)$ を初項 $z_0 = x_k + i y_k$ にし、規則の座標を $c$ に決めたときの $\nu$（ジュリア集合 $J_c$。脱出しなければ $-1$）。
/// 規則・回数の数え方・$\nu$ は [`escape_values`] と同じ（初項の命令列は使わない）
pub fn julia_values(rule: &EscapeRule, c: C, xs: &[f64], ys: &[f64], max_iter: u32, radius: f64, degree: u32) -> Vec<f32> {
    assert_eq!(xs.len(), ys.len());
    let n = xs.len();
    let mut s = vec![xs.to_vec(), ys.to_vec()];
    if rule.wide.is_some() {
        s.extend([vec![0.0; n], vec![0.0; n]]);
    }
    escape_loop(rule, Batch::new(s, vec![c.re; n], vec![c.im; n]), max_iter, radius, degree)
}

/// 表示範囲 `rect` を $w \times h$ 画素に分け、画素の中心を初項にした $J_c$ の $\nu$（[`escape_raster`] と同じ並び）
#[allow(clippy::too_many_arguments)]
pub fn julia_raster(rule: &EscapeRule, c: C, rect: [f64; 4], w: usize, h: usize, max_iter: u32, radius: f64, degree: u32) -> EscapeRaster {
    let [x0, x1, y0, y1] = rect;
    let (dx, dy) = ((x1 - x0) / w as f64, (y1 - y0) / h as f64);
    let mut xs = Vec::with_capacity(w * h);
    let mut ys = Vec::with_capacity(w * h);
    for j in 0..h {
        let y = y0 + (j as f64 + 0.5) * dy;
        for i in 0..w {
            xs.push(x0 + (i as f64 + 0.5) * dx);
            ys.push(y);
        }
    }
    let nu = julia_values(rule, c, &xs, &ys, max_iter, radius, degree);
    EscapeRaster { w, h, rect, nu }
}

/// GPU に移せない規則の脱出時間の予備の画像（F2。`plot` が使う）。画素の数は [`fallback_size`]（約 12 万）を上限に、
/// [`newton_fallback`] と同じく計算の時間で決める（約 1 秒。脱出しない画素は毎回 $N$ 回まで回るので、$N$ が大きく内側の多い表示範囲で重くなるため。F4 で直した）
pub fn escape_fallback(rule: &EscapeRule, rect: [f64; 4], max_iter: u32, radius: f64, degree: u32) -> EscapeRaster {
    timed_fallback(rect, |w, h| escape_raster(rule, rect, w, h, max_iter, radius, degree))
}

// ---- F5: 反復の写像で点の群を動かす（動きの見せ方） ----
//
// 固定の見せ方（F2・F3）は「どこに着くか」を始めの点の場所に塗る。動きの見せ方は、始めの点そのものを並べて、反復のたびに動かす（文書 3 の F5）。
// 入れ口は一般の「反復の写像」: 1 回の反復 $s \mapsto g(s, q)$ と初項 $s_0 = \mathrm{start}(q)$（$q$ は並べた始めの点）があれば、どの行も同じ材質で動かす。
// 状態 $s$ は複素数の「レーン」の並び（成分は $2 \times$ レーンの数の実数）。F5 の 3 つ（ニュートン法・脱出時間・`@iterate`）はどれも 1 レーン
// （複素数 $z = u + iv$ か、平面の点 $(x, y)$ を $x + iy$ に詰めたもの）。F7 の組の状態（$u_n, v_n$）はレーンを増やして同じ道に乗せる。
// GPU は F2 の `fStart`・`fStep` をそのまま使う（`web/src/lib/iterateMaterial.ts`）。ここは基準の実装と、GLSL に移せない式の軌道（CPU の道）。

/// 反復の写像の状態の形（F5）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IterShape {
    /// 複素数 $z$（ニュートン法・脱出時間・`g(z)`）
    Complex,
    /// 平面の点 $(x, y)$（`g(x, y) = (X, Y)`。$\mathrm{Re}\,X + i\,\mathrm{Re}\,Y$ に詰める）
    Plane,
}

/// 反復の写像（F5）。状態はレーン（複素数）の並びで、レーン $j$ の値の実部・虚部が状態の成分 $2j$・$2j + 1$。描く位置は成分 0・1
#[derive(Debug, Clone)]
pub struct IterMap {
    /// 名前（`g`・ニュートン法の `f`・数列の `z`）
    pub name: String,
    pub shape: IterShape,
    /// レーンごとの 1 回の反復。変数は [成分 0, 成分 1, $x$, $y$, 成分 2, 成分 3]（1 レーンなら [`ESCAPE_VARS`]、2 レーンなら [`STATE4_VARS`] の並び。文書 3 の F7）。
    /// $(x, y)$ は並べた始めの点 $q$（脱出時間の規則の座標と同じ）
    pub step: Vec<Program>,
    /// レーンごとの初項（同じ変数。$q$ だけを使う）
    pub start: Vec<Program>,
    /// 式に書いた最大の回数 $N$（回数 $t$ のスライダーの上限）
    pub max_iter: u32,
    /// 2 項の漸化式の留まり（[`EscapeRule::hold`]）
    pub hold: bool,
}

impl IterMap {
    /// 状態の成分の数
    pub fn dim(&self) -> usize {
        2 * self.step.len()
    }

    /// 脱出時間・ニュートン法・収束の規則を反復の写像にする（2 レーンの状態（文書 3 の F7）なら 2 レーン）
    pub fn from_rule(rule: &EscapeRule, shape: IterShape) -> IterMap {
        let (mut step, mut start) = (vec![rule.step.clone()], vec![rule.start.clone()]);
        if let Some((s, t)) = &rule.wide {
            step.push(s.clone());
            start.push(t.clone());
        }
        IterMap { name: rule.name.clone(), shape, step, start, max_iter: rule.max_iter, hold: rule.hold }
    }
}

/// 行 `@iterate(g, N)` から取り出した式（スライダーは名前のまま。GLSL は [`escape_gpu`] と同じ組み立て）
struct IterParts {
    name: String,
    shape: IterShape,
    step: Expr,
    start: Expr,
    max_iter: u32,
}

const ITERATE_USAGE: &str = "反復の写像は iterate(g, 40) のように、関数の名前と最大の回数を書いてください（g(z) = z^2 - 1 か g(x, y) = (y, -x) を別の行で定義します）";

/// 行 `@iterate(g, N)`（文書 3 の F5）の写像と回数から、1 回の反復と初項の式を作る（定義は [`crate::expand::install`] したもの）。
/// 1 変数の $g(z)$ は $z = u + iv$ に置き換え、2 変数の平面の写像 $g(x, y) = (X, Y)$ は $\mathrm{Re}\,X + i\,\mathrm{Re}\,Y$（$x = u$・$y = v$）に詰める。
/// 初項はどちらも並べた始めの点 $q = x + iy$
fn iterate_parts(source: &str, params: &Params) -> Result<IterParts, String> {
    let expr = crate::parser::parse_with(source, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Expr::Op { op, args } = expr else { return Err(ITERATE_USAGE.into()) };
    let [fun, steps] = args.as_slice() else { return Err(ITERATE_USAGE.into()) };
    if op != "iterate" {
        return Err(ITERATE_USAGE.into());
    }
    let Expr::Var(name) = fun else { return Err(ITERATE_USAGE.into()) };
    let arity = crate::expand::function_arity(name)
        .ok_or_else(|| format!("反復の写像 {name} が関数として定義されていません（{name}(z) = z^2 - 1 か {name}(x, y) = (y, -x) のように定義してください）"))?;
    let max_iter = iter_count(steps, params, "反復の回数")?;
    const A: &str = "#a";
    const B: &str = "#b";
    let [u, v, x, y] = ESCAPE_VARS;
    let complex = |re: Expr, im: Expr| Expr::Bin(BinOp::Add, Box::new(re), Box::new(Expr::Bin(BinOp::Mul, Box::new(im), Box::new(Expr::Const(Constant::I)))));
    let var = |n: &str| Expr::Var(n.into());
    let call = |args: Vec<Expr>| Expr::Apply { name: name.clone(), primes: 0, args };
    let (shape, step) = match arity {
        1 => {
            let g = crate::expand::expand(&call(vec![var(A)]), params)?;
            if matches!(g, Expr::Tuple(_)) {
                return Err(format!("反復の写像 {name}(z) の値は 1 つの数にしてください（平面の写像なら {name}(x, y) = (…, …) と 2 変数で定義します）"));
            }
            let z = complex(var(u), var(v));
            (IterShape::Complex, g.rewrite(&|t| matches!(t, Expr::Var(n) if n == A).then(|| z.clone())))
        }
        2 => {
            let g = crate::expand::expand(&call(vec![var(A), var(B)]), params)?;
            let items = match g {
                Expr::Tuple(items) if items.len() == 2 => items,
                Expr::Tuple(items) => return Err(format!("平面の写像 {name}(x, y) の値は (X, Y) の 2 つの組にしてください（値が {} 個です）", items.len())),
                _ => return Err(format!("平面の写像 {name}(x, y) の値は (X, Y) の 2 つの組にしてください")),
            };
            let put = |e: &Expr| {
                e.rewrite(&|t| match t {
                    Expr::Var(n) if n == A => Some(var(u)),
                    Expr::Var(n) if n == B => Some(var(v)),
                    _ => None,
                })
            };
            let re = |e: Expr| Expr::Call(crate::functions::Func::Re, vec![e]);
            (IterShape::Plane, complex(re(put(&items[0])), re(put(&items[1]))))
        }
        k => return Err(format!("反復の写像 {name} は、1 変数の {name}(z) か、2 変数の平面の写像 {name}(x, y) にしてください（引数が {k} 個あります）")),
    };
    if uses_coords(&step, params) {
        return Err(format!("反復の写像 {name} に座標 x・y は使えません（引数とスライダーだけの式にしてください）"));
    }
    Ok(IterParts { name: name.clone(), shape, step, start: complex(var(x), var(y)), max_iter })
}

/// 取り出した式を命令列にする
fn iterate_compile(parts: &IterParts, params: &Params) -> Result<IterMap, String> {
    let step = Program::compile_with(&parts.step, &ESCAPE_VARS, params)?;
    let start = Program::compile_with(&parts.start, &ESCAPE_VARS, params)?;
    crate::expand::note_params(step.used_params());
    Ok(IterMap { name: parts.name.clone(), shape: parts.shape, step: vec![step], start: vec![start], max_iter: parts.max_iter, hold: false })
}

/// 行 `@iterate(g, N)` から [`IterMap`]（定義は [`crate::expand::install`] したもの）
pub fn iterate_rule_of_line(source: &str, params: &Params) -> Result<IterMap, String> {
    if let Some((rule, _, shape)) = iterate_sequence_parts(source, params)? {
        return Ok(IterMap::from_rule(&rule, shape));
    }
    iterate_compile(&iterate_parts(source, params)?, params)
}

/// 行 `@iterate(g, N)` の GPU の GLSL（テスト・道具用。`fStart` は $z_0 = q$、`fStep` は $g$）。`complex` は複素数のスライダーの名前
pub fn iterate_gpu_of_line(source: &str, params: &Params, complex: &[String]) -> Result<EscapeGpu, String> {
    if let Some((_, parts, _)) = iterate_sequence_parts(source, params)? {
        return parts_gpu(&parts, params, complex, ITERATE_SEQUENCE_TITLE);
    }
    let parts = iterate_parts(source, params)?;
    iterate_gpu(&parts, params, complex)
}

fn iterate_gpu(parts: &IterParts, params: &Params, complex: &[String]) -> Result<EscapeGpu, String> {
    fractal_gpu(&parts.step, &parts.start, None, params, complex, "反復の写像の 1 回 fStep と初項 fStart（z₀ = q）（計算エンジンが作った。文書 3 の F5）")
}

/// 行 `@iterate(g, N)`（文書 3 の F5）。固定の見せ方は無く、2D 表示なら点の群を動かす図（[`EscapeScene`] の `iterate`）を [`take_scene`] で `plot` に渡す。
/// 3D 表示では描かずに説明だけ
pub(crate) fn iterate_line(source: &str, params: &Params, space: &crate::equation::Space) -> Result<crate::equation::Plot, String> {
    if let Some(plot) = iterate_sequence_line(source, params, space)? {
        return Ok(plot);
    }
    let parts = iterate_parts(source, params)?;
    let map = iterate_compile(&parts, params)?;
    let what = match parts.shape {
        IterShape::Complex => format!("{}(z)", parts.name),
        IterShape::Plane => format!("平面の写像 {}(x, y)", parts.name),
    };
    crate::expand::set_kind(format!("反復の写像（{what}・{} 回まで）", parts.max_iter));
    if !crate::equation::flat_view() {
        crate::expand::add_note("反復の写像の点の動きは 2D 表示で描きます");
        return Ok(crate::equation::Plot::Multi(Vec::new()));
    }
    let gpu = iterate_gpu(&parts, params, &space.complex_params);
    if gpu.is_err() {
        crate::expand::add_note("GPU に移せない関数を使うので、点の軌道を CPU で前もって計算します");
    }
    let rule = EscapeRule { name: map.name, step: map.step.into_iter().next().expect("1 レーン"), start: map.start.into_iter().next().expect("1 レーン"), max_iter: map.max_iter, wide: None, hold: false };
    SCENE.with(|s| *s.borrow_mut() = Some(EscapeScene { rule, degree: 0, gpu, roots: None, julia: false, iterate: Some(parts.shape), converge: None, critical: None }));
    Ok(crate::equation::Plot::Multi(Vec::new()))
}

/// 行 `@iterate(z_0, N)`・`@iterate(u_0, v_0, N)`（文書 3 の F7。初項で書いた漸化式・組の状態）。最初の引数が関数の名前なら None（[`iterate_parts`] の形）。
/// 規則は脱出時間と同じ取り出し方（[`crate::expand::rule_parts`]）で、点の群を動かす図にする（描く位置はレーン 0。組なら $(u_n, v_n)$）
fn iterate_sequence_line(source: &str, params: &Params, space: &crate::equation::Space) -> Result<Option<crate::equation::Plot>, String> {
    let Some((rule, parts, shape)) = iterate_sequence_parts(source, params)? else { return Ok(None) };
    crate::expand::set_kind(format!("反復の写像（{}・{} 回まで）", form_label(&parts), rule.max_iter));
    if !crate::equation::flat_view() {
        crate::expand::add_note("反復の写像の点の動きは 2D 表示で描きます");
        return Ok(Some(crate::equation::Plot::Multi(Vec::new())));
    }
    let gpu = parts_gpu(&parts, params, &space.complex_params, ITERATE_SEQUENCE_TITLE);
    if gpu.is_err() {
        crate::expand::add_note("GPU に移せない関数を使うので、点の軌道を CPU で前もって計算します");
    }
    SCENE.with(|s| *s.borrow_mut() = Some(EscapeScene { rule, degree: 0, gpu, roots: None, julia: false, iterate: Some(shape), converge: None, critical: None }));
    Ok(Some(crate::equation::Plot::Multi(Vec::new())))
}

const ITERATE_SEQUENCE_TITLE: &str = "反復の漸化式の 1 回 fStep と初項 fStart（計算エンジンが作った。文書 3 の F7）";

/// 行 `@iterate(z_0, N)`・`@iterate(u_0, v_0, N)` の規則・取り出した式・点の並べ方（組なら平面）。最初の引数が初項でなければ None
fn iterate_sequence_parts(source: &str, params: &Params) -> Result<Option<(EscapeRule, crate::expand::EscapeParts, IterShape)>, String> {
    let Ok(Expr::Op { op, args }) = crate::parser::parse_with(source, &crate::expand::names()) else { return Ok(None) };
    let Some((steps, starts)) = args.split_last() else { return Ok(None) };
    let term = |e: &Expr| match e {
        Expr::Index { .. } => true,
        Expr::Var(n) => crate::expand::function_arity(n).is_none() && n.char_indices().nth(1).is_some_and(|(i, _)| n[i..].bytes().all(|b| b.is_ascii_digit())),
        _ => false,
    };
    if op != "iterate" || starts.is_empty() || !starts.iter().all(term) {
        return Ok(None);
    }
    let (rule, parts) = tuple_rule_parts(starts, steps, params, "iterate")?;
    let shape = if matches!(parts.form, StateForm::Pair | StateForm::Tuple(_)) { IterShape::Plane } else { IterShape::Complex };
    Ok(Some((rule, parts, shape)))
}

/// 点の群を $s_0, s_1, \ldots, s_{\mathrm{steps}}$ と進め、回ごとに `visit(k, 成分の列)` を呼ぶ（成分 $c$ の点 $i$ は `cols[c][i]`）。
/// どれかの成分が有限でなくなった点は、その回から後は全部の成分が NaN（以後描かない。文書 3 の F5 の決めたこと 4。
/// 定数の写像のように NaN から有限の値に戻る式でも、戻さない）
fn iterate_states(map: &IterMap, xs: &[f64], ys: &[f64], steps: u32, mut visit: impl FnMut(u32, &[Vec<f64>])) {
    assert_eq!(xs.len(), ys.len());
    let n = xs.len();
    let dim = map.dim();
    let mut cols = vec![vec![0.0; n]; dim];
    let mut next = vec![vec![0.0; n]; dim];
    let mut gone = vec![false; n];
    let mut out = vec![C::new(0.0, 0.0); n];
    let run = |progs: &[Program], cols: &[Vec<f64>], next: &mut [Vec<f64>], out: &mut [C]| {
        // 変数の並びは [成分 0, 成分 1, x, y, 成分 2, 成分 3]（STATE4_VARS）
        let mut ins: Vec<&[f64]> = vec![&cols[0], &cols[1], xs, ys];
        ins.extend(cols[2..].iter().map(Vec::as_slice));
        for (j, p) in progs.iter().enumerate() {
            p.eval_batch(&ins, out);
            for (i, z) in out.iter().enumerate() {
                next[2 * j][i] = z.re;
                next[2 * j + 1][i] = z.im;
            }
        }
    };
    let settle = |cols: &mut [Vec<f64>], gone: &mut [bool]| {
        for i in 0..n {
            if !gone[i] && cols.iter().any(|c| !c[i].is_finite()) {
                gone[i] = true;
            }
            if gone[i] {
                for c in cols.iter_mut() {
                    c[i] = f64::NAN;
                }
            }
        }
    };
    run(&map.start, &cols, &mut next, &mut out);
    std::mem::swap(&mut cols, &mut next);
    settle(&mut cols, &mut gone);
    visit(0, &cols);
    for k in 1..=steps {
        run(&map.step, &cols, &mut next, &mut out);
        // 2 項の漸化式の留まり（F7。EscapeRule::hold）: 前の 2 項が同じ点で値が出なければ、その点のまま
        if map.hold && dim == 4 {
            for i in 0..n {
                if held(&[cols[0][i], cols[1][i], cols[2][i], cols[3][i]], &[next[0][i], next[1][i], next[2][i], next[3][i]]) {
                    for c in 0..4 {
                        next[c][i] = cols[c][i];
                    }
                }
            }
        }
        std::mem::swap(&mut cols, &mut next);
        settle(&mut cols, &mut gone);
        visit(k, &cols);
    }
}

/// 1 点 $q = (x, y)$ を始めの点にした軌道（基準の実装）。`path[k]` は $s_k$ の成分（$0 \le k \le \mathrm{steps}$）。
/// 有限でなくなった後は全部 NaN
pub fn iterate_path(map: &IterMap, x: f64, y: f64, steps: u32) -> Vec<Vec<f64>> {
    let mut path = Vec::with_capacity(steps as usize + 1);
    iterate_states(map, &[x], &[y], steps, |_, cols| path.push(cols.iter().map(|c| c[0]).collect()));
    path
}

/// 長方形 `rect` $= [x_0, x_1, y_0, y_1]$ に横 $n_x$・縦 $n_y$ の始めの点を並べる。点 $i = j\,n_x + c$ は
/// $\left(x_0 + \frac{c + 0.5}{n_x}(x_1 - x_0),\ y_0 + \frac{j + 0.5}{n_y}(y_1 - y_0)\right)$（$j = 0$ が下端の行。GPU の材質と同じ並び）
pub fn iterate_grid(rect: [f64; 4], nx: usize, ny: usize) -> (Vec<f64>, Vec<f64>) {
    let [x0, x1, y0, y1] = rect;
    let mut xs = Vec::with_capacity(nx * ny);
    let mut ys = Vec::with_capacity(nx * ny);
    for j in 0..ny {
        let y = y0 + (j as f64 + 0.5) / ny as f64 * (y1 - y0);
        for c in 0..nx {
            xs.push(x0 + (c as f64 + 0.5) / nx as f64 * (x1 - x0));
            ys.push(y);
        }
    }
    (xs, ys)
}

/// 始めの点の範囲の既定（文書 3 の F5 の決めたこと 3）: 表示範囲 `view` $= [x_0, x_1, y_0, y_1]$ に入る最大の正方形（中心は同じ）
pub fn default_iterate_box(view: [f64; 4]) -> [f64; 4] {
    let [x0, x1, y0, y1] = view;
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let h = ((x1 - x0).abs().min((y1 - y0).abs())) / 2.0;
    [cx - h, cx + h, cy - h, cy + h]
}

/// 横・縦の数の既定（1 辺 256。約 6.5 万点）
pub const ITERATE_DEFAULT_GRID: usize = 256;

/// 点の群の軌道（CPU の道。GLSL に移せない式）: 描く位置（状態の成分 0・1）を f32 で、回 $k$ の点 $i$ が `[2 (k n + i)]`・`[2 (k n + i) + 1]`
/// （$n$ は点の数、$0 \le k \le \mathrm{steps}$）。有限でなくなった点は NaN。点の数は減らさない（決めたこと 3）ので、
/// 入れる場所が取れないときは誤り（画面は前の数に戻して理由を出す）
pub fn iterate_positions(map: &IterMap, xs: &[f64], ys: &[f64], steps: u32) -> Result<Vec<f32>, String> {
    let n = xs.len();
    let total = n.checked_mul(steps as usize + 1).and_then(|v| v.checked_mul(2));
    let mut out: Vec<f32> = Vec::new();
    let room = total.map(|t| out.try_reserve_exact(t).is_ok()).unwrap_or(false);
    if !room {
        let mb = (n as f64) * (f64::from(steps) + 1.0) * 8.0 / 1e6;
        return Err(format!("点の軌道を入れる場所が取れません（{n} 点 × {} 回 = {mb:.0} MB）。点の数を減らしてください", u64::from(steps) + 1));
    }
    iterate_states(map, xs, ys, steps, |_, cols| {
        for i in 0..n {
            out.push(cols[0][i] as f32);
            out.push(cols[1][i] as f32);
        }
    });
    Ok(out)
}

/// 次の `plot` の動きの見せ方（`lib.rs` の `iterate_style`）: 動きにするか・始めの点の範囲（None なら表示範囲の正方形）・横と縦の数
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionStyle {
    pub motion: bool,
    pub rect: Option<[f64; 4]>,
    pub nx: usize,
    pub ny: usize,
}

impl Default for MotionStyle {
    fn default() -> Self {
        MotionStyle { motion: false, rect: None, nx: ITERATE_DEFAULT_GRID, ny: ITERATE_DEFAULT_GRID }
    }
}

/// CPU の道の点の群の軌道（[`motion_path`]）
#[derive(Debug, Clone)]
pub struct MotionPath {
    /// 始めの点の範囲 $[x_0, x_1, y_0, y_1]$ と横・縦の数
    pub rect: [f64; 4],
    pub nx: usize,
    pub ny: usize,
    /// 回数 $N$（軌道は $s_0, \ldots, s_N$ の $N + 1$ 回分）
    pub steps: u32,
    /// [`iterate_positions`] の並び。ニュートン法の図なら、その後ろに点ごとの行き着く根の番号（着かなければ $-1$）を $n$ 個
    pub data: Vec<f32>,
    /// 根の番号が後ろに付いているか
    pub roots: bool,
}

/// GLSL に移せない式の、点の群の軌道を前もって計算する（`plot` が使う）。`roots` はニュートン法の図の根（行き着く根の色。F3 の [`newton_values`] と同じ数え方）
pub fn motion_path(rule: &EscapeRule, shape: IterShape, roots: Option<&[C]>, style: &MotionStyle, view: [f64; 4]) -> Result<MotionPath, String> {
    let rect = style.rect.unwrap_or_else(|| default_iterate_box(view));
    let (nx, ny) = (style.nx.max(1), style.ny.max(1));
    let (xs, ys) = iterate_grid(rect, nx, ny);
    let map = IterMap::from_rule(rule, shape);
    let mut data = iterate_positions(&map, &xs, &ys, rule.max_iter)?;
    if let Some(roots) = roots {
        let v = newton_values(rule, roots, &xs, &ys, rule.max_iter);
        if data.try_reserve_exact(v.root.len()).is_err() {
            return Err("点の行き着く根を入れる場所が取れません。点の数を減らしてください".into());
        }
        data.extend(v.root.iter().map(|&r| r as f32));
    }
    Ok(MotionPath { rect, nx, ny, steps: rule.max_iter, data, roots: roots.is_some() })
}

// ---- F6: 収束で塗る一般の反復 `@converge(z_0, N)` ----
//
// 漸化式の行（`z_{n+1} = …`。脱出時間と同じ取り出し方）を回し、点がどの収束先に着いたかで塗る（文書 3 の F6 の 3）。塗り方は F3 のニュートン法と同じ:
// 収束先（吸引的な点・周期軌道の点）のどれかとの距離が $\varepsilon$ 未満になった最初の回数 $k$ で止め、軌道ごとの色相と、$k$ で明るさ。
// 収束先は根の代わりに、表示範囲の格子の点を 500 回回した最後の点から周期（64 まで）を調べて集める（[`converge_targets`]）。
// GPU は F3 の材質（`fNewton`）をそのまま使い、収束先の点を `uRoots`、軌道の番号から作った色相を `uRootHue` で渡す。
// 規則が座標を使う形（Nova のマンデルブロ集合の形 $z - \frac{f}{f'} + c$・$c = x + iy$）は収束先が点ごとに違うので、
// $\lvert z_{n+1} - z_n\rvert < \varepsilon$ になった回数で塗る（「点ごと」の形。`uSelf`。周期軌道は見ない。収束の回数だけの塗り分けは F8 の 6）。

/// 収束で塗る行（[`converge_rule_of_line`]）
#[derive(Debug, Clone)]
pub struct ConvergeRule {
    /// 規則と初項（変数 $(u, v, x, y)$。スライダーは定数に畳んである）
    pub rule: EscapeRule,
    /// 規則が座標を使う（収束先が点ごとに違う）か。そのときは $\lvert z_{n+1} - z_n\rvert < \varepsilon$ で着いたとみなす
    pub own: bool,
}

/// 収束の図の、収束先の情報（[`EscapeScene::converge`]）
#[derive(Debug, Clone, PartialEq)]
pub struct ConvergeInfo {
    /// 収束先の点（[`EscapeScene::roots`]）ごとの軌道の番号（0 から）
    pub group: Vec<u32>,
    /// 軌道ごとの周期
    pub periods: Vec<u32>,
    /// 規則が座標を使う（点ごとの収束）か
    pub own: bool,
}

/// 集めた収束先（[`converge_targets`]）。点 $k$ は軌道 `group[k]` の点で、同じ軌道の点は続けて並ぶ（偏角の最も小さい点から軌道の順）
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Attractors {
    pub points: Vec<C>,
    pub group: Vec<u32>,
    /// 軌道ごとの周期（軌道は周期の順、同じ周期なら先頭の点の偏角の順）
    pub periods: Vec<u32>,
}

/// 収束先を探すときに回す回数と、周期を調べる長さ・同じ点とみなす距離（$\max(1, \lvert z\rvert)$ 倍）
const SETTLE_ITER: usize = 500;
pub const MAX_PERIOD: usize = 64;
const CYCLE_TOL: f64 = 1e-8;

const CONVERGE_USAGE: &str = "収束の図は converge(z_0, 50) のように、初項と最大の回数を書いてください（漸化式 z_{n+1} = … は別の行で定義します。組の状態なら converge(u_0, v_0, 50)）";

/// 行 `@converge(z_0, N)`・`@converge(u_0, v_0, N)`（組の状態。文書 3 の F7）の初項の並びと回数の引数
fn converge_args(source: &str) -> Result<(Vec<Expr>, Expr), String> {
    let expr = crate::parser::parse_with(source, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Expr::Op { op, args } = expr else { return Err(CONVERGE_USAGE.into()) };
    let Some((steps, starts)) = args.split_last() else { return Err(CONVERGE_USAGE.into()) };
    if op != "converge" || starts.is_empty() {
        return Err(CONVERGE_USAGE.into());
    }
    Ok((starts.to_vec(), steps.clone()))
}

fn converge_parts(source: &str, params: &Params) -> Result<(ConvergeRule, crate::expand::EscapeParts), String> {
    let (starts, steps) = converge_args(source)?;
    let (rule, parts) = tuple_rule_parts(&starts, &steps, params, "converge")?;
    let own = uses_coords(&parts.step, params) || parts.wide.as_ref().is_some_and(|(s, _)| uses_coords(s, params));
    Ok((ConvergeRule { rule, own }, parts))
}

/// 行 `@converge(z_0, N)` から [`ConvergeRule`]（定義は [`crate::expand::install`] したもの）
pub fn converge_rule_of_line(source: &str, params: &Params) -> Result<ConvergeRule, String> {
    converge_parts(source, params).map(|(r, _)| r)
}

/// 行 `@converge(z_0, N)` の GPU の GLSL（テスト・道具用。`fStart`・`fStep` は脱出時間と同じ組み立て）
pub fn converge_gpu_of_line(source: &str, params: &Params, complex: &[String]) -> Result<EscapeGpu, String> {
    let (starts, steps) = converge_args(source)?;
    let parts = crate::expand::rule_parts(&starts, &steps, params, "converge")?;
    converge_gpu(&parts, params, complex)
}

fn converge_gpu(parts: &crate::expand::EscapeParts, params: &Params, complex: &[String]) -> Result<EscapeGpu, String> {
    parts_gpu(parts, params, complex, "収束で塗る漸化式の規則 fStep と初項 fStart（計算エンジンが作った。文書 3 の F6）")
}

/// 実部・虚部の $10^{-12}\max(1, \lvert z\rvert)$ 未満を 0 にそろえる（−0 も +0 に。根と同じ）
fn snap(z: C) -> C {
    let s = 1e-12 * z.norm().max(1.0);
    C::new(if z.re.abs() < s { 0.0 } else { z.re } + 0.0, if z.im.abs() < s { 0.0 } else { z.im } + 0.0)
}

/// 偏角の順（同じ偏角なら絶対値の順）
fn arg_order(a: &C, b: &C) -> std::cmp::Ordering {
    a.arg().total_cmp(&b.arg()).then(a.norm().total_cmp(&b.norm()))
}

/// 最後の点の列 `hist[j]`（$z_{K + j}$、$0 \le j \le 64$）から、いちばん短い周期 $p$ の軌道の点（偏角の最も小さい点から軌道の順）。周期が見つからなければ None
fn cycle_of(hist: &[C]) -> Option<Vec<C>> {
    let z0 = hist[0];
    if !(z0.re.is_finite() && z0.im.is_finite()) {
        return None;
    }
    let tol = CYCLE_TOL * z0.norm().max(1.0);
    let p = (1..hist.len()).find(|&p| (hist[p] - z0).norm() < tol)?;
    let cyc = &hist[..p];
    if cyc.iter().any(|z| !(z.re.is_finite() && z.im.is_finite())) {
        return None;
    }
    let first = (0..p).min_by(|&a, &b| arg_order(&snap(cyc[a]), &snap(cyc[b]))).unwrap_or(0);
    Some((0..p).map(|j| snap(cyc[(first + j) % p])).collect())
}

/// 収束先を集める（F6 の 3）: 表示範囲 `rect` の $64 \times 64$ と $[-4, 4]^2$ の $32 \times 32$ の点 $q$ から（初項 $z_0 = \mathrm{start}(q)$）、
/// 規則を 500 回回し、続く 64 回の点で最後の点の周期 $p$（$\lvert z_{K+p} - z_K\rvert < 10^{-8}\max(1, \lvert z_K\rvert)$ となる最小の $p$）を調べる。
/// 同じ周期で点が $10^{-6}\max(1, \lvert z\rvert)$ 以内の軌道はまとめ、多くの点が着いた軌道から、点の数の合計が 16 個（材質の配列の長さ）に収まるだけ選ぶ。
/// 規則が座標を使う形（点ごとの収束）では使わない
pub fn converge_targets(rule: &EscapeRule, rect: [f64; 4]) -> Attractors {
    let (h, fixed) = (ROOT_FIXED_HALF, ROOT_FIXED_GRID);
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    for (g, [a0, a1, b0, b1]) in [(ROOT_GRID, rect), (fixed, [-h, h, -h, h])] {
        for j in 0..g {
            for i in 0..g {
                xs.push(a0 + (i as f64 + 0.5) * (a1 - a0) / g as f64);
                ys.push(b0 + (j as f64 + 0.5) * (b1 - b0) / g as f64);
            }
        }
    }
    let n = xs.len();
    let mut b = Batch::start(rule, &xs, &ys);
    // まだ動いている点（止まった点（1 回の変化が 10⁻¹⁴ |z| 以下）と、値が有限でなくなった点は外す）。
    // 比べるのはレーン 0（2 項の漸化式（F7）の z_n。割線法は止まった次の回に 0/0 になるので、止まった所で外す）
    let mut last: Vec<C> = vec![C::new(f64::NAN, f64::NAN); n];
    let mut still = vec![false; n];
    let mut keep = Vec::with_capacity(n);
    for _ in 0..SETTLE_ITER {
        if b.len() == 0 {
            break;
        }
        let before: Vec<C> = (0..b.len()).map(|i| b.z(i)).collect();
        b.advance(rule);
        keep.clear();
        for (i, old) in before.iter().enumerate() {
            let z = b.z(i);
            let p = b.idx[i];
            if !(z.re.is_finite() && z.im.is_finite()) {
                keep.push(false);
            } else if (z.re - old.re).hypot(z.im - old.im) <= 1e-14 * (1.0 + z.norm()) {
                last[p] = z;
                still[p] = true;
                keep.push(false);
            } else {
                keep.push(true);
            }
        }
        b.retain(&keep);
    }
    // 動いている点は、続く 64 回の点を取って周期を調べる
    let m = b.len();
    let mut hist = vec![vec![C::new(0.0, 0.0); MAX_PERIOD + 1]; m];
    for (i, row) in hist.iter_mut().enumerate() {
        row[0] = b.z(i);
    }
    for j in 1..=MAX_PERIOD {
        if m == 0 {
            break;
        }
        b.advance(rule);
        for (i, row) in hist.iter_mut().enumerate() {
            row[j] = b.z(i);
        }
    }
    // (軌道, 着いた点の数)
    let mut found: Vec<(Vec<C>, usize)> = Vec::new();
    let mut add = |cyc: Vec<C>| {
        let close = |a: &C, b: &C| (a - b).norm() < ROOT_MERGE * a.norm().max(1.0);
        match found.iter_mut().find(|(c, _)| c.len() == cyc.len() && c.iter().any(|w| close(w, &cyc[0]))) {
            Some(f) => f.1 += 1,
            None => found.push((cyc, 1)),
        }
    };
    for p in 0..n {
        if still[p] {
            add(vec![snap(last[p])]);
        }
    }
    for row in &hist {
        if let Some(c) = cycle_of(row) {
            add(c);
        }
    }
    found.sort_by(|a, b| b.1.cmp(&a.1));
    let mut chosen: Vec<Vec<C>> = Vec::new();
    let mut total = 0;
    for (c, _) in found {
        if total + c.len() <= MAX_ROOTS {
            total += c.len();
            chosen.push(c);
        }
    }
    chosen.sort_by(|a, b| a.len().cmp(&b.len()).then(arg_order(&a[0], &b[0])));
    let mut at = Attractors::default();
    for (g, c) in chosen.iter().enumerate() {
        at.periods.push(c.len() as u32);
        for z in c {
            at.points.push(*z);
            at.group.push(g as u32);
        }
    }
    at
}

/// 点 $(x_k, y_k)$ の、収束先に着いた番号・回数（基準の実装。材質と同じ数え方）。`own` でなければ [`newton_values`] と同じ
/// （収束先 `targets` のどれかとの距離が $\varepsilon$ 未満になった最初の $k$。番号は点の番号で、色は画面が軌道の番号から付ける）。
/// `own`（規則が座標を使う形）なら $\lvert z_{k+1} - z_k\rvert < \varepsilon$ になった最初の $k$（$0 \le k < N$）で、番号は 0。
/// $\nu$ は $\lvert z_{k+1} - z_k\rvert$ で [`NewtonValues::nu`] と同じ式
pub fn converge_values(rule: &EscapeRule, targets: &[C], own: bool, xs: &[f64], ys: &[f64], max_iter: u32) -> NewtonValues {
    if !own {
        return newton_values(rule, targets, xs, ys, max_iter);
    }
    let n = xs.len();
    let mut res = NewtonValues { root: vec![-1; n], count: vec![-1; n], nu: vec![-1.0; n] };
    let mut b = Batch::start(rule, xs, ys);
    let eps2 = NEWTON_EPS * NEWTON_EPS;
    let mut keep = Vec::with_capacity(n);
    for k in 0..max_iter {
        // 値が有限でなくなった点は着かない
        keep.clear();
        keep.extend((0..b.len()).map(|i| {
            let z = b.z(i);
            z.re.is_finite() && z.im.is_finite()
        }));
        b.retain(&keep);
        if b.len() == 0 {
            break;
        }
        let before: Vec<C> = (0..b.len()).map(|i| b.z(i)).collect();
        b.advance(rule);
        keep.clear();
        for (i, old) in before.iter().enumerate() {
            let z = b.z(i);
            let d2 = (z.re - old.re).powi(2) + (z.im - old.im).powi(2);
            if d2 < eps2 {
                let p = b.idx[i];
                res.root[p] = 0;
                res.count[p] = k as i32;
                res.nu[p] = newton_smooth(k, d2);
                keep.push(false);
            } else {
                keep.push(true);
            }
        }
        b.retain(&keep);
    }
    res
}

/// 表示範囲 `rect` を $w \times h$ 画素に分け、画素の中心で [`converge_values`] を計算する（予備の画像。並びは [`newton_raster`] と同じ [番号, ν]）
#[allow(clippy::too_many_arguments)]
pub fn converge_raster(rule: &EscapeRule, targets: &[C], own: bool, rect: [f64; 4], w: usize, h: usize, max_iter: u32) -> EscapeRaster {
    let [x0, x1, y0, y1] = rect;
    let (dx, dy) = ((x1 - x0) / w as f64, (y1 - y0) / h as f64);
    let mut xs = Vec::with_capacity(w * h);
    let mut ys = Vec::with_capacity(w * h);
    for j in 0..h {
        let y = y0 + (j as f64 + 0.5) * dy;
        for i in 0..w {
            xs.push(x0 + (i as f64 + 0.5) * dx);
            ys.push(y);
        }
    }
    let vals = converge_values(rule, targets, own, &xs, &ys, max_iter);
    let nu = vals.root.iter().zip(&vals.nu).flat_map(|(&r, &nu)| [r as f32, nu]).collect();
    EscapeRaster { w, h, rect, nu }
}

/// GPU に移せない規則の予備の画像（[`newton_fallback`] と同じく、計算の時間で画素の数を決める）
pub fn converge_fallback(rule: &EscapeRule, targets: &[C], own: bool, rect: [f64; 4], max_iter: u32) -> EscapeRaster {
    timed_fallback(rect, |w, h| converge_raster(rule, targets, own, rect, w, h, max_iter))
}

/// 1 点の行き先（押した点の値。[`converge_at`]）
#[derive(Debug, Clone, PartialEq)]
pub struct ConvergeAt {
    /// 着いた軌道の点（偏角の最も小さい点。点ごとの収束なら最後の点）と周期
    pub point: C,
    pub period: u32,
    /// 着いた回数 $k$ と $\nu$
    pub count: u32,
    pub nu: f64,
}

/// 1 点 $(x, y)$ の行き先（押した点の値）。収束先は先に集めた一覧を使わず、この点の列を $N + 500$ 回進めた後の 64 回で周期を調べた軌道
/// （画面のスレッドは表示範囲を知らないため。軌道の一覧に入る値と同じ作り方）。$N$ 回までに着かなければ None
pub fn converge_at(cr: &ConvergeRule, x: f64, y: f64) -> Option<ConvergeAt> {
    let rule = &cr.rule;
    let n = rule.max_iter;
    if cr.own {
        let v = converge_values(rule, &[], true, &[x], &[y], n);
        if v.root[0] < 0 {
            return None;
        }
        // 着いた点 z_{k+1}
        let path = iterate_path(&IterMap::from_rule(rule, IterShape::Complex), x, y, v.count[0] as u32 + 1);
        let last = path.last()?;
        return Some(ConvergeAt { point: snap(C::new(last[0], last[1])), period: 1, count: v.count[0] as u32, nu: f64::from(v.nu[0]) });
    }
    let mut b = Batch::start(rule, &[x], &[y]);
    let mut hist = vec![C::new(0.0, 0.0); MAX_PERIOD + 1];
    let settle = n as usize + SETTLE_ITER;
    let mut stopped = None;
    for k in 0..settle + MAX_PERIOD + 1 {
        if k >= settle {
            hist[k - settle] = b.z(0);
        }
        if k == settle + MAX_PERIOD {
            break;
        }
        let old = b.z(0);
        b.advance(rule);
        let z = b.z(0);
        if !(z.re.is_finite() && z.im.is_finite()) {
            return None;
        }
        // 止まった点（1 回の変化が 10⁻¹⁴ |z| 以下。収束先を集めるときと同じ）は不動点。
        // 2 項の漸化式の割線法（F7）は、止まった次の回に 0/0 で値が無くなるので、ここで止める
        if (z.re - old.re).hypot(z.im - old.im) <= 1e-14 * (1.0 + z.norm()) {
            stopped = Some(vec![snap(z)]);
            break;
        }
    }
    let cyc = match stopped {
        Some(c) => c,
        None => cycle_of(&hist)?,
    };
    let v = newton_values(rule, &cyc, &[x], &[y], n);
    (v.root[0] >= 0).then(|| ConvergeAt { point: cyc[0], period: cyc.len() as u32, count: v.count[0] as u32, nu: f64::from(v.nu[0]) })
}

/// 行 `@converge(z_0, N)`（文書 3 の F6 の 3）。2D 表示なら、表示範囲から収束先を集め、画素ごとの図（[`EscapeScene`] の `roots`・`converge`）を
/// [`take_scene`] で `plot` に渡し、収束先の点を描く（`Plot::Points`）。3D 表示では描かずに説明だけ
pub(crate) fn converge_line(source: &str, params: &Params, space: &crate::equation::Space) -> Result<crate::equation::Plot, String> {
    let (cr, parts) = converge_parts(source, params)?;
    let head = format!("収束（{}・{} 回まで", form_label(&parts), cr.rule.max_iter);
    if !crate::equation::flat_view() {
        crate::expand::set_kind(format!("{head}）"));
        crate::expand::add_note("収束の図は 2D 表示で描きます");
        return Ok(crate::equation::Plot::Multi(Vec::new()));
    }
    let at = if cr.own { Attractors::default() } else { converge_targets(&cr.rule, VIEW_RECT.with(|r| r.get())) };
    if cr.own {
        crate::expand::set_kind(format!("{head}・収束先は点ごと）"));
        crate::expand::add_note("規則が座標を使うので、収束先が点ごとに違います。|z_{n+1} − z_n| < ε になった回数で塗ります（周期軌道は見ません）");
    } else {
        let fixed = at.periods.iter().filter(|&&p| p == 1).count();
        let mut what = Vec::new();
        if fixed > 0 {
            what.push(format!("点 {fixed} 個"));
        }
        let mut ps: Vec<u32> = at.periods.iter().copied().filter(|&p| p > 1).collect();
        ps.dedup();
        for p in ps {
            what.push(format!("周期 {p} の軌道 {} 個", at.periods.iter().filter(|&&q| q == p).count()));
        }
        if what.is_empty() {
            crate::expand::set_kind(format!("{head}・収束先 0 個）"));
            crate::expand::add_note("収束する点・周期軌道が見つかりません（表示範囲の 64 × 64 の点から 500 回まで調べました。周期は 64 まで）");
        } else {
            crate::expand::set_kind(format!("{head}・収束先 {}）", what.join("・")));
        }
    }
    let gpu = converge_gpu(&parts, params, &space.complex_params);
    if gpu.is_err() {
        crate::expand::add_note("GPU に移せない関数を使うので、粗い画像で描きます");
    }
    let points = at.points.iter().map(|z| [z.re, z.im, 0.0]).collect();
    let info = ConvergeInfo { group: at.group, periods: at.periods, own: cr.own };
    SCENE.with(|s| *s.borrow_mut() = Some(EscapeScene { rule: cr.rule, degree: 0, gpu, roots: Some(at.points), julia: false, iterate: None, converge: Some(info), critical: None }));
    Ok(crate::equation::Plot::Points { points, line: false, sequence: None })
}

// ---- F7 の 3: 臨界点の案内 ----
//
// マンデルブロ集合の形の行（規則が座標 $c = x + iy$ を使う）は、初項が規則の臨界点（$\partial_z R = 0$ の点）のとき、
// 点 $c$ ごとの「臨界点の軌道が脱出するか」の地図になる（ジュリア集合 $J_c$ がつながっているかの地図。F4 の小窓の注意と同じ考え）。
// 初項がどの臨界点とも違えば、候補を出す（画面が「初項の行に入れる」ボタンにする）。
//
// 臨界点の求め方: 規則 $R(z)$ を $\lvert z\rvert = 1$ の 64 点で数え、離散フーリエ変換で $z$ の多項式の係数を出す
// （係数が次数より先で 0 にならない・円の外の 2 点で合わない規則（$\lvert z\rvert$・$\bar z$・$e^z$ など）は、正則な多項式でないので案内しない）。
// $R'(z)$ の根を Durand–Kerner で求め、近い根をまとめる（まとめた数が重なりの度数）。
// $c$ への依り方は、表示範囲の中心 $c_0$ と $c_0 + \delta$・$c_0 + i\delta$ の根から $\beta = \partial r / \partial c$ を出し、
// 離れた点 $c_0 + 0.7 + 0.4i$ で $r_0 + \beta (c - c_0)$ と合えば 1 次式 $\alpha + \beta c$（式で出す）、合わなければ中心の $c_0$ での値。

/// 臨界点の候補（[`critical_points`]）
#[derive(Debug, Clone, PartialEq)]
pub struct Critical {
    /// 初項の行の右辺に入れる式（LaTeX。$c = x + iy$ の 1 次式か数）
    pub latex: String,
    /// 画面に出す形（`-(x + iy)/2`・`1`）
    pub text: String,
    /// 重なりの度数（$R'$ の根としての重さ）
    pub mult: u32,
    /// 式で書けず、表示範囲の中心の $c$ での値にしたか
    pub at_center: bool,
}

/// 係数を数える点の数（次数はこれの半分未満まで）
const CRIT_SAMPLES: usize = 64;

/// 規則 `step`（1 レーン）を、座標 $(x, y)$ を決めて $z$ の多項式と見たときの係数 $a_0, \ldots, a_d$。正則な多項式でなければ None
fn rule_poly(step: &Program, x: f64, y: f64, d: usize) -> Option<Vec<C>> {
    let n = CRIT_SAMPLES;
    if d < 1 || 2 * d >= n {
        return None;
    }
    let w: Vec<C> = (0..n).map(|j| C::from_polar(1.0, std::f64::consts::TAU * j as f64 / n as f64)).collect();
    let us: Vec<f64> = w.iter().map(|z| z.re).collect();
    let vs: Vec<f64> = w.iter().map(|z| z.im).collect();
    let (xs, ys) = (vec![x; n], vec![y; n]);
    let mut out = vec![C::new(0.0, 0.0); n];
    step.eval_batch(&[&us, &vs, &xs, &ys], &mut out);
    if out.iter().any(|z| !(z.re.is_finite() && z.im.is_finite())) {
        return None;
    }
    let a: Vec<C> = (0..n).map(|k| out.iter().enumerate().map(|(j, r)| r * w[(j * (n - k)) % n]).sum::<C>() / n as f64).collect();
    let scale = a.iter().map(|c| c.norm()).fold(0.0, f64::max).max(1e-300);
    if a[d + 1..].iter().any(|c| c.norm() > 1e-9 * scale) || a[d].norm() <= 1e-9 * scale {
        return None;
    }
    let coef = a[..=d].to_vec();
    // 円の外の点でも同じ値か（円の上だけで多項式に合う、z̄ = 1/z のような式を外す）
    let probe = [C::new(1.7, 0.6), C::new(-0.4, -2.3)];
    let mut got = [C::new(0.0, 0.0); 2];
    step.eval_batch(&[&[probe[0].re, probe[1].re], &[probe[0].im, probe[1].im], &[x, x], &[y, y]], &mut got);
    for (z, g) in probe.iter().zip(got) {
        let p = coef.iter().rev().fold(C::new(0.0, 0.0), |s, c| s * z + c);
        if (p - g).norm() > 1e-8 * p.norm().max(scale) {
            return None;
        }
    }
    Some(coef)
}

/// 多項式 $\sum_k b_k z^k$ の根（Durand–Kerner。重根は近くに散らばる）
fn poly_roots(b: &[C]) -> Vec<C> {
    let n = b.len() - 1;
    if n == 0 {
        return Vec::new();
    }
    let lead = b[n];
    let m: Vec<C> = b.iter().map(|c| c / lead).collect();
    let bound = 1.0 + m[..n].iter().map(|c| c.norm()).fold(0.0, f64::max);
    let seed = C::new(0.4, 0.9);
    let mut z: Vec<C> = (0..n).map(|k| seed.powu(k as u32) * (bound / seed.norm().powi(k as i32)).min(bound)).collect();
    for _ in 0..2000 {
        let mut moved = 0.0_f64;
        for i in 0..n {
            let p = m.iter().rev().fold(C::new(0.0, 0.0), |s, c| s * z[i] + c);
            let den = (0..n).filter(|&j| j != i).fold(C::new(1.0, 0.0), |s, j| s * (z[i] - z[j]));
            if den.norm() == 0.0 {
                z[i] += C::new(1e-8, 1e-8);
                continue;
            }
            let dz = p / den;
            if dz.re.is_finite() && dz.im.is_finite() {
                z[i] -= dz;
                moved = moved.max(dz.norm() / z[i].norm().max(1.0));
            }
        }
        if moved < 1e-16 {
            break;
        }
    }
    z
}

/// 近い根をまとめる（$2 \times 10^{-3} \max(1, \lvert r\rvert)$ 以内。重根は Durand–Kerner で $\varepsilon^{1/m}$ ほど散らばる）。(重心, 数)
fn root_clusters(roots: &[C]) -> Vec<(C, u32)> {
    let mut out: Vec<(C, u32, C)> = Vec::new();
    for &r in roots {
        match out.iter_mut().find(|(c, _, _)| (c - r).norm() < 2e-3 * c.norm().max(1.0)) {
            Some((c, k, sum)) => {
                *sum += r;
                *k += 1;
                *c = *sum / f64::from(*k);
            }
            None => out.push((r, 1, r)),
        }
    }
    out.into_iter().map(|(c, k, _)| (c, k)).collect()
}

/// 座標 $(x, y)$ での $R'$ の根（重なりの度数つき）
fn critical_at(step: &Program, d: usize, x: f64, y: f64) -> Option<Vec<(C, u32)>> {
    let a = rule_poly(step, x, y, d)?;
    let b: Vec<C> = (1..a.len()).map(|k| a[k] * k as f64).collect();
    // まとめた根を仕上げる: m 重根は R′ の (m − 1) 階の導関数の単根なので、そこでニュートン法（重心だけでは 10⁻⁸ ほどずれる）
    let deriv = |p: &[C]| -> Vec<C> { (1..p.len()).map(|k| p[k] * k as f64).collect() };
    let eval = |p: &[C], z: C| p.iter().rev().fold(C::new(0.0, 0.0), |s, c| s * z + c);
    let mut out = root_clusters(&poly_roots(&b));
    for (r, m) in out.iter_mut() {
        let mut q = b.clone();
        for _ in 1..*m {
            q = deriv(&q);
        }
        let dq = deriv(&q);
        let mut z = *r;
        for _ in 0..30 {
            let step = eval(&q, z) / eval(&dq, z);
            if !(step.re.is_finite() && step.im.is_finite()) {
                break;
            }
            z -= step;
            if step.norm() <= 1e-16 * z.norm().max(1.0) {
                break;
            }
        }
        if (z - *r).norm() < 2e-3 * r.norm().max(1.0) {
            *r = z;
        }
    }
    Some(out)
}

/// 実数を小さい分母（12 まで）の分数にそろえる。(分子, 分母)
fn small_fraction(v: f64) -> Option<(i64, i64)> {
    (1..=12_i64).find_map(|q| {
        let p = (v * q as f64).round();
        ((v * q as f64 - p).abs() < 1e-7 * q as f64 && p.abs() < 1e6).then_some((p as i64, q))
    })
}

/// 値を整えた複素数（小さい分数・0 にそろえる）
fn tidy(z: C) -> C {
    let f = |v: f64| small_fraction(v).map_or(v, |(p, q)| p as f64 / q as f64);
    let s = 1e-9 * z.norm().max(1.0);
    C::new(if z.re.abs() < s { 0.0 } else { f(z.re) } + 0.0, if z.im.abs() < s { 0.0 } else { f(z.im) } + 0.0)
}

/// 実数の LaTeX・文（分数は \frac）
fn real_tex(v: f64) -> (String, String) {
    match small_fraction(v) {
        Some((p, 1)) => (p.to_string(), p.to_string()),
        Some((p, q)) => (format!("{}\\frac{{{}}}{{{q}}}", if p < 0 { "-" } else { "" }, p.abs()), format!("{p}/{q}")),
        None => (fmt_num(v), fmt_num(v)),
    }
}

/// 複素数の LaTeX・文（`1+2i`・`-\frac{1}{2}i`）
fn complex_tex(z: C) -> (String, String) {
    if z.im == 0.0 {
        return real_tex(z.re);
    }
    let (it, is) = if z.im.abs() == 1.0 { (String::new(), String::new()) } else { real_tex(z.im.abs()) };
    let sign = if z.im < 0.0 { "-" } else { "+" };
    if z.re == 0.0 {
        let neg = if z.im < 0.0 { "-" } else { "" };
        return (format!("{neg}{it}i"), format!("{neg}{is}i"));
    }
    let (rt, rs) = real_tex(z.re);
    (format!("{rt}{sign}{it}i"), format!("{rs}{sign}{is}i"))
}

/// $\alpha + \beta c$（$c = x + iy$）の LaTeX・文
fn linear_tex(alpha: C, beta: C) -> (String, String) {
    let c = ("x+iy", "x + iy");
    let term = if beta.im == 0.0 {
        match small_fraction(beta.re) {
            Some((p, q)) => {
                let neg = if p < 0 { "-" } else { "" };
                let k = p.abs();
                // −1 倍は括弧で包む（-x+iy にしない）。分数の分子は括弧なし
                let num_t = match (k, q) {
                    (1, 1) if p < 0 => format!("\\left({}\\right)", c.0),
                    (1, _) => c.0.to_string(),
                    _ => format!("{k}\\left({}\\right)", c.0),
                };
                let num_s = if k == 1 { format!("({})", c.1) } else { format!("{k}({})", c.1) };
                if q == 1 {
                    (format!("{neg}{num_t}"), format!("{neg}{num_s}"))
                } else {
                    (format!("{neg}\\frac{{{num_t}}}{{{q}}}"), format!("{neg}{num_s}/{q}"))
                }
            }
            None => (format!("{}\\left({}\\right)", fmt_num(beta.re), c.0), format!("{}({})", fmt_num(beta.re), c.1)),
        }
    } else {
        let (bt, bs) = complex_tex(beta);
        (format!("\\left({bt}\\right)\\left({}\\right)", c.0), format!("({bs})({})", c.1))
    };
    if alpha == C::new(0.0, 0.0) {
        return term;
    }
    let (at, as_) = complex_tex(alpha);
    let (t, s) = term;
    match (t.strip_prefix('-'), s.strip_prefix('-')) {
        (Some(t), Some(s)) => (format!("{at}-{t}"), format!("{as_} − {s}")),
        _ => (format!("{at}+{t}"), format!("{as_} + {s}")),
    }
}

/// 臨界点の候補（F7 の 3）。規則 `rule`（1 レーン・座標を使う形）の $\partial_z R = 0$ の点を、表示範囲 `view` の中心の $c$ のまわりで求める。
/// 初項がどれかと同じ（中心と離れた点の 2 つの $c$ で）なら空。$z$ の正則な多項式でない規則・次数 2 未満も空
pub fn critical_points(rule: &EscapeRule, view: [f64; 4]) -> Vec<Critical> {
    if rule.wide.is_some() {
        return Vec::new();
    }
    let d = degree(&rule.step) as usize;
    if d < 2 {
        return Vec::new();
    }
    let c0 = C::new(0.5 * (view[0] + view[1]), 0.5 * (view[2] + view[3]));
    let delta = 1e-3;
    let far = c0 + C::new(0.7, 0.4);
    let at = |c: C| critical_at(&rule.step, d, c.re, c.im);
    let (Some(r0), Some(rx), Some(ry), Some(rf)) = (at(c0), at(c0 + delta), at(c0 + C::new(0.0, delta)), at(far)) else { return Vec::new() };
    let near = |list: &[(C, u32)], z: C, m: u32| list.iter().filter(|(_, k)| *k == m).map(|(r, _)| *r).min_by(|a, b| (a - z).norm().total_cmp(&(b - z).norm()));
    // 初項の値（中心と離れた点）
    let start_at = |c: C| {
        let mut out = [C::new(0.0, 0.0)];
        rule.start.eval_batch(&[&[0.0], &[0.0], &[c.re], &[c.im]], &mut out);
        out[0]
    };
    let (s0, sf) = (start_at(c0), start_at(far));
    let same = |a: C, b: C| (a - b).norm() < 1e-7 * a.norm().max(1.0);
    let mut out = Vec::new();
    let mut matched = false;
    let mut order: Vec<(C, u32)> = r0.clone();
    order.sort_by(|a, b| a.0.re.total_cmp(&b.0.re).then(a.0.im.total_cmp(&b.0.im)));
    for (r, m) in order {
        let (Some(a1), Some(a2)) = (near(&rx, r, m), near(&ry, r, m)) else { continue };
        let beta = (a1 - r) / delta;
        let holo = ((a2 - r) / delta - C::new(0.0, 1.0) * beta).norm() < 1e-4 * beta.norm().max(1.0);
        let predicted = r + beta * (far - c0);
        let linear = holo && near(&rf, predicted, m).is_some_and(|p| (p - predicted).norm() < 1e-6 * predicted.norm().max(1.0));
        let crit = if linear {
            let beta = tidy(beta);
            let alpha = tidy(r - beta * c0);
            if same(s0, alpha + beta * c0) && same(sf, alpha + beta * far) {
                matched = true;
            }
            let (latex, text) = if beta == C::new(0.0, 0.0) { complex_tex(alpha) } else { linear_tex(alpha, beta) };
            Critical { latex, text, mult: m, at_center: false }
        } else {
            let v = tidy(r);
            if same(s0, v) {
                matched = true;
            }
            let (latex, text) = complex_tex(v);
            Critical { latex, text, mult: m, at_center: true }
        };
        out.push(crit);
    }
    if matched {
        Vec::new()
    } else {
        out
    }
}

// ---- F8: 色の付け方を増やす（塗り方の値。色は画面が付ける） ----
//
// 計算エンジンは画素ごとの「記録」$[\text{領域}, a, b, c]$ を返し、色は画面（`web/src/lib/fractalColor.ts` の配色の表と写し方）が付ける（2.2 と同じ分け方）。
// GPU の `fEscapeP`・`fNewtonP`（`fractalColor.ts` の `FRACTAL_PAINT`。`#define F_PAINT`）と同じ数え方で、`npm run test:gpu`（`tools/gpu-f8`）が画素ごとに比べる。
//
// - 脱出時間（[`escape_colors`]）: 脱出した点は $[0, \nu, v, 0]$（$v$ は外側の塗り方の値: 罠の距離・縞の平均・偏角の 2 色の 0/1）、
//   脱出しない点は $[1, -1, w, 0]$（$w$ は内側の塗り方の値: $\lvert z_N\rvert$・$\arg z_N$・周期 $p$）、周期が見つからない点は $[3, -1, 0, 0]$
// - ニュートン法・収束（[`newton_colors`]）: 着いた点は $[2, \nu, \text{番号}, \nu_1]$（$\nu$ は F3 の 2 次の収束のなめらかな回数、$\nu_1$ は 1 次の収束でも続く回数）、
//   領域を見分けるとき（[`Paint::regions`]）は、発散した点 $[0, k, 0, 0]$・ほかの吸引的な軌道に着いた点 $[1, -1, p, 0]$、決まらない点は $[3, -1, 0, 0]$

/// 記録の領域: 外側（脱出・発散）
pub const REGION_OUT: f32 = 0.0;
/// 記録の領域: 内側（脱出しない点・ほかの吸引的な軌道に着いた点）
pub const REGION_IN: f32 = 1.0;
/// 記録の領域: 根・収束先に着いた点
pub const REGION_CONV: f32 = 2.0;
/// 記録の領域: 決まらない点（周期が見つからない・着かない）
pub const REGION_UND: f32 = 3.0;

/// 周期を調べるとき、同じ点とみなす距離（$\max(1, \lvert z_N\rvert)$ 倍。32 ビットの GPU でも同じ値で決まるように粗めにする）
pub const PERIOD_TOL: f64 = 1e-3;
/// ニュートン法・収束の図で、発散したとみなす半径
pub const DIVERGE_RADIUS: f64 = 1e6;
/// 周期 1 の点が根（収束先）からこの距離（$\max(1, \lvert r\rvert)$ 倍）以内なら、遅く近づいている途中として「決まらない」にする
pub const ROOT_NEAR: f64 = 1e-2;

/// 外側（脱出した点）の塗り方
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OuterPaint {
    /// なめらかにした回数 $\nu$ だけ（今まで。RGB の周期の塗りも同じ値で画面が塗る）
    #[default]
    Count,
    /// 軌道の罠: 軌道 $z_1, z_2, \ldots$ が罠に最も近づいた距離
    Trap,
    /// 縞の平均: $\frac{1}{n}\sum \frac{1}{2}(1 + \sin(s \arg z_k))$
    Stripe,
    /// 偏角で 2 色（脱出した $z_n$ の虚部の符号）
    Binary,
}

/// 内側（脱出しない点）の塗り方
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InnerPaint {
    /// 単色（今まで）
    #[default]
    Solid,
    /// 最後の $\lvert z_N\rvert$
    Modulus,
    /// 偏角 $\arg z_N$
    Arg,
    /// 吸い込まれる周期軌道の周期 $p$（$p \le 64$）
    Period,
}

/// 軌道の罠の形
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TrapShape {
    /// 点 $d$ との距離 $\lvert z - d\rvert$
    #[default]
    Point,
    /// 実軸との距離 $\lvert \operatorname{Im} z\rvert$
    Real,
    /// 虚軸との距離 $\lvert \operatorname{Re} z\rvert$
    Imag,
    /// 十字（実軸・虚軸の近い方）
    Cross,
}

/// 塗り方（[`escape_colors`]・[`newton_colors`]）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paint {
    pub outer: OuterPaint,
    pub inner: InnerPaint,
    pub trap: TrapShape,
    /// 点の罠の点 $d$
    pub trap_point: C,
    /// 縞の密度 $s$
    pub stripe: f64,
    /// ニュートン法・収束の図で、発散した点・ほかの吸引的な軌道に着いた点を見分けるか（領域の種類で塗り分ける。F8 の 2）
    pub regions: bool,
}

impl Default for Paint {
    fn default() -> Paint {
        Paint { outer: OuterPaint::Count, inner: InnerPaint::Solid, trap: TrapShape::Point, trap_point: C::new(0.0, 0.0), stripe: 5.0, regions: false }
    }
}

/// 罠との距離
fn trap_distance(shape: TrapShape, d: C, z: C) -> f64 {
    match shape {
        TrapShape::Point => (z.re - d.re).hypot(z.im - d.im),
        TrapShape::Real => z.im.abs(),
        TrapShape::Imag => z.re.abs(),
        TrapShape::Cross => z.re.abs().min(z.im.abs()),
    }
}

/// 縞の 1 項 $\frac{1}{2}(1 + \sin(s \arg z))$
fn stripe_term(s: f64, z: C) -> f64 {
    0.5 + 0.5 * (s * z.im.atan2(z.re)).sin()
}

/// まだ動いている点の、最後の状態 $w = z_N$ から 1〜64 回進めて、$\lvert z_{N+p} - w\rvert < 10^{-3}\max(1, \lvert w\rvert)$ となる最小の周期 $p$
/// （点の番号ごと。途中で状態の長さの 2 乗が `r2max` を超えた・有限でなくなった点と、見つからない点は 0）。`b` は進める
fn find_periods(rule: &EscapeRule, b: &mut Batch, r2max: f64) -> Vec<u32> {
    let m = b.len();
    let w: Vec<C> = (0..m).map(|i| b.z(i)).collect();
    let mut found = vec![0_u32; m];
    let mut lost = vec![false; m];
    for p in 1..=MAX_PERIOD as u32 {
        b.advance(rule);
        for i in 0..m {
            if found[i] > 0 || lost[i] {
                continue;
            }
            let r2 = b.r2(i);
            if !(r2 <= r2max) {
                lost[i] = true;
                continue;
            }
            let z = b.z(i);
            let tol = PERIOD_TOL * w[i].norm().max(1.0);
            if (z.re - w[i].re).hypot(z.im - w[i].im) < tol {
                found[i] = p;
            }
        }
    }
    found
}

/// 脱出時間の図の、点 $(x_k, y_k)$ ごとの記録（F8。この区切りの頭の説明。基準の実装 [`escape_values`] と同じ回数の数え方）。
/// 罠と縞は $z_1, z_2, \ldots$ のうち脱出していない点で数える（$z_0$ は入れない。マンデルブロ集合の形では $z_0 = 0$ がいつも罠の点 0 に乗るため）。
/// 縞の平均は、脱出の 1 回前までの平均 $A_n$ と 2 回前までの平均 $A_{n-1}$ を、$\nu$ の小数部 $f$ で $A_{n-1} + f(A_n - A_{n-1})$ にする（回数の境で続く。次数 $d < 2$ なら $f = 1$）
pub fn escape_colors(rule: &EscapeRule, xs: &[f64], ys: &[f64], max_iter: u32, radius: f64, degree: u32, paint: &Paint) -> Vec<[f32; 4]> {
    let n = xs.len();
    let mut rec = vec![[REGION_IN, -1.0, 0.0, 0.0]; n];
    let mut b = Batch::start(rule, xs, ys);
    let r2max = radius * radius;
    let mut trap = vec![f64::INFINITY; n];
    let mut ssum = vec![0.0_f64; n];
    let mut slast = vec![0.0_f64; n];
    let mut scount = vec![0_u32; n];
    let mut keep = Vec::with_capacity(n);
    for k in 0..=max_iter {
        keep.clear();
        for i in 0..b.len() {
            let p = b.idx[i];
            let r2 = b.r2(i);
            if !(r2 <= r2max) {
                let nu = smooth(k, r2, radius, degree);
                let v = match paint.outer {
                    OuterPaint::Count => 0.0,
                    OuterPaint::Trap => trap[p].min(1e30),
                    OuterPaint::Stripe => {
                        let smooth_ok = degree >= 2 && radius > 1.0 && r2.is_finite();
                        let f = if smooth_ok { f64::from(nu) - f64::from(k) } else { 1.0 };
                        let c = scount[p];
                        let a = if c > 0 { ssum[p] / f64::from(c) } else { 0.0 };
                        let a0 = if c > 1 { (ssum[p] - slast[p]) / f64::from(c - 1) } else { a };
                        a0 + f * (a - a0)
                    }
                    OuterPaint::Binary => {
                        if b.s[1][i] >= 0.0 {
                            1.0
                        } else {
                            0.0
                        }
                    }
                };
                rec[p] = [REGION_OUT, nu, v as f32, 0.0];
                keep.push(false);
            } else {
                if k >= 1 {
                    let z = b.z(i);
                    match paint.outer {
                        OuterPaint::Trap => trap[p] = trap[p].min(trap_distance(paint.trap, paint.trap_point, z)),
                        OuterPaint::Stripe => {
                            let t = stripe_term(paint.stripe, z);
                            ssum[p] += t;
                            slast[p] = t;
                            scount[p] += 1;
                        }
                        _ => {}
                    }
                }
                keep.push(true);
            }
        }
        b.retain(&keep);
        if b.len() == 0 || k == max_iter {
            break;
        }
        b.advance(rule);
    }
    // 脱出しない点（z_N）
    for i in 0..b.len() {
        let z = b.z(i);
        let w = match paint.inner {
            InnerPaint::Modulus => z.norm(),
            InnerPaint::Arg => z.im.atan2(z.re),
            _ => 0.0,
        };
        rec[b.idx[i]] = [REGION_IN, -1.0, w as f32, 0.0];
    }
    if paint.inner == InnerPaint::Period && b.len() > 0 {
        let idx = b.idx.clone();
        let periods = find_periods(rule, &mut b, r2max);
        for (p, per) in idx.into_iter().zip(periods) {
            rec[p] = if per > 0 { [REGION_IN, -1.0, per as f32, 0.0] } else { [REGION_UND, -1.0, 0.0, 0.0] };
        }
    }
    rec
}

/// [`linear_smooth`] の距離の 2 乗の下限
const LINEAR_FLOOR: f64 = 1e-12;

/// 1 次の収束でも続くなめらかな回数: 距離が $d_{k-1} \ge \varepsilon > d_k$ と下がった回 $k$ の、対数の上での $\varepsilon$ の位置
/// $\nu_1 = k - 1 + \dfrac{\ln d_{k-1} - \ln\varepsilon}{\ln d_{k-1} - \ln d_k}$（$[k - 1, k]$ に収める。$k = 0$ なら 0）。引数は距離の 2 乗で、
/// $10^{-12}$（距離 $10^{-6}$）より小さい値はそこで止める（2 次の収束の $d_k$ は 32 ビットの GPU では表せない小ささになり、対数が CPU と合わないため）
fn linear_smooth(k: u32, prev2: f64, d2: f64) -> f32 {
    if k == 0 {
        return 0.0;
    }
    let lp = 0.5 * prev2.max(LINEAR_FLOOR).ln();
    let lk = 0.5 * d2.max(LINEAR_FLOOR).ln();
    let le = NEWTON_EPS.ln();
    let k = f64::from(k);
    let nu = if lp > lk { k - 1.0 + (lp - le) / (lp - lk) } else { k };
    nu.clamp(k - 1.0, k) as f32
}

/// ニュートン法・収束の図の、点 $(x_k, y_k)$ ごとの記録（F8。この区切りの頭の説明。[`newton_values`]・[`converge_values`] と同じ数え方）。
/// `own` なら規則が座標を使う形（$\lvert z_{k+1} - z_k\rvert < \varepsilon$ で着く。番号は 0）。
/// [`Paint::regions`] なら、$\lvert z_k\rvert > 10^6$ になった点は発散（回数 $k$）、$N$ 回で着かない点は続く 64 回で周期を調べ（[`PERIOD_TOL`]）、
/// 見つかればほかの吸引的な軌道（周期 $p$。`own` では $p \ge 2$、そうでなければ根から [`ROOT_NEAR`] 以上離れた点だけ）、見つからなければ決まらない
pub fn newton_colors(rule: &EscapeRule, roots: &[C], own: bool, xs: &[f64], ys: &[f64], max_iter: u32, paint: &Paint) -> Vec<[f32; 4]> {
    let n = xs.len();
    let mut rec = vec![[REGION_UND, -1.0, 0.0, 0.0]; n];
    let mut b = Batch::start(rule, xs, ys);
    let eps2 = NEWTON_EPS * NEWTON_EPS;
    let div2 = DIVERGE_RADIUS * DIVERGE_RADIUS;
    // 前の回の点（own でなければ着いた根との距離、own なら前の 1 回の動きの大きさ）
    let mut prev = vec![C::new(f64::NAN, f64::NAN); n];
    let mut prev_step2 = vec![f64::INFINITY; n];
    let mut keep = Vec::with_capacity(n);
    let mut left = true;
    if !own {
        for k in 0..=max_iter {
            keep.clear();
            for i in 0..b.len() {
                let z = b.z(i);
                let p = b.idx[i];
                let mut best = (-1_i32, f64::INFINITY);
                for (r, root) in roots.iter().enumerate() {
                    let d2 = (z.re - root.re).powi(2) + (z.im - root.im).powi(2);
                    if d2 < best.1 {
                        best = (r as i32, d2);
                    }
                }
                let gone = !(z.re.is_finite() && z.im.is_finite());
                if best.1 < eps2 {
                    let r = roots[best.0 as usize];
                    let pz = prev[p];
                    let prev2 = (pz.re - r.re).powi(2) + (pz.im - r.im).powi(2);
                    rec[p] = [REGION_CONV, newton_smooth(k, best.1), best.0 as f32, linear_smooth(k, prev2, best.1)];
                    keep.push(false);
                } else if gone {
                    keep.push(false);
                } else if paint.regions && z.norm_sqr() > div2 {
                    rec[p] = [REGION_OUT, k as f32, 0.0, 0.0];
                    keep.push(false);
                } else {
                    prev[p] = z;
                    keep.push(true);
                }
            }
            b.retain(&keep);
            if b.len() == 0 || k == max_iter {
                break;
            }
            b.advance(rule);
        }
    } else {
        for k in 0..max_iter {
            keep.clear();
            for i in 0..b.len() {
                let z = b.z(i);
                let p = b.idx[i];
                if !(z.re.is_finite() && z.im.is_finite()) {
                    keep.push(false);
                } else if paint.regions && z.norm_sqr() > div2 {
                    rec[p] = [REGION_OUT, k as f32, 0.0, 0.0];
                    keep.push(false);
                } else {
                    keep.push(true);
                }
            }
            b.retain(&keep);
            if b.len() == 0 {
                left = false;
                break;
            }
            let before: Vec<C> = (0..b.len()).map(|i| b.z(i)).collect();
            b.advance(rule);
            keep.clear();
            for (i, old) in before.iter().enumerate() {
                let z = b.z(i);
                let p = b.idx[i];
                let d2 = (z.re - old.re).powi(2) + (z.im - old.im).powi(2);
                if d2 < eps2 {
                    rec[p] = [REGION_CONV, newton_smooth(k, d2), 0.0, linear_smooth(k, prev_step2[p], d2)];
                    keep.push(false);
                } else {
                    prev_step2[p] = d2;
                    keep.push(true);
                }
            }
            b.retain(&keep);
        }
        // 最後の z_N も、有限でなければ・発散していれば外す（GPU も同じ）
        if left {
            keep.clear();
            for i in 0..b.len() {
                let z = b.z(i);
                let p = b.idx[i];
                if !(z.re.is_finite() && z.im.is_finite()) {
                    keep.push(false);
                } else if paint.regions && z.norm_sqr() > div2 {
                    rec[p] = [REGION_OUT, max_iter as f32, 0.0, 0.0];
                    keep.push(false);
                } else {
                    keep.push(true);
                }
            }
            b.retain(&keep);
        }
    }
    if paint.regions && b.len() > 0 {
        let idx = b.idx.clone();
        let w: Vec<C> = (0..b.len()).map(|i| b.z(i)).collect();
        let periods = find_periods(rule, &mut b, div2);
        for ((p, per), w) in idx.into_iter().zip(periods).zip(w) {
            let near_root = roots.iter().any(|r| (w - r).norm() < ROOT_NEAR * r.norm().max(1.0));
            let other = per > 0 && if own { per >= 2 } else { per >= 2 || !near_root };
            if other {
                rec[p] = [REGION_IN, -1.0, per as f32, 0.0];
            }
        }
    }
    rec
}

/// 罠の点の既定（F8 の 3。記事と同じく「$z_0 = 0$ から十分回した点」）: 規則が座標を使わない（ジュリア集合の形）なら、$z = 0$ から 1,000 回進めた点
/// （有限で $\lvert z\rvert < 10^3$ のとき）。座標を使う規則（マンデルブロ集合の形）・2 レーンの状態は None（画面は 0 を使う）
pub fn trap_seed(rule: &EscapeRule) -> Option<C> {
    if rule.wide.is_some() {
        return None;
    }
    let run = |x: f64, y: f64| {
        let mut b = Batch::new(vec![vec![0.0], vec![0.0]], vec![x], vec![y]);
        for _ in 0..1000 {
            b.advance(rule);
        }
        b.z(0)
    };
    let a = run(0.31, 0.17);
    let c = run(-0.53, 0.41);
    let ok = a.re.to_bits() == c.re.to_bits() && a.im.to_bits() == c.im.to_bits() && a.re.is_finite() && a.im.is_finite() && a.norm() < 1e3;
    ok.then_some(a)
}
