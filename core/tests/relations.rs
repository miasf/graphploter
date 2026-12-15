//! 二項関係（`docs/plan-relations.md` の RL1）: 関係の定義と `x R y`・記号の関係 ∼ ≼・平面の点どうしの関係。
//! 式は latex.ts が変えた後の、計算エンジンの文字（`\{…\}` は `⦃…⦄`、`\sim` は `∼`、`\iff` は `⇔`）で書く

use graph_core::equation::{compile, compile_with, Plot, Space};
use graph_core::eval::{Params, Program};
use graph_core::expand::{def_line, install, kind_label, Defs};
use graph_core::parser::{parse, parse_with};
use graph_core::relation::{self, Declared};
use num_complex::Complex64 as C;

/// latex.ts が `R=\{(x,y)\in\mathbb R^2\mid x^2+y^2\le1\}` を変えた形
const DISK: &str = "R= ⦃(x,y)∣((x,y)∈[-∞,∞]×[-∞,∞])∧(x^(2)+y^(2)<=1)⦄";
const SIM: &str = "x∼y⇔x-y∈ℤ";
const ORDER: &str = "(x,y)≼(u,v)⇔x<=u∧y<=v";

/// 表示範囲 [-3, 3]² の 33 × 33 点（z = 0.5）
fn grid() -> Vec<[f64; 3]> {
    (0..33 * 33).map(|k| [-3.0 + 6.0 * (k % 33) as f64 / 32.0, -3.0 + 6.0 * (k / 33) as f64 / 32.0, 0.5]).collect()
}

fn eval(p: &Program, pts: &[[f64; 3]]) -> Vec<f64> {
    let cols: [Vec<f64>; 3] = [0, 1, 2].map(|c| pts.iter().map(|q| q[c]).collect());
    let mut out = vec![C::new(0.0, 0.0); pts.len()];
    p.eval_batch(&[&cols[0], &cols[1], &cols[2]], &mut out);
    out.iter().map(|v| v.re).collect()
}

/// 不等式の領域の G = max_j G_j（≤ 0 が中）を点の並びで
fn region(src: &str, defs: &str, pts: &[[f64; 3]]) -> Vec<f64> {
    let _d = install(Defs::parse(defs, &Params::new()));
    match compile(src) {
        Ok(Plot::System { cuts, eqs, .. }) if eqs.is_empty() && !cuts.is_empty() => {
            let all: Vec<Vec<f64>> = cuts.iter().map(|c| eval(c, pts)).collect();
            (0..pts.len()).map(|k| all.iter().map(|g| g[k]).fold(f64::NEG_INFINITY, f64::max)).collect()
        }
        Ok(p) => panic!("{src} が不等式の領域にならない（{}）", p.kind_label()),
        Err(e) => panic!("{src}: {e}"),
    }
}

/// 等式 1 本の図形の F（= 0 が図形）を点の並びで
fn level(src: &str, defs: &str, pts: &[[f64; 3]]) -> Vec<f64> {
    let _d = install(Defs::parse(defs, &Params::new()));
    match compile(src) {
        Ok(Plot::System { eqs, cuts, .. }) if eqs.len() == 1 && cuts.is_empty() => eval(&eqs[0], pts),
        Ok(Plot::Implicit { prog, .. }) => eval(&prog, pts),
        Ok(p) => panic!("{src} が等式 1 本の図形にならない（{}）", p.kind_label()),
        Err(e) => panic!("{src}: {e}"),
    }
}

/// 行の説明（成り立つ・平面の点どうしの関係など）と定義の行の名前。誤りなら Err
fn described(src: &str, defs: &str) -> Result<(Option<String>, Option<String>), String> {
    let _d = install(Defs::parse(defs, &Params::new()));
    compile(src).map(|_| (kind_label(), def_line()))
}

#[test]
fn infix_relation_name_is_membership() {
    let pts = grid();
    let defs = DISK;
    let a = region("x R y", defs, &pts);
    let b = region("(x,y)∈R", defs, &pts);
    let c = region("x^(2)+y^(2)<=1", "", &pts);
    // 中と外が、どの点でも同じ（境目の上の点も含めて、G の符号が一致）
    for ((p, u), (v, w)) in pts.iter().zip(&a).zip(b.iter().zip(&c)) {
        assert_eq!(*u <= 0.0, *v <= 0.0, "{p:?}: x R y = {u}, (x,y)∈R = {v}");
        assert_eq!(*u <= 0.0, *w <= 0.0, "{p:?}: x R y = {u}, 円板 = {w}");
    }
    // 空白の無い xRy も同じ
    assert_eq!(region("xRy", defs, &pts), a);
    // 右の項は式: x R (y+1) は 1 下にずれた円板（中心 (0, −1)）
    let d = region("x R (y+1)", defs, &pts);
    for (p, g) in pts.iter().zip(&d) {
        let r = p[0] * p[0] + (p[1] + 1.0) * (p[1] + 1.0);
        if (r - 1.0).abs() > 1e-9 {
            assert_eq!(*g <= 0.0, r < 1.0, "{p:?}: G = {g}");
        }
    }
    // 論理式の中でも使える: x R y ∧ y ≥ 0 は上半分、¬(x R y) は外
    let e = region("x R y ∧ y>=0", defs, &pts);
    assert!(pts.iter().zip(&e).all(|(p, g)| (*g < 0.0) == (p[0] * p[0] + p[1] * p[1] < 1.0 && p[1] > 0.0) || (p[0] * p[0] + p[1] * p[1] - 1.0).abs() < 1e-9 || p[1] == 0.0));
    // 比較の記号とはつながない
    let _d = install(Defs::parse(defs, &Params::new()));
    let e = compile("x R y<1").err().unwrap_or_default();
    assert!(e.contains("ここで式が終わるはずです"), "{e}");
}

#[test]
fn undefined_or_slider_names_stay_products() {
    // 未定義の R は今までどおり掛け算（解析の木が x·R·y と同じ）
    let _d = install(Defs::parse("", &Params::new()));
    assert_eq!(parse("x R y").unwrap(), parse("x*R*y").unwrap());
    drop(_d);
    // スライダーの R: 集合の定義にならないので、関係の名前でもない。値も x·R·y と同じ
    let mut ps = Params::new();
    ps.insert("R".into(), C::new(2.0, 0.0));
    let _d = install(Defs::parse(&format!("{DISK}\nz=x R y"), &ps));
    assert!(relation::names().is_empty());
    assert_eq!(parse_with("x R y", &[]).unwrap(), parse("x*R*y").unwrap());
    let pts: Vec<[f64; 3]> = (0..10).map(|k| [0.3 * k as f64 - 1.4, 1.1 - 0.27 * k as f64, 0.0]).collect();
    let value = |src: &str| match compile_with(src, &ps, &Space::standard()) {
        Ok(Plot::Explicit { prog, .. }) => {
            let cols: [Vec<f64>; 2] = [0, 1].map(|c| pts.iter().map(|q| q[c]).collect());
            let mut out = vec![C::new(0.0, 0.0); pts.len()];
            prog.eval_batch(&[&cols[0], &cols[1]], &mut out);
            out.iter().map(|v| v.re).collect::<Vec<f64>>()
        }
        Ok(p) => panic!("{src}: {}", p.kind_label()),
        Err(e) => panic!("{src}: {e}"),
    };
    let (a, b) = (value("z=x R y"), value("z=2x y"));
    assert!(a.iter().zip(&b).all(|(u, v)| (u - v).abs() < 1e-12), "{a:?} {b:?}");
    drop(_d);
    // 点が 1 つ・3 つの集合の名前は関係ではない（x S y は今までどおりの誤り）
    let _d = install(Defs::parse("S= ⦃x∣x>0⦄\nT= ⦃(x,y,z)∣z>0⦄", &Params::new()));
    assert!(relation::names().is_empty());
    assert!(compile("x S y").is_err());
    // 2 文字以上の名前は中置で読まない（RL1 の対象外）
    let _d2 = install(Defs::parse("{ell}= ⦃(x,y)∣y=2x+1⦄", &Params::new()));
    assert!(relation::names().is_empty());
}

#[test]
fn iff_definitions_of_symbols() {
    let pts = grid();
    // x ∼ y ⇔ x − y ∈ ℤ の後で、x ∼ y は (x, y) ∈ ⦃(x, y) ∣ x − y ∈ ℤ⦄ と同じ絵（同じ式）。x − y が整数の所で 0
    let a = level("x∼y", SIM, &pts);
    let b = level("(x,y)∈⦃(x,y)∣x-y∈ℤ⦄", "", &pts);
    assert_eq!(a, b);
    let diag: Vec<[f64; 3]> = [(-2.0, 1.0), (0.25, 0.25), (1.5, -0.5), (2.7, 0.7)].iter().map(|(x, y)| [*x, *y, 0.0]).collect();
    assert!(level("x∼y", SIM, &diag).iter().all(|v| v.abs() < 1e-9));
    // 定義の行そのものは、集合の定義の行 S = ⦃(x, y) ∣ x − y ∈ ℤ⦄ と同じ描き方で、定義の行の印が付く
    let set = "S= ⦃(x,y)∣x-y∈ℤ⦄";
    let kind = |src: &str, defs: &str| {
        let _d = install(Defs::parse(defs, &Params::new()));
        compile(src).map(|p| p.kind_label()).unwrap_or_else(|e| panic!("{src}: {e}"))
    };
    assert_eq!(kind(SIM, SIM), kind(set, set));
    let (_, def) = described(SIM, SIM).unwrap();
    assert_eq!(def.as_deref(), Some("∼"));
    // x ∼ 0.5 は x ∈ 0.5 + ℤ の縦の線
    let line: Vec<[f64; 3]> = [-2.5, -1.5, -0.5, 0.5, 1.5, 2.5].iter().map(|x| [*x, 0.7, 0.0]).collect();
    assert!(level("x∼0.5", SIM, &line).iter().all(|v| v.abs() < 1e-9));
    let off: Vec<[f64; 3]> = [-2.0, -1.0, 0.0, 1.0, 2.0].iter().map(|x| [*x, 0.7, 0.0]).collect();
    assert!(level("x∼0.5", SIM, &off).iter().all(|v| v.abs() > 0.5));
    // 名前の文字の関係 x R y ⇔ … も同じ道（関係の形は ⇔ の定義）
    let defs = "x R y⇔y=x^(2)";
    let _d = install(Defs::parse(defs, &Params::new()));
    let r = relation::of("R").unwrap();
    assert_eq!(r.declared, Declared::Iff);
    assert_eq!((r.left.vars.clone(), r.right.vars.clone()), (vec!["x".to_string()], vec!["y".to_string()]));
    drop(_d);
    // x R y は y = x² の陽関数（条件を書いた行と同じ）
    let explicit = |src: &str| {
        let _d = install(Defs::parse(defs, &Params::new()));
        match compile(src) {
            Ok(Plot::Explicit { axis, prog, .. }) => {
                let xs = [-1.0, 0.5, 2.0];
                let mut out = vec![C::new(0.0, 0.0); 3];
                prog.eval_batch(&[&xs, &[0.0; 3]], &mut out);
                (axis, out.iter().map(|v| v.re).collect::<Vec<_>>())
            }
            Ok(p) => panic!("{src}: {}", p.kind_label()),
            Err(e) => panic!("{src}: {e}"),
        }
    };
    assert_eq!(explicit("x R y"), (1, vec![1.0, 0.25, 4.0]));
    // 定義していない記号は誤り
    let e = described("x≼y", "").unwrap_err();
    assert!(e.contains("≼ は定義されていません"), "{e}");
}

#[test]
fn iff_definition_name_clashes() {
    // スライダー・関数・集合の名前と同じ名前の ⇔ の定義は「もう定義されています」
    let mut ps = Params::new();
    ps.insert("R".into(), C::new(2.0, 0.0));
    let line = "x R y⇔x<=y";
    let _d = install(Defs::parse(line, &ps));
    let e = compile_with(line, &ps, &Space::standard()).err().unwrap_or_default();
    assert!(e.contains("R はもう定義されています"), "{e}");
    drop(_d);
    for defs in [format!("R(x)=x^(2)\n{line}"), format!("{DISK}\n{line}"), format!("x R y⇔x>=y\n{line}")] {
        let e = described(line, &defs).unwrap_err();
        assert!(e.contains("R はもう定義されています"), "{defs}: {e}");
    }
    // 命題論理の式（文書 9）は今のまま: 左が「変数 名前 変数」でなければ ⇔ の定義ではない
    let (kind, _) = described("p⇔q", "p⇔q").unwrap();
    assert!(kind.unwrap_or_default().contains("命題論理の式"));
    let (kind, _) = described("p∧q⇔r", "p∧q⇔r").unwrap();
    assert!(kind.unwrap_or_default().contains("命題論理の式"));
}

#[test]
fn relations_between_points_of_the_plane() {
    let pts = grid();
    // 4 つ組の関係の定義の行は誤りにならず、描かずに説明を出す
    let (kind, def) = described(ORDER, ORDER).unwrap();
    assert!(kind.unwrap_or_default().contains("平面の点どうしの関係"));
    assert_eq!(def.as_deref(), Some("≼"));
    let _d = install(Defs::parse(ORDER, &Params::new()));
    let r = relation::of("≼").unwrap();
    assert_eq!(r.left.vars, vec!["x".to_string(), "y".to_string()]);
    assert_eq!(r.right.vars, vec!["u".to_string(), "v".to_string()]);
    assert!(matches!(compile(ORDER), Ok(Plot::Multi(ref v)) if v.is_empty()));
    drop(_d);
    // 集合で書いた 4 つ組の関係の定義の行も同じ
    let p = "P= ⦃(x,y,u,v)∣x<=u,y<=v⦄";
    let (kind, _) = described(p, p).unwrap();
    assert!(kind.unwrap_or_default().contains("平面の点どうしの関係"));
    // (x, y) ≼ (1, 2) は左下の 4 分の 1 の平面。(1, 2) ≽ (x, y) も同じ（≽ は ≼ の左右を入れ替えて読む）
    let a = region("(x,y)≼(1,2)", ORDER, &pts);
    let b = region("(1,2)≽(x,y)", ORDER, &pts);
    let c = region("(x,y,1,2)∈P", p, &pts);
    for (k, q) in pts.iter().enumerate() {
        if (q[0] - 1.0).abs() > 1e-9 && (q[1] - 2.0).abs() > 1e-9 {
            let inside = q[0] < 1.0 && q[1] < 2.0;
            assert_eq!(a[k] <= 0.0, inside, "{q:?}");
            assert_eq!(b[k] <= 0.0, inside, "{q:?}");
            assert_eq!(c[k] <= 0.0, inside, "{q:?}");
        }
    }
    // 名前の関係でも、左右が組なら 4 つ組: (x, y) P (1, 2)
    assert_eq!(region("(x,y) P (1,2)", p, &pts), c);
}

#[test]
fn memberships_without_coordinates() {
    // 座標を使わない所属は、成り立つかを説明に出す
    let kind = |src: &str, defs: &str| described(src, defs).unwrap().0.unwrap_or_default();
    assert!(kind("(1,2)∈R", DISK).contains("成り立たない"));
    assert!(kind("(0.5,0.5)∈R", DISK).contains("成り立つ（真）"));
    assert!(kind("0.5 R 0.5", DISK).contains("成り立つ（真）"));
    assert!(kind("1∼3", SIM).contains("成り立つ（真）"));
    assert!(kind("1∼3.5", SIM).contains("成り立たない"));
    assert!(kind("(0,0)≼(1,2)", ORDER).contains("成り立つ（真）"));
    assert!(kind("(1,2)≽(3,0)", ORDER).contains("成り立たない"));
}

#[test]
fn relation_shapes() {
    // 台の書かれた集合の定義: 左右の台と、台の所属を外した条件
    let _d = install(Defs::parse(DISK, &Params::new()));
    assert_eq!(relation::names(), vec!["R".to_string()]);
    let r = relation::of("R").unwrap();
    assert_eq!(r.declared, Declared::Set);
    assert!(r.left.set.is_some() && r.right.set.is_some());
    assert!(matches!(r.cond, graph_core::parser::Formula::Chain(_)), "{:?}", r.cond);
    drop(_d);
    // 定義の行より上の行でも関係として読む（定義は全部の行から先に集める）。関係を使った集合の定義も読む
    let defs = format!("T= ⦃(x,y)∣x R y∧y>=0⦄\n{DISK}");
    let _d = install(Defs::parse(&defs, &Params::new()));
    assert_eq!(relation::names(), vec!["R".to_string(), "T".to_string()]);
    drop(_d);
    let pts = grid();
    let a = region("x T y", &defs, &pts);
    let b = region("x R y ∧ y>=0", &defs, &pts);
    assert_eq!(a.iter().map(|g| *g <= 0.0).collect::<Vec<_>>(), b.iter().map(|g| *g <= 0.0).collect::<Vec<_>>());
}
