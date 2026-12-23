//! 2D 表示の陰関数の曲線と不等式の領域を、画素ごとに描くための GLSL（計画 `docs/plan-hard-tasks.md` 12 章の G4）。
//!
//! 描く物は「関数」の並びで表す。関数 0 から `eq` 個（0 か 1）が等式 F = 0、その後の `cuts` 個が不等式 G ≤ 0。
//! - 等式があれば曲線 F = 0 を描く（不等式があれば、それを全部満たす所だけ）
//! - 等式が無ければ、不等式を全部満たす所を塗り、`lines` のビットが立っている不等式の境目 G_k = 0 を実線で引く
//!   （厳密な不等式 `<` の点線は、弧の長さが画素ごとには分からないので、今までのメッシュの線のまま）
//!
//! 画面側（`web/src/lib/gpu2dMaterial.ts`）は、ここで作った GLSL の決まった名前の関数を呼ぶ:
//! `float gF(int f, vec2 q)`（値）、`vec4 gFD(int f, vec2 q)`（値と、横・奥の座標についての勾配）、
//! `Div gFI(int f, vec2 lo, vec2 hi)`（矩形の上の飾り付きの区間）。`q` は表示中の (横, 奥) の座標で、縦の座標は uniform の `uPos`
//! （2D の切り口の平面の位置。文書 10 の SL1。GLSL に位置を入れないので、位置を変えても作り直さない）。
//! 関数の数は `#define G_EQ`・`G_CUTS`・`G_LINES`（境目の線を引く不等式）・`G_STRICT`（厳密な不等式）で渡す。
//!
//! 値の塗り（文書 10 の SL4。[`value_scene`]・[`value_scene_affine`]）も同じ形の GLSL: 関数 0 が塗る値 v（等式の場所）、その後が領域の不等式。
//! 先頭に `#define G_VALUE 1` を付ける（画面は `web/src/lib/value2dMaterial.ts` で、線ではなく色に使う）。

use crate::eval::{glsl_bundle, Program};
use std::fmt::Write;

/// 画素ごとに描く 2D の図形
#[derive(Debug, Clone, PartialEq)]
pub struct Scene2d {
    /// GLSL（`#version`・`precision` は付けない）
    pub glsl: String,
    /// 等式の数（0 か 1）
    pub eq: usize,
    /// 不等式の数
    pub cuts: usize,
    /// 境目を実線で引く不等式（ビット k が不等式 k）
    pub lines: u32,
    /// [`scene_affine`] で作ったとき: 画素の座標 q = (横, 奥, uPos) から式の座標への 1 次式（座標ごとに [A_k0, A_k1, A_k2, b_k]）と、
    /// uniform にしたパラメータの名前・値。[`scene`] で作ったとき（パラメータを畳み込んだ式）は空
    pub affine: Vec<f64>,
    pub params: Vec<String>,
    pub values: Vec<f64>,
    /// 値の塗り（文書 10 の SL4）: 関数 0 を、曲線 F = 0 ではなく値の色として塗る（不等式があれば、その中だけ）
    pub value: bool,
    /// 表示していない座標の速い道（文書 10 の SL5 の 5。`affine` があるときだけ。[`crate::equation::Space::gpu_hidden`]）
    pub hidden: Vec<f64>,
}

/// 厳密な不等式（G < 0）の番号のビット（`#define G_STRICT`。境目の上を中身に入れない。#139）
fn strict_mask(strict: &[bool]) -> u32 {
    strict.iter().enumerate().filter(|(_, s)| **s).fold(0u32, |m, (k, _)| m | (1 << k))
}

/// 境目を実線で引く不等式のビットを入れ替える（文書 11 の BD2: 所属の式の点の型で、全部が「含む縁」の `≤` の不等式だけ）。
/// 塗りの GLSL は変えない（`#define G_LINES` の行だけ）
pub fn set_lines(s: &mut Scene2d, lines: u32) {
    if s.eq != 0 || s.lines == lines {
        return;
    }
    let old = format!("#define G_LINES {}\n", s.lines);
    s.glsl = s.glsl.replacen(&old, &format!("#define G_LINES {lines}\n"), 1);
    s.lines = lines;
}

/// 等式の上限（0 か 1）と不等式の上限。多いと、画素ごとの計算が重い
pub const MAX_CUTS: usize = 8;
/// 領域の GLSL の長さの上限（字）。区間と微分の版まで展開されるので、Windows（Direct3D）の組み立てが急に遅くなる:
/// 5,700 字の円板 0.6 秒、7,500 字の四角形 1.3 秒、18,700 字の「四角形を円板の幅だけ太らせた形」17 秒（数を uniform にした 27,800 字は 42 秒）
pub const MAX_REGION_GLSL: usize = 15_000;

/// 2D の図形の GLSL を作る。`eq` は等式 F = 0（無ければ None）、`cuts` は不等式 G ≤ 0、`strict` は不等式ごとに厳密か。
/// 式の変数は表示中の座標（2 つか 3 つ。3 つ目の縦の座標は uniform の `uPos`）。GPU に移せない式なら Err
pub fn scene(eq: Option<&Program>, cuts: &[Program], strict: &[bool]) -> Result<Scene2d, String> {
    if eq.is_none() && cuts.is_empty() {
        return Err("描く物がありません".into());
    }
    if cuts.len() > MAX_CUTS {
        return Err(format!("不等式が {MAX_CUTS} 本を超える式は GPU の描き方では使えません"));
    }
    let mut items: Vec<(&Program, String)> = Vec::new();
    if let Some(e) = eq {
        items.push((e, "gE0".into()));
    }
    for (k, c) in cuts.iter().enumerate() {
        items.push((c, format!("gC{k}")));
    }
    for (p, _) in &items {
        if p.vars().len() > 3 {
            return Err("内部エラー: 2D の式の変数が多すぎます".into());
        }
    }
    let refs: Vec<(&Program, &str)> = items.iter().map(|(p, n)| (*p, n.as_str())).collect();
    let (body, lens) = glsl_bundle(&refs, &[])?;
    let lines = if eq.is_none() {
        strict.iter().enumerate().filter(|(_, s)| !**s).fold(0u32, |m, (k, _)| m | (1 << k))
    } else {
        0
    };
    let mut s = format!("#define G_EQ {}\n#define G_CUTS {}\n#define G_LINES {lines}\n#define G_FUNCS {}\n", eq.is_some() as usize, cuts.len(), items.len());
    let _ = writeln!(s, "#define G_STRICT {}", strict_mask(strict));
    s.push_str("uniform float uPos;\n");
    s.push_str(&body);
    // 引数の配列を作る（横 q.x、奥 q.y、縦 uPos）
    let fill = |out: &mut String, n: usize, ty: &str, vals: [&str; 3]| {
        let _ = writeln!(out, "    {ty} p[{n}];");
        for (k, v) in vals.iter().enumerate().take(n) {
            let _ = writeln!(out, "    p[{k}] = {v};");
        }
    };
    let mut val = String::from("float gF(int f, vec2 q) {\n");
    let mut dual = String::from("vec4 gFD(int f, vec2 q) {\n");
    let mut inter = String::from("Div gFI(int f, vec2 lo, vec2 hi) {\n");
    for (k, ((_, name), &n)) in items.iter().zip(&lens).enumerate() {
        let _ = writeln!(val, "  if (f == {k}) {{");
        fill(&mut val, n, "float", ["q.x", "q.y", "uPos"]);
        let _ = writeln!(val, "    return {name}(p);\n  }}");
        let _ = writeln!(dual, "  if (f == {k}) {{");
        fill(&mut dual, n, "vec4", ["vec4(q.x, 1.0, 0.0, 0.0)", "vec4(q.y, 0.0, 1.0, 0.0)", "vec4(uPos, 0.0, 0.0, 0.0)"]);
        let _ = writeln!(dual, "    return {name}d(p);\n  }}");
        let _ = writeln!(inter, "  if (f == {k}) {{");
        fill(&mut inter, n, "vec2", ["vec2(lo.x, hi.x)", "vec2(lo.y, hi.y)", "vec2(uPos)"]);
        let _ = writeln!(inter, "    return {name}i(p);\n  }}");
    }
    val.push_str("  return 0.0;\n}\n");
    dual.push_str("  return vec4(0.0);\n}\n");
    inter.push_str("  return gi_empty();\n}\n");
    s.push_str(&val);
    s.push_str(&dual);
    s.push_str(&inter);
    Ok(Scene2d { glsl: s, eq: eq.is_some() as usize, cuts: cuts.len(), lines, affine: Vec::new(), params: Vec::new(), values: Vec::new(), value: false, hidden: Vec::new() })
}

/// [`scene`] の、回転・断面・パラメータを uniform で渡す版（計画 12 章の G7。3D の光線の描き方と同じ考え方）。
/// 式は元の座標 x, y, z, w, …（`dims` 個）の式で、その後の `n_params` 個の変数がスライダーのパラメータ（`uParam`）。
/// 画素の座標 q = (横, 奥, uPos) から元の座標への 1 次式 P_k = uPA[k] · q + uPb[k] も uniform（uPos は 2D の切り口の平面の位置）。
/// 回転・断面・スライダーを動かしても GLSL を作り直さない（[`Scene2d`] の `affine`・`values` だけが変わる）
pub fn scene_affine(eq: Option<&Program>, cuts: &[Program], strict: &[bool], dims: usize, n_params: usize) -> Result<Scene2d, String> {
    if eq.is_none() && cuts.is_empty() {
        return Err("描く物がありません".into());
    }
    if cuts.len() > MAX_CUTS {
        return Err(format!("不等式が {MAX_CUTS} 本を超える式は GPU の描き方では使えません"));
    }
    let mut items: Vec<(&Program, String)> = Vec::new();
    if let Some(e) = eq {
        items.push((e, "gE0".into()));
    }
    for (k, c) in cuts.iter().enumerate() {
        items.push((c, format!("gC{k}")));
    }
    for (p, _) in &items {
        if p.vars().len() != dims + n_params {
            return Err("内部エラー: 2D の式の変数の数が合いません".into());
        }
    }
    let idx: Vec<usize> = (dims..dims + n_params).collect();
    let refs: Vec<(&Program, &str)> = items.iter().map(|(p, n)| (*p, n.as_str())).collect();
    let (body, _) = glsl_bundle(&refs, &idx)?;
    let lines = if eq.is_none() { strict.iter().enumerate().filter(|(_, s)| !**s).fold(0u32, |m, (k, _)| m | (1 << k)) } else { 0 };
    let mut s = format!("#define G_EQ {}\n#define G_CUTS {}\n#define G_LINES {lines}\n#define G_FUNCS {}\n", eq.is_some() as usize, cuts.len(), items.len());
    let _ = writeln!(s, "#define G_STRICT {}", strict_mask(strict));
    let _ = writeln!(s, "#define G_N {dims}\nuniform vec3 uPA[G_N];\nuniform float uPb[G_N];\nuniform float uPos;");
    if n_params > 0 {
        let _ = writeln!(s, "uniform float uParam[{n_params}];");
    }
    s.push_str(&body);
    let mut val = String::from("float gF(int f, vec2 q) {\n  float p[G_N];\n  for (int k = 0; k < G_N; k++) p[k] = dot(uPA[k], vec3(q, uPos)) + uPb[k];\n");
    let mut dual = String::from("vec4 gFD(int f, vec2 q) {\n  vec4 p[G_N];\n  for (int k = 0; k < G_N; k++) p[k] = vec4(dot(uPA[k], vec3(q, uPos)) + uPb[k], uPA[k]);\n");
    // 矩形の上の箱: 1 次式の横・奥の項の範囲を足す（縦の項 uPA[k].z × uPos は 1 つの数）
    let mut inter = String::from(
        "Div gFI(int f, vec2 lo, vec2 hi) {\n  vec2 p[G_N];\n  for (int k = 0; k < G_N; k++) {\n    vec2 ax = uPA[k].x * vec2(lo.x, hi.x);\n    vec2 ay = uPA[k].y * vec2(lo.y, hi.y);\n    p[k] = vec2(min(ax.x, ax.y) + min(ay.x, ay.y), max(ax.x, ax.y) + max(ay.x, ay.y)) + (uPA[k].z * uPos + uPb[k]);\n  }\n",
    );
    for (k, (_, name)) in items.iter().enumerate() {
        let _ = writeln!(val, "  if (f == {k}) return {name}(p);");
        let _ = writeln!(dual, "  if (f == {k}) return {name}d(p);");
        let _ = writeln!(inter, "  if (f == {k}) return {name}i(p);");
    }
    val.push_str("  return 0.0;\n}\n");
    dual.push_str("  return vec4(0.0);\n}\n");
    inter.push_str("  return gi_empty();\n}\n");
    s.push_str(&val);
    s.push_str(&dual);
    s.push_str(&inter);
    Ok(Scene2d { glsl: s, eq: eq.is_some() as usize, cuts: cuts.len(), lines, affine: Vec::new(), params: Vec::new(), values: Vec::new(), value: false, hidden: Vec::new() })
}

/// 座標系の座標面で切るときの GLSL（文書 10 の SL12 の道 1）。画素の座標 q = (横, 奥, uPos) は座標系の座標の値で、
/// 写像の式 gT0〜gT2（[`crate::equation::SurfaceGpu`] の `map`）で表示中の 3 つの座標 s = T(q) に移し、
/// 1 次式 P_k = uPA[k] · s + uPb[k] で元の座標にしてから、代入する前の式を計算する。
/// GLSL は座標系・画面に置く座標の並び・式だけで決まる（位置 c・回転・断面の値・スライダーは uniform）。
/// 区間は写像の区間に 1 次式をかけて作り、飾りは写像の飾りと合わせる（写像が定義されない所は、式の答えも保証しない）
pub fn scene_mapped(g: &crate::equation::SurfaceGpu) -> Result<Scene2d, String> {
    if g.eqs.len() > 1 {
        return Err("等式が 2 本以上の式は、座標面の画素ごとの描き方では使えません".into());
    }
    let eq = g.eqs.first();
    if eq.is_none() && g.cuts.is_empty() {
        return Err("描く物がありません".into());
    }
    if g.cuts.len() > MAX_CUTS {
        return Err(format!("不等式が {MAX_CUTS} 本を超える式は GPU の描き方では使えません"));
    }
    let (dims, n_params) = (g.dims, g.params.len());
    let mut items: Vec<(&Program, String)> = g.map.iter().enumerate().map(|(k, p)| (p, format!("gT{k}"))).collect();
    if let Some(e) = eq {
        items.push((e, "gE0".into()));
    }
    for (k, c) in g.cuts.iter().enumerate() {
        items.push((c, format!("gC{k}")));
    }
    for (p, _) in &items {
        if p.vars().len() != dims + n_params {
            return Err("内部エラー: 座標面の式の変数の数が合いません".into());
        }
    }
    let idx: Vec<usize> = (dims..dims + n_params).collect();
    let refs: Vec<(&Program, &str)> = items.iter().map(|(p, n)| (*p, n.as_str())).collect();
    let (body, _) = glsl_bundle(&refs, &idx)?;
    let lines = if eq.is_none() { g.strict.iter().enumerate().filter(|(_, s)| !**s).fold(0u32, |m, (k, _)| m | (1 << k)) } else { 0 };
    let funcs = eq.is_some() as usize + g.cuts.len();
    let mut s = format!("#define G_MAPPED 1\n#define G_EQ {}\n#define G_CUTS {}\n#define G_LINES {lines}\n#define G_FUNCS {funcs}\n", eq.is_some() as usize, g.cuts.len());
    let _ = writeln!(s, "#define G_STRICT {}", strict_mask(&g.strict));
    let _ = writeln!(s, "#define G_N {dims}\nuniform vec3 uPA[G_N];\nuniform float uPb[G_N];\nuniform float uPos;");
    if n_params > 0 {
        let _ = writeln!(s, "uniform float uParam[{n_params}];");
    }
    s.push_str(&body);
    // 写像の区間の項 a [lo, hi]（係数 0 の項は 0。端が無限でも 0 × ∞ にしない）
    s.push_str("vec2 gs_term(float a, Div s) {\n  if (a == 0.0) return vec2(0.0);\n  vec2 v = a * vec2(s.lo, s.hi);\n  return vec2(min(v.x, v.y), max(v.x, v.y));\n}\n");
    let mut val = String::from(
        "float gF(int f, vec2 q) {\n  float t[G_N];\n  for (int k = 0; k < G_N; k++) t[k] = 0.0;\n  t[0] = q.x; t[1] = q.y; t[2] = uPos;\n  vec3 s = vec3(gT0(t), gT1(t), gT2(t));\n  float p[G_N];\n  for (int k = 0; k < G_N; k++) p[k] = dot(uPA[k], s) + uPb[k];\n",
    );
    let mut dual = String::from(
        "vec4 gFD(int f, vec2 q) {\n  vec4 t[G_N];\n  for (int k = 0; k < G_N; k++) t[k] = vec4(0.0);\n  t[0] = vec4(q.x, 1.0, 0.0, 0.0); t[1] = vec4(q.y, 0.0, 1.0, 0.0); t[2] = vec4(uPos, 0.0, 0.0, 0.0);\n  vec4 s0 = gT0d(t);\n  vec4 s1 = gT1d(t);\n  vec4 s2 = gT2d(t);\n  vec4 p[G_N];\n  for (int k = 0; k < G_N; k++) p[k] = uPA[k].x * s0 + uPA[k].y * s1 + uPA[k].z * s2 + vec4(uPb[k], 0.0, 0.0, 0.0);\n",
    );
    let mut inter = String::from(
        "Div gFI(int f, vec2 lo, vec2 hi) {\n  vec2 t[G_N];\n  for (int k = 0; k < G_N; k++) t[k] = vec2(0.0);\n  t[0] = vec2(lo.x, hi.x); t[1] = vec2(lo.y, hi.y); t[2] = vec2(uPos);\n  Div s0 = gT0i(t);\n  Div s1 = gT1i(t);\n  Div s2 = gT2i(t);\n  if (gi_none(s0) || gi_none(s1) || gi_none(s2)) return gi_empty();\n  int dm = min(s0.d, min(s1.d, s2.d));\n  vec2 p[G_N];\n  for (int k = 0; k < G_N; k++) p[k] = gs_term(uPA[k].x, s0) + gs_term(uPA[k].y, s1) + gs_term(uPA[k].z, s2) + vec2(uPb[k]);\n",
    );
    for (k, (_, name)) in items.iter().skip(3).enumerate() {
        let _ = writeln!(val, "  if (f == {k}) return {name}(p);");
        let _ = writeln!(dual, "  if (f == {k}) return {name}d(p);");
        let _ = writeln!(inter, "  if (f == {k}) return gi_wk({name}i(p), dm);");
    }
    val.push_str("  return 0.0;\n}\n");
    dual.push_str("  return vec4(0.0);\n}\n");
    inter.push_str("  return gi_empty();\n}\n");
    s.push_str(&val);
    s.push_str(&dual);
    s.push_str(&inter);
    let out = Scene2d { glsl: s, eq: eq.is_some() as usize, cuts: g.cuts.len(), lines, affine: Vec::new(), params: g.params.clone(), values: Vec::new(), value: false, hidden: Vec::new() };
    Ok(if g.value { as_value(out) } else { out })
}

/// 値の塗りの印を付ける（`#define G_VALUE 1`。同じ式の曲線の GLSL と別のものにする: 画面の自動の判定は GLSL ごとに覚えるので）
fn as_value(mut s: Scene2d) -> Scene2d {
    s.glsl = format!("#define G_VALUE 1
{}", s.glsl);
    s.value = true;
    s
}

/// 値の塗り（文書 10 の SL4）: 値 `value`（関数 0）を色で塗る GLSL。`cuts` は領域の不等式 G ≤ 0（その中だけ塗る。3 重積分の図）。
/// 式の変数は [`scene`] と同じく表示中の座標（3 つ目の縦の座標は uniform の `uPos` = 断面の位置）
pub fn value_scene(value: &Program, cuts: &[Program], strict: &[bool]) -> Result<Scene2d, String> {
    scene(Some(value), cuts, strict).map(as_value)
}

/// [`value_scene`] の、回転・断面・パラメータを uniform で渡す版（[`scene_affine`] と同じ）
pub fn value_scene_affine(value: &Program, cuts: &[Program], strict: &[bool], dims: usize, n_params: usize) -> Result<Scene2d, String> {
    scene_affine(Some(value), cuts, strict, dims, n_params).map(as_value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;

    fn prog(src: &str, vars: &[&str]) -> Program {
        Program::compile(&parse(src).unwrap(), vars).unwrap()
    }

    #[test]
    fn curve_scene() {
        let s = scene(Some(&prog("x^2 + y^2 - 4", &["x", "y", "z"])), &[], &[]).unwrap();
        assert_eq!((s.eq, s.cuts, s.lines), (1, 0, 0));
        assert!(s.glsl.starts_with("#define G_EQ 1\n#define G_CUTS 0\n#define G_LINES 0\n#define G_FUNCS 1\n"), "{}", s.glsl);
        assert!(s.glsl.contains("float gE0(float p[3])"));
        // 縦の座標は 2D の切り口の平面の位置（uniform。文書 10 の SL1）
        assert!(s.glsl.contains("uniform float uPos;\n"), "{}", s.glsl);
        assert!(s.glsl.contains("    p[2] = uPos;\n    return gE0(p);"), "{}", s.glsl);
        assert!(s.glsl.contains("Div gFI(int f, vec2 lo, vec2 hi)"));
    }

    /// 1 次式で受け取る形も、縦の座標は uPos（値・二重数・区間の 3 つとも）
    #[test]
    fn affine_scene_uses_the_position() {
        let s = scene_affine(Some(&prog("x^2 + y^2 + z^2 - 4", &["x", "y", "z"])), &[], &[], 3, 0).unwrap();
        assert!(s.glsl.contains("uniform float uPos;\n"), "{}", s.glsl);
        assert_eq!(s.glsl.matches("vec3(q, uPos)").count(), 2, "{}", s.glsl);
        assert!(s.glsl.contains("uPA[k].z * uPos + uPb[k]"), "{}", s.glsl);
        assert!(!s.glsl.contains("vec3(q, 0.0)"), "{}", s.glsl);
    }

    #[test]
    fn region_scene_lines_only_for_non_strict() {
        let cuts = [prog("x^2 + y^2 - 4", &["x", "y", "z"]), prog("y - x", &["x", "y", "z"]), prog("x - 3", &["x", "y", "z"])];
        let s = scene(None, &cuts, &[false, true, false]).unwrap();
        assert_eq!((s.eq, s.cuts, s.lines), (0, 3, 0b101));
        assert!(s.glsl.contains("#define G_LINES 5\n"));
        assert!(s.glsl.contains("if (f == 2) {"));
        // 2 つの変数の式（z = f(x, y) の切り口）は、配列の長さ 2
        let s = scene(Some(&prog("sin(x) - y", &["x", "y"])), &[], &[]).unwrap();
        assert!(s.glsl.contains("float p[2];") && !s.glsl.contains("p[2] ="), "{}", s.glsl);
    }

    /// 値の塗りの GLSL は、曲線の GLSL の先頭に `#define G_VALUE 1` を足したもの（関数 0 が値、その後が領域の不等式）
    #[test]
    fn value_scene_marks_the_glsl() {
        let v = prog("1 - (x^2 + y^2 + z^2)/4", &["x", "y", "z"]);
        let g = prog("x^2 + y^2 + z^2 - 4", &["x", "y", "z"]);
        let curve = scene(Some(&v), std::slice::from_ref(&g), &[false]).unwrap();
        let s = value_scene(&v, std::slice::from_ref(&g), &[false]).unwrap();
        assert!(s.value && !curve.value);
        assert_eq!((s.eq, s.cuts, s.lines), (1, 1, 0));
        assert_eq!(s.glsl, format!("#define G_VALUE 1
{}", curve.glsl));
        let t = value_scene_affine(&v, &[], &[], 3, 0).unwrap();
        assert!(t.value && t.glsl.starts_with("#define G_VALUE 1
#define G_EQ 1
#define G_CUTS 0
"), "{}", t.glsl);
        assert!(value_scene(&prog("gamma(x) + z", &["x", "y", "z"]), &[], &[]).is_err());
    }

    #[test]
    fn unsupported_is_error() {
        assert!(scene(Some(&prog("gamma(x) - y", &["x", "y", "z"])), &[], &[]).is_err());
        assert!(scene(None, &[], &[]).is_err());
    }
}
