//! 級数（2 重・全部の整数の上・微分したもの）、格子の元を選んだ集合、番号つきの文字の仮引数、点の内積のグラフ、領域の縁の複素積分。
//!
//! 行の文は latex.ts が作る形。答えは手計算か、教科書の定義のまま書いた別の行と比べる。真の例と偽の例を同じくらい置く

use graph_core::equation::{eval_constant_with, Plot, Space};
use graph_core::eval::Params;
use graph_core::exact::Outcome;
use num_complex::Complex64;

/// 行の一覧。`$a=0.25` はスライダー
struct Sheet {
    rows: Vec<String>,
    params: Params,
}

fn sheet(rows: &[&str]) -> Sheet {
    let mut params = Params::new();
    let mut own = Vec::new();
    let mut written = Vec::new();
    for r in rows {
        match r.strip_prefix('$').and_then(|r| r.split_once('=')) {
            Some((n, v)) => {
                let value = graph_core::equation::eval_constant_complex(v, &params).unwrap();
                params.insert(n.into(), value);
                written.push(format!("{n}={v}"));
            }
            None => own.push(r.to_string()),
        }
    }
    graph_core::exact::convert::set_written(&written.join("\n"));
    Sheet { rows: own, params }
}

impl Sheet {
    fn with<T>(&self, f: impl FnOnce(&str) -> T) -> Result<T, String> {
        let mut own = [self.rows[self.rows.len() - 1].clone()];
        let _defs = graph_core::generic::install(&self.rows.join("\n"), &mut own, &self.params)?;
        Ok(f(&own[0]))
    }
    fn look(&self) -> Result<(String, Plot), String> {
        self.with(|s| graph_core::views::look(s, &self.params, &Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "").map(|l| (l.kind, l.plot)))?
    }
    fn kind(&self) -> String {
        self.look().map_or_else(|e| format!("誤り: {e}"), |l| l.0)
    }
    fn value(&self) -> Result<f64, String> {
        self.with(|s| eval_constant_with(s, &self.params).map(|v| v.0))?
    }
    /// 厳密値の LaTeX（無ければ、そのわけ）
    fn exact(&self) -> Result<String, String> {
        self.with(|s| {
            let r = graph_core::exact::evaluate(s, &self.params);
            match r.outcome {
                Outcome::Found(_) => Ok(r.latex),
                Outcome::NotExist(why) => Err(format!("存在しない: {why}")),
                Outcome::NotFound(why) | Outcome::Rejected(why) => Err(why),
                Outcome::Guess(_) => Err("推定".into()),
            }
        })?
    }
}

fn near(what: &str, got: Result<f64, String>, want: f64) {
    let got = got.unwrap_or_else(|e| panic!("{what}: {e}"));
    assert!((got - want).abs() <= 1e-9 * want.abs().max(1.0), "{what}: {got}（答えは {want}）");
}

fn verdict(rows: &[&str], want: bool) {
    let k = sheet(rows).kind();
    let (yes, no) = (k.contains("（真）"), k.contains("（偽）"));
    assert!(yes == want && no != want, "{rows:?} は{}のはず: {k}", if want { "真" } else { "偽" });
}

const PI: f64 = std::f64::consts::PI;
const ZETA3: f64 = 1.202_056_903_159_594_2;

// ---------------------------------------------------------------------------
// 2 重の級数
// ---------------------------------------------------------------------------

#[test]
fn double_series_of_powers() {
    // Σ_{k≥2} n^{-k} = 1/(n(n−1)) なので、n ≥ 2 の和は 1
    for rows in [
        "@sum(n,2,∞) @sum(k,2,∞) ((1)/(n^(k)))",
        "@sum(k,2,∞) @sum(n,2,∞) ((1)/(n^(k)))",
        "@sum(p,2,∞) ( @sum(m,2,∞) ((1)/(p^(m))))",
        "@sum(n,2,∞) @sum(k,2,∞) n^(-k)",
        // 中の和を手で済ませた行
        "@sum(n,2,∞) ((1)/(n(n-1)))",
    ] {
        near(rows, sheet(&[rows]).value(), 1.0);
        assert_eq!(sheet(&[rows]).exact().as_deref(), Ok("1"), "{rows}");
    }
    // Σ_{k≥3} n^{-k} = 1/(n²(n−1))、和は 2 − π²/6。符号の付いたものは −1/(n²(n+1)) の和で 3/2 − π²/6
    near("k ≥ 3", sheet(&["@sum(n,2,∞) @sum(k,3,∞) ((1)/(n^(k)))"]).value(), 2.0 - PI * PI / 6.0);
    near("k ≥ 3（逆の順）", sheet(&["@sum(k,3,∞) @sum(n,2,∞) ((1)/(n^(k)))"]).value(), 2.0 - PI * PI / 6.0);
    near("(−1)^k", sheet(&["@sum(n,2,∞) @sum(k,3,∞) (((-1)^(k))/(n^(k)))"]).value(), 1.5 - PI * PI / 6.0);
    // 積に分かれるもの: Σ 1/n² · Σ 2^{-k}
    near("積", sheet(&["@sum(n,1,∞) @sum(k,0,∞) ((1)/(2^(k)n^(2)))"]).value(), PI * PI / 3.0);
    // (n + 1)^{-k}: n ≥ 1 から始めても同じ
    near("ずらした底", sheet(&["@sum(n,1,∞) @sum(k,2,∞) ((1)/((n+1)^(k)))"]).value(), 1.0);
    verdict(&["@sum(n,2,∞) @sum(k,2,∞) ((1)/(n^(k)))=1"], true);
    verdict(&["@sum(n,2,∞) @sum(k,2,∞) ((1)/(n^(k)))=2"], false);
}

/// 発散するものに値を出さない
#[test]
fn double_series_that_diverge() {
    for row in [
        // n = 1 の中の和が発散
        "@sum(n,1,∞) @sum(k,1,∞) ((1)/(n^(k)))",
        "@sum(k,1,∞) @sum(n,1,∞) ((1)/(n^(k)))",
        // k = 1 の中の和が調和級数。順番を替えると 1/(n − 1) の和
        "@sum(k,1,∞) @sum(n,2,∞) ((1)/(n^(k)))",
        "@sum(n,2,∞) @sum(k,1,∞) ((1)/(n^(k)))",
    ] {
        let s = sheet(&[row]);
        assert!(s.exact().is_err_and(|e| e.contains("発散")), "{row}: {:?}", s.exact());
        assert!(s.value().is_err_and(|e| e.contains("発散")), "{row}: {:?}", s.value());
    }
}

// ---------------------------------------------------------------------------
// 全部の整数の上の和
// ---------------------------------------------------------------------------

#[test]
fn sums_over_all_integers_are_identities() {
    for (row, want) in [
        ("@sumset(k; k∈ℤ) ((1)/((z-k)^(2)))=((pi ^(2))/(sin ^(2) pi z))", true),
        ("@sumset(k; k∈ℤ) ((1)/((z-k)^(2)))=((pi)/(sin ^(2) pi z))", false),
        ("@sum(n,-∞,∞) ((1)/((w+n)^(2)))=((pi ^(2))/(sin ^(2) pi w))", true),
        ("@sum(n,-∞,∞) ((1)/((w+n)^(2)))=((pi ^(2))/(cos ^(2) pi w))", false),
        ("@sumset(k; k∈ℤ) ((1)/((x-k)^(2)))=((pi ^(2))/(sin ^(2) pi x))", true),
        ("@sumset(k; k∈ℤ) ((1)/((a-k)^(2)))=((pi ^(2))/(sin ^(2) pi a))", true),
        ("@sumset(k; k∈ℤ) ((1)/(z-k))= pi cot pi z", true),
        ("@sumset(k; k∈ℤ) ((1)/(z-k))= pi tan pi z", false),
        ("@sumset(k; k∈ℤ) (((-1)^(k))/(z-k))=((pi)/(sin pi z))", true),
        ("@sumset(k; k∈ℤ) (((-1)^(k))/(z-k))=((pi)/(cos pi z))", false),
        ("@sumset(k; k∈ℤ) ((1)/(z^(2)-k^(2)))=((pi cot pi z)/(z))", true),
        ("@sumset(k; k∈ℤ) ((1)/(z^(2)-k^(2)))= pi cot pi z", false),
        ("@sumset(k; k∈ℤ) ((1)/(k^(2)+1))= pi coth pi", true),
        ("@sumset(k; k∈ℤ) ((1)/(k^(2)+1))= pi tanh pi", false),
    ] {
        verdict(&[row], want);
    }
    // 対称に足したときだけの和は、そう書く。数の行では、今までどおり値を出さない
    assert!(sheet(&["@sumset(k; k∈ℤ) ((1)/(z-k))= pi cot pi z"]).kind().contains("対称に足した極限"));
    assert!(sheet(&["@sumset(k; k∈ℤ) ((1)/(((1)/(4))-k))"]).value().is_err());
}

#[test]
fn values_of_sums_over_all_integers() {
    near("k²+1", sheet(&["@sumset(k; k∈ℤ) ((1)/(k^(2)+1))"]).value(), PI / PI.tanh());
    near("(2k+1)²", sheet(&["@sumset(k; k∈ℤ) ((1)/((2k+1)^(2)))"]).value(), PI * PI / 4.0);
    // 定義のまま、片側ずつ足した行
    near("片側ずつ", sheet(&["1+2 @sum(k,1,∞) ((1)/(k^(2)+1))"]).value(), PI / PI.tanh());
    // スライダーのずれ（a = 1/4 で π²/sin²(π/4) = 2π²）
    near("スライダー", sheet(&["$a=0.25", "@sumset(k; k∈ℤ) ((1)/((a-k)^(2)))"]).value(), 2.0 * PI * PI);
    // 極が整数なら、値は無い
    assert!(sheet(&["@sumset(k; k∈ℤ) ((1)/((3-k)^(2)))"]).value().is_err());
}

// ---------------------------------------------------------------------------
// 微分した級数
// ---------------------------------------------------------------------------

#[test]
fn differentiated_series_have_values() {
    const F: &str = "f(x)= @diff(x) @sum(m,1,∞) (((-1)^(m))/((m+x)^(2)))";
    // f(1) = −2 Σ (−1)^m/(m+1)³ = 2 − 3ζ(3)/2
    let want = 2.0 - 1.5 * ZETA3;
    near("f(1)", sheet(&[F, "f(1)"]).value(), want);
    near("定義のまま", sheet(&["-2 @sum(m,1,∞) (((-1)^(m))/((m+1)^(3)))"]).value(), want);
    assert_eq!(sheet(&[F, "f(1)"]).exact(), sheet(&["-2 @sum(m,1,∞) (((-1)^(m))/((m+1)^(3)))"]).exact());
    // 別の名前・導関数の書き方
    near("g'(1)", sheet(&["g(s)= @sum(n,1,∞) (((-1)^(n))/((n+s)^(2)))", "g'(1)"]).value(), want);
    assert_eq!(sheet(&["g(s)= @sum(n,1,∞) (((-1)^(n))/((n+s)^(2)))", "g'(1)"]).exact(), sheet(&[F, "f(1)"]).exact());
    near("符号の無い級数", sheet(&["f(x)= @diff(x) @sum(m,1,∞) ((1)/((m+x)^(2)))", "f(0)"]).value(), -2.0 * ZETA3);
    verdict(&[F, "f(1)=-2 @sum(m,1,∞) (((-1)^(m))/((m+1)^(3)))"], true);
    verdict(&[F, "f(1)=2 @sum(m,1,∞) (((-1)^(m))/((m+1)^(3)))"], false);
}

/// 値の無い点では、内部の名前（#0）でなく、わけを言う
#[test]
fn differentiated_series_at_a_pole() {
    const F: &str = "f(x)= @diff(x) @sum(m,1,∞) (((-1)^(m))/((m+x)^(2)))";
    for at in ["f(-1)", "f(-2)"] {
        let e = sheet(&[F, at]).value().unwrap_err();
        assert!(e.contains("値がありません") && !e.contains('#'), "{at}: {e}");
    }
    // もとの級数が発散すれば、項ごとの微分が収束しても、導関数は無い
    let e = sheet(&["f(x)= @diff(x) @sum(m,1,∞) ((1)/(m+x))", "f(1)"]).exact().unwrap_err();
    assert!(e.contains("収束しない"), "{e}");
}

// ---------------------------------------------------------------------------
// 格子の元を選んだ集合
// ---------------------------------------------------------------------------

/// 格子の点を定義どおり数える: m·g₁ + n·g₂ のうち `keep` を満たすもの
fn counted(g1: Complex64, g2: Complex64, keep: impl Fn(Complex64) -> bool) -> f64 {
    (-30..=30).flat_map(|m| (-30..=30).map(move |n| (m, n))).filter(|(m, n)| keep(f64::from(*m) * g1 + f64::from(*n) * g2)).count() as f64
}

#[test]
fn chosen_elements_of_a_lattice() {
    let omega = "$omega=e^(2*pi*i/3)";
    let (one, i, w) = (Complex64::new(1.0, 0.0), Complex64::new(0.0, 1.0), Complex64::new(-0.5, 0.75f64.sqrt()));
    let near_edge = 1e-9;
    let cases: [(&[&str], f64); 9] = [
        (&["G=ℤ @gauss(i)", "abs(⦃z∣(z∈G)∧(abs(z)<=2)⦄)"], 13.0),
        (&["G=ℤ @gauss(i)", "abs(⦃z∣(z∈G)∧(abs(z)<2)⦄)"], 9.0),
        (&["L=ℤ+iℤ", "abs(⦃u∣(u∈L)∧(1<=abs(u)<=2)⦄)"], 12.0),
        (&["G=ℤ @gauss(i)", "S= ⦃z∣(z∈G)∧(abs(z)<=2)⦄", "abs(S)"], 13.0),
        (&[omega, "G=ℤ+ {omega} ℤ", "abs(⦃z∣(z∈G)∧(abs(z)<=2)⦄)"], counted(one, w, |z| z.norm() <= 2.0 + near_edge)),
        (&[omega, "G=ℤ @gauss( {omega} )", "abs(⦃z∣(z∈G)∧(abs(z)<2)⦄)"], counted(one, w, |z| z.norm() < 2.0 - near_edge)),
        (&[omega, "abs(⦃z∣(z∈ℤ+ {omega} ℤ)∧(abs(z-1)<=1)⦄)"], counted(one, w, |z| (z - one).norm() <= 1.0 + near_edge)),
        // 生成元が両方とも斜め
        (&["G=ℤ(1+i)+ℤ(1-i)", "abs(⦃z∣(z∈G)∧(abs(z)<=2)⦄)"], counted(one + i, one - i, |z| z.norm() <= 2.0 + near_edge)),
        (&["G=ℤ(2+i)+ℤ(1+3i)", "abs(⦃z∣(z∈G)∧(abs(z)<=5)⦄)"], counted(2.0 * one + i, one + 3.0 * i, |z| z.norm() <= 5.0 + near_edge)),
    ];
    for (rows, want) in cases {
        near(&format!("{rows:?}"), sheet(rows).value(), want);
    }
    assert_eq!(counted(one, w, |z| z.norm() <= 2.0 + near_edge), 19.0);
    // 番号で書いた、定義のままの集合と同じ
    near("番号で書いた集合", sheet(&["abs(⦃a+b(-1/2+(sqrt(3)/2)i)∣a,b∈ℤ, abs((a+b(-1/2+(sqrt(3)/2)i)))<=2⦄)"]).value(), 19.0);
    // 図は有限集合の点
    let k = sheet(&["G=ℤ @gauss(i)", "⦃z∣(z∈G)∧(abs(z)<=2)⦄"]).kind();
    assert!(k.contains("有限集合") || k.contains("点 13 個"), "{k}");
    // 所属の真偽と、格子だけの行・数直線の集合は今のまま
    verdict(&["G=ℤ @gauss(i)", "1+i∈G"], true);
    verdict(&["G=ℤ+iℤ", "((1)/(2))∈G"], false);
}

/// 無限にある元の数を、有限と言わない
#[test]
fn unbounded_choices_are_not_finite() {
    for row in ["abs(⦃z∣(z∈G)∧(Re(z)>0)⦄)", "abs(⦃z∣(z∈G)∧(abs(z)>=2)⦄)"] {
        let v = sheet(&["G=ℤ @gauss(i)", row]).value();
        assert!(v.as_ref().map_or(true, |v| v.is_infinite()), "{row}: {v:?}");
    }
}

// ---------------------------------------------------------------------------
// 番号つきの文字の仮引数
// ---------------------------------------------------------------------------

#[test]
fn numbered_letters_are_arguments() {
    near("w₁w₂", sheet(&["f(w_1,w_2)=w_1w_2", "f(2,3)"]).value(), 6.0);
    near("順番", sheet(&["f(w_1,w_2)=w_1-2w_2", "f(5,1)"]).value(), 3.0);
    near("順番を替えた", sheet(&["f(w_2,w_1)=w_1-2w_2", "f(5,1)"]).value(), -9.0);
    near("3 つ", sheet(&["g(w_1,w_2,w_3)=w_1+10w_2+100w_3", "g(1,2,3)"]).value(), 321.0);
    near("ほかの文字", sheet(&["h(z_1,z_2)=z_1+10z_2", "h(1,2)"]).value(), 21.0);
    let k = sheet(&["f(w_1,w_2)=w_1w_2"]).kind();
    assert!(k.contains("定義") && !k.contains("点を渡して"), "{k}");
    // 点 1 つを取る関数の成分は、今のまま
    near("点の成分", sheet(&["f(p)=p_1p_2", "f((2,3))"]).value(), 6.0);
}

// ---------------------------------------------------------------------------
// 点の内積・長さ
// ---------------------------------------------------------------------------

#[test]
fn products_of_long_vectors() {
    const P: &str = "p(t)=( cos t, sin t, cos 2t, sin 2t,t)";
    near("p(0)·v", sheet(&[P, "p(0)*(1,0,0,0,1)"]).value(), 1.0);
    near("p(2)·v", sheet(&[P, "p(2)*(0,0,0,3,1)"]).value(), 3.0 * 4f64.sin() + 2.0);
    near("‖p(1)‖", sheet(&[P, "@norm(p(1))"]).value(), 3f64.sqrt());
    // 定義のまま
    near("√(p·p)", sheet(&[P, "sqrt(p(1)*p(1))"]).value(), 3f64.sqrt());
    // グラフ: 横が t、縦が値
    for (row, f) in [("p(t)*(1,0,0,0,1)", (|t: f64| t + t.cos()) as fn(f64) -> f64), ("@norm(p(t))", |t| (2.0 + t * t).sqrt()), ("p(t)*p(t)-1", |t| 1.0 + t * t)] {
        let (kind, plot) = sheet(&[P, row]).look().unwrap();
        let Plot::Curve { sets, vars } = plot else { panic!("{row}: {kind}") };
        assert!(kind.contains("縦が値") && vars == ["t"], "{row}: {kind}");
        for t in [0.0, 0.7, 2.9] {
            let at = |k: usize| {
                let mut out = [0.0];
                sets[0][k].eval_batch_real(&[&[t]], &mut out);
                out[0]
            };
            assert!((at(0) - t).abs() < 1e-12 && (at(1) - f(t)).abs() < 1e-12, "{row} t = {t}");
        }
    }
    // 点の出てこない実数の式も同じグラフ。値が複素数になる式は複素平面の曲線。成分の数が違えば断る
    for rows in [&["t+cos t"][..], &["t^2"], &["g(t)=t^2", "g'(t)"], &["g(t)=@int(x,0,t)(x^2)", "g'(t)"], &["2^t"]] {
        let kind = sheet(rows).kind();
        assert!(kind.contains("横が t、縦が値のグラフ"), "{rows:?}: {kind}");
    }
    for rows in [&["e^(i t)"][..], &["t^2+it"], &["(-1)^t"], &["g(t)=e^(i t)", "g'(t)"], &["sqrt(-t)"]] {
        let kind = sheet(rows).kind();
        assert!(kind.starts_with("複素平面の曲線"), "{rows:?}: {kind}");
    }
    assert!(sheet(&[P, "p(t)*(1,0,1)"]).kind().starts_with("誤り"));
}

// ---------------------------------------------------------------------------
// 領域の縁の複素積分
// ---------------------------------------------------------------------------

/// ∮_{∂C} z̄ dz = 2i × 面積（領域を左に見る向き）
#[test]
fn integrals_along_the_edge_of_a_named_region() {
    for (region, want) in [
        ("⦃z∣(z∈ℂ)∧(abs(z)<=1)⦄", "2\\pi i"),
        ("⦃z∣(z∈ℂ)∧(abs(z)<3)⦄", "18\\pi i"),
        ("⦃z∣(z∈ℂ)∧(1<=abs(z)<=2)⦄", "6\\pi i"),
        ("⦃(x,y)∣x^(2)+y^(2)<=1⦄", "2\\pi i"),
        ("⦃x+iy∣0<=x<=1,0<=y<=2⦄", "4i"),
        // 条件をカンマで並べた領域
        ("⦃z∣(z∈ℂ)∧(0<= Re z<=1,0<= Im z<=2)⦄", "4i"),
        ("⦃z∣(z∈ℂ)∧(abs(z-1)<=2, Im z>=0)⦄", "4\\pi i"),
    ] {
        let row = format!("C= {region}");
        let got = sheet(&[&row, "@intset((x,y),(x,y)∈∂(C); {d_z})(conj(z))"]).exact();
        assert_eq!(got.as_deref(), Ok(want), "{region}");
    }
    let disc = "D= ⦃z∣(z∈ℂ)∧(abs(z)<=1)⦄";
    verdict(&[disc, "@intset((x,y),(x,y)∈∂(D); {d_z})(conj(z)) =2 pi i"], true);
    verdict(&[disc, "@intset((x,y),(x,y)∈∂(D); {d_z})(conj(z)) =-2 pi i"], false);
    verdict(&[disc, "@intset((x,y),(x,y)∈∂(D); {d_z})(z) =0"], true);
}
