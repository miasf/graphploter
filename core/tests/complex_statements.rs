//! 教科書の書き方のままの、複素数の文: 主値 Log・Arg（`core/src/claim/principal.rs`・`textbook/principal.rs`）、経路の上の積分の値の等式
//! （`core/src/exact/path_integral.rs`）、番号の付いた経路、決めた複素数の名前、決めていない文字の範囲（`limits_state/row.rs`）、合成の導関数。
//! 文は `latexToText` の出力。答えは手計算。真の行には、符号・係数・名前を変えた偽の行を同じ数だけ置く。

#[path = "common/view.rs"]
mod view;

use graph_core::eval::Params;
use num_complex::Complex64 as C;
use view::Sheet;

/// 行の種類の文か誤りの文。`$a=…` はスライダーの行（値は複素数でもよい）
fn said(rows: &[&str]) -> String {
    let mut params = Params::new();
    let mut plain: Vec<&str> = Vec::new();
    for r in rows {
        match r.strip_prefix('$').and_then(|r| r.split_once('=')) {
            Some((n, v)) => {
                let v = graph_core::equation::eval_constant_complex(v, &params).unwrap();
                params.insert(n.trim_matches(['{', '}']).into(), v);
            }
            None => plain.push(r),
        }
    }
    let mut own = [plain[plain.len() - 1].to_string()];
    let _defs = match graph_core::generic::install(&plain.join("\n"), &mut own, &params) {
        Ok(d) => d,
        Err(e) => return e,
    };
    let space = graph_core::equation::Space::standard();
    graph_core::views::look(&own[0], &params, &space, [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "").map_or_else(|e| e, |l| l.kind)
}

/// 前の行 `before` の下で、真の行と偽の行
fn decided(before: &[&str], yes: &[&str], no: &[&str]) {
    let mut wrong = Vec::new();
    for (list, head) in [(yes, "成り立つ（真）"), (no, "成り立たない（偽）")] {
        for row in list {
            let mut rows = before.to_vec();
            rows.push(row);
            let s = said(&rows);
            if !s.contains(head) {
                wrong.push(format!("{rows:?} は {head} のはず: {s}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn value(rows: &[&str]) -> C {
    let params = Params::new();
    let mut own = [rows[rows.len() - 1].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap();
    graph_core::equation::eval_constant_complex(&own[0], &params).unwrap()
}

fn is(rows: &[&str], re: f64, im: f64) {
    let v = value(rows);
    assert!((v - C::new(re, im)).norm() < 1e-9 * (1.0 + re.hypot(im)), "{rows:?}: {v} ≠ {re} + {im}i");
}

// ---- 1. 主値 ----

#[test]
fn principal_values() {
    use std::f64::consts::PI;
    is(&["{Log} (-1)"], 0.0, PI);
    is(&["{Log} (1+i)"], 0.5 * 2f64.ln(), PI / 4.0);
    is(&["{Log} (-i)"], 0.0, -PI / 2.0);
    is(&["{Arg} (-1)"], PI, 0.0);
    // 実数の行でも、点は複素平面に
    assert!(said(&["{Log} (-1)"]).contains("複素平面の点"));
    decided(
        &[],
        &["{Log} (-1)= pi i", "{Log} (-e)=1+ pi i", "{Log} ^(2)(-1)=- pi ^(2)", "{Arg} (-1-i)=-3 pi/4", "{Log} (-3)= ln (3)+ pi i"],
        &["{Log} (-1)=- pi i", "{Log} (-e)=1- pi i", "{Log} ^(2)(-1)= pi ^(2)", "{Arg} (-1-i)=5 pi/4", "{Log} (-3)= ln (3)- pi i"],
    );
}

#[test]
fn identities_of_the_principal_logarithm() {
    decided(
        &[],
        &[
            "e^({Log} z)=z",
            "z=e^({Log} z)",
            "e^(2 {Log} z)=z^(2)",
            "e^(- {Log} z)=((1)/(z))",
            "e^({Log} z+ {Log} w)=zw",
            "{Log} z= ln abs(z)+i {Arg} z",
            "Re ( {Log} z)= ln abs(z)",
            "Im ( {Log} z)= {Arg} z",
            "e^(((1)/(2)) {Log} z)= sqrt(z)",
            "z^(i)=e^(i {Log} z)",
            "abs(z)e^(i {Arg} z)=z",
            "@forall(z∈ℂ∖⦃0⦄) e^({Log} z)=z",
        ],
        &[
            "e^({Log} z)=-z",
            "{Log} (z^(2))=2 {Log} z",
            "{Log} (w^(3))=3 {Log} w",
            "{Log} ((1)/(z))=- {Log} z",
            "{Log} (zw)= {Log} z+ {Log} w",
            "{Log} z= ln abs(z)-i {Arg} z",
            "Re ( {Log} z)= abs(z)",
            "{Log} (e^(z))=z",
            "{Log} conj(z) = conj({Log} z)",
            "{Arg} (zw)= {Arg} z+ {Arg} w",
            "{Log} (z_1z_2)= {Log} z_1+ {Log} z_2",
            "@forall(z∈ℂ∖⦃0⦄) {Log} (z^(2))=2 {Log} z",
        ],
    );
    // 反例を言う
    let s = said(&["{Log} (z^(2))=2 {Log} z"]);
    assert!(s.contains("反例: z = −1") && s.contains("6.283…i"), "{s}");
    // 関数の中の Log も
    decided(&["f(z)= {Log} z"], &["e^(f(z))=z"], &["f(z^(2))=2f(z)"]);
    // 方程式・写像・グラフの行は、文と読まない
    for row in ["{Log} z=1+i", "y= Re ( {Log} x)"] {
        assert!(!said(&[row]).contains("成り立"), "{row}");
    }
}

/// 自分で決めた Log・Arg は、その定義。スライダーを入れた等式は、定義でない
#[test]
fn own_definitions_come_first() {
    is(&["{Log} (t)=t^(2)", "{Log} (3)"], 9.0, 0.0);
    is(&["{Arg} (t)=t^(2)", "{Arg} (-3)"], 9.0, 0.0);
    decided(&["$a=1+i"], &["{Log} (a)= ln (2)/2+ pi i/4", "{Arg} (a)= pi/4"], &["{Log} (a)= ln (2)/2- pi i/4", "{Arg} (a)= pi/3"]);
}

/// 片側に i を書いた等式は、もう片側の途中の値が実数でなくても複素数の等式
#[test]
fn one_side_written_with_i() {
    decided(
        &[],
        &["sqrt(-3)= sqrt(3)i", "ln (-1)= pi i", "(-8)^(((1)/(3)))=1+ sqrt(3)i", "i^(i)=e^(-((pi)/(2)))"],
        &["sqrt(-3)=- sqrt(3)i", "ln (-1)=2 pi i", "(-8)^(((1)/(3)))=1- sqrt(3)i", "i^(i)=e^(((pi)/(2)))"],
    );
    // i の無い行は、前からの読み（実数の値にならない）
    assert!(said(&["sqrt(-3)=2"]).contains("実数になりません"));
}

// ---- 2. 複素積分の値の等式 ----

#[test]
fn integrals_of_conjugates_along_paths() {
    // ∮_{|z|=r} z̄ dz = 2πr²i、弧 0..θ では r²θi。どの書き方の経路でも
    for c in ["C(t)=2e^(it)", "C= ⦃(x,y,z)∣abs(z)=2⦄", "C= ⦃z∣(z∈ℂ)∧(abs(z)=2)⦄", "C= ⦃2e^(it)∣0<=t<=2 pi⦄", "C(t)=2 cos t+2i sin t"] {
        decided(
            &[c],
            &["@intset(C; {d_z})(conj(z)) =8 pi i", "@intset(C; {absd_z})(1) =4 pi", "@intset(C; {d_z})(abs(z)^(2)) =0"],
            &["@intset(C; {d_z})(conj(z)) =-8 pi i", "@intset(C; {d_z})(conj(z)) =8 pi", "@intset(C; {d_z})(abs(z)^(2)) =8 pi i"],
        );
    }
    // 向きを逆に
    decided(&["C(t)=2e^(-it)"], &["@intset(C; {d_z})(conj(z)) =-8 pi i"], &["@intset(C; {d_z})(conj(z)) =8 pi i"]);
    // 弧
    decided(
        &["{gamma} (t)= @cases(3e^(it),0<=t<=((pi)/(2)))"],
        &["@intset({gamma}; {d_z})(conj(z)) =((9 pi)/(2))i", "@intset({gamma}; {d_z})(Re z) =-((9)/(2))+((9 pi)/(4))i", "@intset({gamma}; {d_z})(((1)/(z))) =((pi)/(2))i"],
        &["@intset({gamma}; {d_z})(conj(z)) =9 pi i", "@intset({gamma}; {d_z})(Re z) =((9)/(2))+((9 pi)/(4))i", "@intset({gamma}; {d_z})(((1)/(z))) =2 pi i"],
    );
    // 放物線 t + it²: ∫ z̄ dz = 1 + i/3、∫ e^z dz = e^{1+i} − 1
    decided(
        &["C(t)= @cases(t+it^(2),0<=t<=1)"],
        &["@intset(C; {d_z})(conj(z)) =1+((i)/(3))", "@intset(C; {d_z})(e^(z)) =e^(1+i)-1"],
        &["@intset(C; {d_z})(conj(z)) =1-((i)/(3))", "@intset(C; {d_z})(e^(z)) =e^(1+i)+1"],
    );
}

#[test]
fn circles_segments_and_polygons() {
    decided(
        &[],
        &[
            "@intset((z),abs(z)=2; {d_z})(conj(z)) =8 pi i",
            "@intset((z),abs(z-1)=2; {d_z})(conj(z)) =8 pi i",
            "@intset((z),abs(z)=1; {d_z})(Im z) =- pi",
            "@intset((z),abs(z)=2; {absd_z})(abs(z)) =8 pi",
            "@intset((z),abs(z)=1; {d_z})(((conj(z))/(z-2))) =- pi i",
            "conj(@intset((z),abs(z)=1; {d_z})(conj(z))) =-2 pi i",
            "abs(@intset((z),abs(z)=1; {d_z})(conj(z)))=2 pi",
            "@int(z,0,1+i)(conj(z)) =1",
            "@intset([0,1,1+i]; {d_z})(conj(z)) =1+i",
            "@int(z,0,1+i)(abs(z)) =((sqrt(2))/(2))(1+i)",
            "@int(z,1,i)(((1)/(z))) =((pi)/(2))i",
            "@int(z,1,1+i)(((1)/(z^(2)))) =((1+i)/(2))",
        ],
        &[
            "@intset((z),abs(z)=2; {d_z})(conj(z)) =8 pi",
            "@intset((z),abs(z-1)=2; {d_z})(conj(z)) =2 pi i",
            "@intset((z),abs(z)=1; {d_z})(Im z) = pi",
            "@intset((z),abs(z)=2; {absd_z})(abs(z)) =4 pi",
            "@intset((z),abs(z)=1; {d_z})(((conj(z))/(z-2))) =0",
            "conj(@intset((z),abs(z)=1; {d_z})(conj(z))) =2 pi i",
            "abs(@intset((z),abs(z)=1; {d_z})(conj(z)))=4 pi",
            "@int(z,0,1+i)(conj(z)) =1+i",
            "@intset([0,1,1+i]; {d_z})(conj(z)) =1",
            "@int(z,0,1+i)(abs(z)) =((sqrt(2))/(2))",
            "@int(z,1,i)(((1)/(z))) = pi i",
            "@int(z,1,1+i)(((1)/(z^(2)))) =((1-i)/(2))",
        ],
    );
}

#[test]
fn closed_paths_with_poles() {
    for c in ["C(t)=2e^(it)", "C= ⦃(x,y,z)∣abs(z)=2⦄", "C(t)=3 cos t+2i sin t"] {
        decided(
            &["f(z)=z^(2)+1", c],
            &["((1)/(2 pi i)) @intset(C; {d_z})(((f'(z))/(f(z)))) =2", "@intset(C; {d_z})(((e^(z))/(z))) =2 pi i", "@intset(C; {d_z})(((1)/(z-5))) =0"],
            &["((1)/(2 pi i)) @intset(C; {d_z})(((f'(z))/(f(z)))) =1", "@intset(C; {d_z})(((e^(z))/(z))) =4 pi i", "@intset(C; {d_z})(((1)/(z-5))) =2 pi i"],
        );
    }
    // 2 周
    decided(&["C(t)= @cases(e^(it),0<=t<=4 pi)"], &["@intset(C; {d_z})(((e^(z))/(z))) =4 pi i"], &["@intset(C; {d_z})(((e^(z))/(z))) =2 pi i"]);
}

/// 値が合っているだけのものは、真と言わない（√z は経路に沿って続けた値で、主値の式では示せない）
#[test]
fn only_numerically_equal_is_not_true() {
    let s = said(&["@intset((z),abs(z)=1; {d_z})(sqrt(z)) =-((4)/(3))"]);
    assert!(s.contains("決められません"), "{s}");
    // 差が 10⁻¹² の値は、等しくない
    decided(&[], &[], &["@intset((z),abs(z)=1; {d_z})(conj(z)) =2 pi i+10^(-12)i"]);
}

// ---- 3. 番号の付いた経路 ----

#[test]
fn numbered_paths() {
    decided(
        &["C_1(t)=e^(it)", "C_2(t)=2e^(it)", "{gamma}_2(t)=1+e^(it)"],
        &["@intset(C_2; {d_z})(conj(z)) - @intset(C_1; {d_z})(conj(z)) =6 pi i", "@intset({gamma}_2; {d_z})(conj(z)) =2 pi i", "@intset(C_1; {d_z})(((1)/(z))) =2 pi i"],
        &["@intset(C_2; {d_z})(conj(z)) - @intset(C_1; {d_z})(conj(z)) =-6 pi i", "@intset({gamma}_2; {d_z})(conj(z)) =8 pi i", "@intset(C_1; {d_z})(((1)/(z))) =- 2 pi i"],
    );
    decided(&["C_1= ⦃(x,y,z)∣abs(z)=2⦄"], &["@intset(C_1; {d_z})(conj(z)) =8 pi i"], &["@intset(C_1; {d_z})(conj(z)) =2 pi i"]);
    for r in ["$R=2", "$R=3"] {
        decided(
            &[r, "{Gamma_R} (t)= @cases(R e^(it),0<=t<= pi)"],
            &["@intset({Gamma_R}; {d_z})(((1)/(z))) = pi i", "@intset({Gamma_R}; {d_z})(conj(z)) = pi R^(2)i"],
            &["@intset({Gamma_R}; {d_z})(((1)/(z))) =2 pi i", "@intset({Gamma_R}; {d_z})(conj(z)) = pi R i"],
        );
    }
    // 文字の添字 C_R・C_ε（画面の文は C_(R)(t)=…。範囲が無ければ、1 周して戻るときだけ）
    decided(&["$R=2", "C_(R)(t)= @cases(R e^(it),0<=t<= pi)"], &["@intset({C_R}; {d_z})(conj(z)) =4 pi i"], &["@intset({C_R}; {d_z})(conj(z)) =8 pi i"]);
    decided(&["${varepsilon}=0.5", "C_({varepsilon})(t)= {varepsilon} e^(it)"], &["@intset({C_varepsilon}; {d_z})(((1)/(z))) =2 pi i"], &["@intset({C_varepsilon}; {d_z})(((1)/(z))) = pi i"]);
    decided(&["$R=2", "{C_R} = ⦃(x,y,z)∣abs(z)=R⦄"], &["@intset({C_R}; {d_z})(conj(z)) =8 pi i"], &["@intset({C_R}; {d_z})(conj(z)) =4 pi i"]);
    let s = said(&["{gamma}_2(t)=e^(it)", "@intset({gamma}_2; {d_z})(1/z)"]);
    assert!(s.contains("経路 γ_2"), "{s}");
}

// ---- 4. 決めた複素数の名前 ----

#[test]
fn names_of_complex_numbers() {
    // b − a = 2 − i、c − a = −1 + i: conj(b−a)(c−a) = (2+i)(−1+i) = −3 + i
    decided(
        &["$a=1+i", "$b=3", "$c=2i"],
        &["Im ( conj((b-a)) (c-a))=1", "Re ( conj((b-a)) (c-a))=-3", "abs(c-a)= sqrt(2)", "{Arg} (c-a)=3 pi/4", "abs(a+c)^(2)=abs(a)^(2)+abs(c)^(2)+2 Re (a conj(c))", "conj(ac)=conj(a) conj(c)"],
        &["Im ( conj((b-a)) (c-a))=-1", "Re ( conj((b-a)) (c-a))=3", "abs(c-a)=2", "{Arg} (c-a)= pi/4", "abs(a+c)^(2)=abs(a)^(2)+abs(c)^(2)", "conj(ac)=a conj(c)"],
    );
}

// ---- 5. 決めていない文字の範囲 ----

#[test]
fn the_range_is_told() {
    for (row, range) in [
        ("@int(t,0,∞)(e^(-st) cos t) =((s)/(s^(2)+1))", "s > 0 のとき成り立つ（真）"),
        ("((1)/(s^(2)+1))= @int(t,0,∞)(e^(-st) sin t)", "s > 0 のとき成り立つ（真）"),
        ("@int(t,0,∞)(e^(2t)e^(-st)) =((1)/(s-2))", "s > 2 のとき成り立つ（真）"),
        ("@int(x,1,∞)(((1)/(x^(p)))) =((1)/(p-1))", "p > 1 のとき成り立つ（真）"),
        ("@int(x,0,∞)(e^(-ax^(2))) =((1)/(2)) sqrt(((pi)/(a)))", "a > 0 のとき成り立つ（真）"),
    ] {
        let s = said(&[row]);
        assert!(s.contains(range), "{row}: {s}");
    }
    decided(
        &[],
        &[],
        &[
            "@int(t,0,∞)(e^(-st) cos t) =((1)/(s^(2)+1))",
            "((s)/(s^(2)+1))= @int(t,0,∞)(e^(-st) sin t)",
            "@int(t,0,∞)(e^(2t)e^(-st)) =((1)/(s+2))",
            "@int(x,1,∞)(((1)/(x^(p)))) =((1)/(p+1))",
            "@int(x,0,∞)(e^(-ax^(2))) = sqrt(((pi)/(a)))",
        ],
    );
    // 分からなければ、スライダーを足すボタンの出る誤りのまま
    for row in ["@int(t,0,∞)(e^(-st)((sin t)/(t))) =((pi)/(2))- arctan s", "@int(t,0,∞)(e^(-st) cos (at)) =((s)/(s^(2)+a^(2)))"] {
        assert!(said(&[row]).contains("ここでは使えません"), "{row}");
    }
    decided(&["$s=2"], &["@int(t,0,∞)(e^(-st) cos t) =((s)/(s^(2)+1))"], &["@int(t,0,∞)(e^(-st) cos t) =((1)/(s^(2)+1))"]);
}

// ---- 6. 合成・n 階の導関数 ----

#[test]
fn derivatives_of_compositions() {
    // f = z² + i: f∘f = z⁴ + 2iz² − 1 + i、導関数 4z³ + 4iz、12z² + 4i、24z
    let f = "f(z)=z^(2)+i";
    is(&[f, "(f∘f)'(i)"], -4.0, -4.0);
    is(&[f, "(f∘f)''(i)"], -12.0, 4.0);
    is(&[f, "(f∘f)^((3))(i)"], 0.0, 24.0);
    // 定義のまま f'(f(a)) f'(a) と同じ
    decided(&[f, "g(z)=e^(z)"], &["(f∘f)'(i)=f'(f(i))f'(i)", "(g∘f)'(1)=2e^(1+i)", "(f∘g)'(1)=2e^(2)", "(f+g)'(1)=2+e", "f''(i)=2"], &["(f∘f)'(i)=f'(i)^(2)", "(g∘f)'(1)=e^(1+i)", "(f∘g)'(1)=2e", "(f+g)'(1)=2", "f''(i)=2i"]);
    decided(&["f(z)=z^(3)+iz"], &["f^((2))(i)=6i", "f^((4))(i)=0"], &["f^((2))(i)=6", "f^((4))(i)=6"]);
    // グラフの行も
    let ys = Sheet::new(&["f(x)=x^(2)+1", "y=(f∘f)'(x)"]).graph(1, &[0.0, 1.0, 2.0]);
    assert_eq!(ys, [0.0, 8.0, 40.0]);
}
