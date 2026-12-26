//! 少しの標本の点・時間切れから、確かでないことを断定しない（だませる式と、だませない似た式を組で）。
//! だませる式: 周期が標本の間隔に合う三角関数（$\sin200\pi s$ は小数 2 桁のどの点でも 0）・標本の点で 0 になる多項式・標本の間の細い山

#[allow(dead_code)]
#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::{eval_constant, Space};
use graph_core::eval::Params;
use graph_core::exact::{evaluate, Outcome};
use sets::Sets;

/// 画面と同じ入口での種類の文（定義は `;;` で区切って前に）
fn kind(row: &str) -> String {
    graph_core::mesh::set_fixed_timing(true);
    let rows: Vec<&str> = row.split(";;").collect();
    let mut own = [rows[rows.len() - 1].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &Params::new()).unwrap();
    match graph_core::views::look(&own[0], &Params::new(), &Space::standard(), [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], true, "line=true\n") {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

fn exact(row: &str) -> Option<String> {
    let rows: Vec<&str> = row.split(";;").collect();
    let mut own = [rows[rows.len() - 1].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &Params::new()).unwrap();
    let r = evaluate(&own[0], &Params::new());
    matches!(r.outcome, Outcome::Found(_)).then_some(r.latex)
}

/// $\{0\}$ と言っていた像。真と言ってよいのは [−1, 1] だけ
#[test]
fn images_of_functions_that_vanish_on_the_samples() {
    for f in ["sin(200 pi x)", "sin(100 pi x)", "sin(200 pi x)^2-sin(100 pi x)"] {
        let k = kind(&format!("f(x)={f};;f([0,1])=⦃0⦄"));
        assert!(!k.contains("真"), "{f}: {k}");
        let k = kind(&format!("f(x)={f};;f([0,1])"));
        assert!(!k.contains("{0}"), "{f}: {k}");
        let k = kind(&format!("⦃x∣@exists(s∈[0,1]) x={}⦄", f.replace('x', "s")));
        assert!(!k.contains("1 個"), "{f}: {k}");
    }
    let k = kind("f(x)=sin(200 pi x);;f([0,1])=[-1,1]");
    assert!(!k.contains("偽"), "{k}");
    // だませない似た式
    for (f, image, want) in [
        ("x^2-x", "[-1/4,0]", "真"),
        ("2x^2-x^2", "[0,1]", "真"),
        ("sqrt(x^4)", "[0,1]", "真"),
        ("(x+1)^2-x^2-2x-1", "⦃0⦄", "真"),
        ("x^2-x", "⦃0⦄", "偽"),
        ("sin(2 pi x)", "⦃0⦄", "偽"),
    ] {
        let k = kind(&format!("f(x)={f};;f([0,1])={image}"));
        assert!(k.contains(want), "{f} の像 {image}: {k}");
    }
}

/// 領域の積分: 前は波を落として、球・球殻の体積と答えていた（数値の答えは、断面積を細かく積んだもの）
#[test]
fn regions_whose_edge_waves_between_the_samples() {
    let line = |cond: &str| format!("@intset((x,y,z),{cond}; {{d_x}},{{d_y}},{{d_z}})(1)");
    let over = |cond: &str| eval_constant(&line(cond));
    for cond in ["0<=z<=2+x+sin(100pi z)/2,0<=x<=1,0<=y<=1"] {
        // 正しい値と言えないので、近似の知らせが付く
        let k = kind(&line(cond));
        assert!(k.contains("近似です") || k.contains("届いていません") || k.starts_with("誤り"), "{cond}: {k}");
    }
    let k = kind(&line("0<=z<=1+x+sin(z),0<=x<=1,0<=y<=1"));
    assert!(!k.contains("近似です"), "{k}");
    // 平面: 円の境目に波（周期が標本の間隔に合うもの・合わないもの）と、階段
    for cond in ["x^2+y^2+sin(100pi x)/3<=1", "x^2+y^2+sin(60pi x)/3<=1", "x^2+y^2+(100x-floor(100x))/9<=1"] {
        let k = kind(&format!("@intset((x,y),{cond}; {{d_x}},{{d_y}})(1)"));
        assert!(k.contains("近似です") || k.contains("届いていません"), "{cond}: {k}");
    }
    for cond in ["x^2+y^2+sin(x)/3<=1", "x^2+y^2<=1", "x^2+y^2<=1+floor(x)/9"] {
        let k = kind(&format!("@intset((x,y),{cond}; {{d_x}},{{d_y}})(1)"));
        assert!(!k.contains("近似です"), "{cond}: {k}");
    }
    let ball = 4.0 * std::f64::consts::PI / 3.0;
    for (cond, want) in [("x^2+y^2+z^2<=1", ball), ("1<=x^2+y^2+z^2<=4", 7.0 * ball), ("abs(x)^2+y^2+sqrt(z^4)<=1", ball), ("x^2+y^2+(z+1)^2-2z<=2", ball)] {
        let v = over(cond).unwrap();
        assert!((v - want).abs() < 1e-7, "{cond}: {v}");
    }
}

/// $\forall$・$\exists$ の真偽
#[test]
fn quantified_statements() {
    for (row, want) in [
        ("@forall(s∈ℝ) sin(200 pi s)=0", "偽"),
        ("@exists(s∈ℝ) sin(200 pi s)=1/2", "真"),
        ("@exists(s∈[0,1]) sin(200 pi s)>1/2", "真"),
        ("@forall(s∈ℝ) s^2-(s+1)^2+2s=-1", "真"),
        ("@forall(s∈ℝ) abs(s)^2=s^2", "真"),
        ("@exists(s∈ℝ) s^2-2s=-2", "偽"),
    ] {
        assert!(kind(row).contains(want), "{row}: {}", kind(row));
    }
}

/// 描いた領域の所属: $x\le\sin200\pi s$ となる s があるのは x ≤ 1
#[test]
fn regions_swept_by_a_wave() {
    let s = Sets::new();
    s.member("⦃x∣@exists(s∈ℝ) x<=s^2-1⦄", &[-3.0, 0.0, 2.0], &[]);
    s.member("⦃x∣@exists(s∈ℝ) x<=-s^2+1⦄", &[-3.0, 0.0, 1.0], &[2.0]);
    let k = kind("⦃x∣@exists(s∈ℝ) x<=sin(200 pi s)⦄");
    assert!(!k.contains("≤ 0") && !k.contains("(−∞, 0]"), "{k}");
}

/// @meet: 細い山のある曲線を、直線・円と取り違えない
#[test]
fn curves_with_a_narrow_bump_are_not_lines_or_circles() {
    for f in ["y=x+e^(-10^6(x-0.2)^2)", "x^2+y^2+e^(-10^6(x-0.2)^2)=1", "y=x+e^(-10^8(x+0.4)^2)"] {
        let k = kind(&format!("@meet({f},(0,0),(1,3))"));
        assert!(k.starts_with("誤り"), "{f}: {k}");
    }
    for (f, want) in [("y=x+1", "点"), ("x^2+y^2=1", "点 × 2"), ("(x+y)^2-2x y=1", "点 × 2")] {
        assert_eq!(kind(&format!("@meet({f},(0,0),(1,3))")), want, "{f}");
    }
}

/// 平均: 厳密な値も出る（前は、標本の点で 1 になる cos 16πX を数 1 と読んで、照らし合わせで捨てていた）
#[test]
fn means_of_waves() {
    for (g, want) in [("X^2", "1"), ("X^4-X^2", "2"), ("(X+1)^2-X^2", "1")] {
        assert_eq!(exact(&format!("X∼N(0,1);;@mean({g})")).as_deref(), Some(want), "{g}");
    }
    for g in ["cos(16pi X)", "X^2+sin(8pi X)^2", "X(X-1)(X-2)(X-3)(X-4)(X-5)(X-6)(X-7)(X-8)(X-9)/10^9"] {
        let got = exact(&format!("X∼N(0,1);;@mean({g})"));
        assert!(!matches!(got.as_deref(), Some("0" | "1")), "{g}: {got:?}");
    }
}

/// リーマン和の読み: n = 1, 3, 7, 8, 20, 101 で消える項を落とさない
#[test]
fn riemann_sums_with_a_term_that_vanishes_at_the_tested_n() {
    let extra = "(n-1)(n-3)(n-7)(n-8)(n-20)(n-101)/n^7";
    let k = notes(&format!("@seqlim(n,∞)(@sum(k,1,n) ((k/n)^2/n+{extra}))"));
    assert!(!k.contains(r"\frac{1}{3}"), "{k}");
    let k = notes("@seqlim(n,∞)(@sum(k,1,n) (k/n)^2/n)");
    assert!(k.contains(r"\int_{0}^{1}x^{2}\,dx=\frac{1}{3}"), "{k}");
    for (row, want) in [("n/(n^2+k^2)", r"\frac{1}{1+x^{2}}"), ("sqrt(n^2+k^2)/n^2", r"\sqrt"), ("sqrt(k)/(n sqrt(n))", r"\sqrt{x}"), ("(ln(k)-ln(n))/n", r"\ln")] {
        let k = notes(&format!("@seqlim(n,∞)(@sum(k,1,n) {row})"));
        assert!(k.contains(r"\int_{0}^{1}") && k.contains(want), "{row}: {k}");
    }
    let k = notes("@seqlim(n,∞)(@sum(k,1,n) sin(k/n)/n)");
    assert!(k.contains(r"\int_{0}^{1}\sin"), "{k}");
}

fn notes(row: &str) -> String {
    let l = graph_core::views::look(row, &Params::new(), &Space::standard(), [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], true, "").unwrap();
    l.over.iter().flat_map(|s| s.notes.clone()).collect::<Vec<_>>().join(" ")
}

/// 同値類: 調べた範囲（±5）に反例が無いだけの関係を、同値類と言わない。証明できるものは今までどおり
#[test]
fn classes_need_a_proof() {
    for cond in ["abs(a-b)<100", "abs(a-b)<10^(-7)", "abs(a-b)<=50"] {
        let k = kind(&format!("a∼b⇔{cond};;@class(0.3,∼)"));
        assert!(!k.contains("同値類") && (k.contains("同値関係でない") || k.contains("同値関係かは")), "{cond}: {k}");
    }
    let k = kind("(a,b)∼(c,d)⇔(a-c)^2+(b-d)^2<=1000;;@class((1,2),∼)");
    assert!(!k.contains("同値類"), "{k}");
    for cond in ["a-b∈ℤ", "sin(a)=sin(b)", "e^a+a=e^b+b", "floor(a)=floor(b)", "a^2=b^2"] {
        let k = kind(&format!("a∼b⇔{cond};;@class(0.3,∼)"));
        assert!(k.starts_with("同値類 [0.3]（∼ の類"), "{cond}: {k}");
    }
    for cond in ["a+d=b+c", "a^2+b^2=c^2+d^2", "a d=b c∧b≠0∧d≠0"] {
        let k = kind(&format!("(a,b)∼(c,d)⇔{cond};;@class((1,2),∼)"));
        assert!(k.starts_with("同値類 [(1, 2)]（∼ の類"), "{cond}: {k}");
    }
}
