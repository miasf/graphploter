//! 行列値の微分形式（文書 39 の WF7）: 成分が形式の行列・積の順を保つ ∧・$[A,B]$・曲率・取り替え・接する曲面の有無。
//! 文は `latexToText` の出力。答えは手計算。真の行には、符号か係数を 1 つ変えた偽の行を対で置く。短い書き方は、成分で書いた定義の行と対にする。

#[path = "common/view.rs"]
mod view;

use graph_core::eval::Params;
use view::Sheet;

const TRUE: &str = "成り立つ（真）";
const FALSE: &str = "成り立たない（偽）";

/// `;;` で区切った行の並び。`$k=2` はスライダー
fn split(rows: &str) -> (Vec<&str>, Vec<(&str, f64)>) {
    let (sliders, lines): (Vec<&str>, Vec<&str>) = rows.split(";;").map(str::trim).partition(|r| r.starts_with('$'));
    let sliders = sliders.into_iter().filter_map(|s| s[1..].split_once('=')).map(|(n, v)| (n, v.parse().unwrap())).collect();
    (lines, sliders)
}

fn sheet(rows: &str) -> (Sheet, usize) {
    let (lines, sliders) = split(rows);
    (sliders.iter().fold(Sheet::new(&lines), |s, (n, v)| s.param(n, *v)), lines.len() - 1)
}

fn kind(rows: &str) -> String {
    let (s, last) = sheet(rows);
    s.kind(last)
}

fn error(rows: &str) -> String {
    let (s, last) = sheet(rows);
    s.error(last)
}

/// 右下の式
fn shown(rows: &str) -> String {
    let (lines, sliders) = split(rows);
    let params: Params = sliders.iter().map(|(n, v)| (n.to_string(), num_complex::Complex64::new(*v, 0.0))).collect();
    let mut own = [lines[lines.len() - 1].to_string()];
    let _defs = graph_core::generic::install(&lines.join("\n"), &mut own, &params).unwrap();
    graph_core::exact::evaluate(&own[0], &params).latex
}

/// 同じ定義の下の、真の行と偽の行
fn decided(defs: &str, yes: &[&str], no: &[&str]) {
    for (list, want) in [(yes, TRUE), (no, FALSE)] {
        for row in list {
            let k = kind(&format!("{defs};;{row}"));
            assert!(k.starts_with(want), "{defs};;{row}: {k}");
        }
    }
}

fn pmatrix(cells: &str) -> String {
    format!(r"\begin{{pmatrix}}{cells}\end{{pmatrix}}")
}

const A: &str = "A=⟦0,dx;dy,0⟧";
/// 空間の回転の 1 次の形式
const W: &str = "W=⟦0,-dz,dy;dz,0,-dx;-dy,dx,0⟧";

// ---- 1. 値と、和・倍・転置・tr・左右の積・成分 ----

#[test]
fn matrices_of_forms_have_values() {
    for (rows, want) in [
        (format!("{A};;A"), r"0 & dx\\dy & 0"),
        (format!("{A};;A^(T)"), r"0 & dy\\dx & 0"),
        (format!("{A};;3A"), r"0 & 3\,dx\\3\,dy & 0"),
        (format!("{A};;x A"), r"0 & x\,dx\\x\,dy & 0"),
        (format!("{A};;A/2"), r"0 & \frac{1}{2}\,dx\\\frac{1}{2}\,dy & 0"),
        (format!("{A};;A+A^(T)"), r"0 & dx+dy\\dx+dy & 0"),
        (format!("{A};;M=⟦0,1;0,0⟧;;M A"), r"dy & 0\\0 & 0"),
        (format!("{A};;M=⟦0,1;0,0⟧;;A M"), r"0 & 0\\0 & dy"),
        ("d ⟦x,y;xy,1⟧".into(), r"dx & dy\\y\,dx+x\,dy & 0"),
        ("⟦1,2;3,4⟧ dx+ ⟦0,1;1,0⟧ dy".into(), r"dx & 2\,dx+dy\\3\,dx+dy & 4\,dx"),
        ("v=⟦x;y^(2)⟧;;d v".into(), r"dx\\2y\,dy"),
        ("B=E_12 dx+E_21 dy;;B".into(), r"0 & dx\\dy & 0"),
        ("$k=3;;B=⟦k dx,0;0,dy⟧;;B".into(), r"k\,dx & 0\\0 & dy"),
    ] {
        assert_eq!(shown(&rows), pmatrix(want), "{rows}");
    }
    assert!(kind(&format!("{A};;A")).starts_with("1 次の微分形式を成分に持つ 2×2 の行列"));
    assert!(kind(A).starts_with("A の定義"));
}

#[test]
fn parts_of_a_matrix_are_ordinary_forms() {
    let m = "N=⟦x dx,5dy;dz,y dy⟧";
    for (row, want) in [("@tr (N)", r"x\,dx+y\,dy"), ("N_12", r"5\,dy"), ("N_(2,1)", "dz"), ("@submat(N,2,2)", r"y\,dy"), ("d @tr (x N)", r"y\,dx\wedge dy"), ("N_12∧dx", r"-5\,dx\wedge dy"), ("@submat(N∧N,1,1)", r"5\,dy\wedge dz")] {
        assert_eq!(shown(&format!("{m};;{row}")), want, "{row}");
    }
    // 1 つの形式の行は、今までの形式と同じ図（矢印の場）
    let (s, last) = sheet(&format!("{m};;{{alpha}}=@tr (N)"));
    assert!(s.kind(last).contains("微分形式"), "{}", s.kind(last));
    let (s, last) = sheet(&format!("{m};;x N_12"));
    assert!(s.kind(last).contains("矢印は係数"), "{}", s.kind(last));
}

#[test]
fn the_two_writings_are_the_same_value() {
    let defs = "P=⟦1,2;3,4⟧;;Q=⟦0,1;1,0⟧;;A=P dx+Q dy";
    decided(defs, &["A=⟦dx,2dx+dy;3dx+dy,4dx⟧", "A^(T)=P^(T)dx+Q^(T)dy", "@tr (A)=5dx", "2A-A=A"], &["A=⟦dx,2dx-dy;3dx+dy,4dx⟧", "A^(T)=P dx+Q dy", "@tr (A)=5dx+dy", "2A=A"]);
    decided(W, &["W^(T)=-W", "@tr (W)=0", "W_12=-dz", "W=E_32 dx-E_23 dx+E_13 dy-E_31 dy+E_21 dz-E_12 dz"], &["W^(T)=W", "W_12=dz", "@tr (W)=dx", "W=E_32 dx+E_23 dx+E_13 dy-E_31 dy+E_21 dz-E_12 dz"]);
    decided(&format!("{A};;M=⟦1,2;0,1⟧"), &["M A=⟦2dy,dx;dy,0⟧", "@tr (M A)=@tr (A M)", "(M A)^(T)=A^(T)M^(T)"], &["M A=A M", "@tr (M A)=-@tr (A M)", "(M A)^(T)=M^(T)A^(T)"]);
}

#[test]
fn rows_of_numbers_stay_as_they_were() {
    for rows in ["M=⟦0,1;0,0⟧;;M^(2)=O", "M=⟦0,1;0,0⟧;;{omega}=x dy;;@tr (M)", "{omega}=x dy;;d {omega}", "(dx∧dy)(⟦1;0⟧,⟦0;1⟧)", "A=[0,2];;B=[1,3];;A∩B", "p∧q", "$d=2;;M=⟦1,d;0,1⟧;;@det M"] {
        let (s, last) = sheet(rows);
        let k = s.read(last).map(|l| l.kind).unwrap_or_else(|e| e);
        assert!(!k.contains("成分に持つ"), "{rows}: {k}");
    }
    assert_eq!(shown("(dx∧dy)(⟦1;0⟧,⟦0;1⟧)"), "1");
    assert_eq!(shown("$d=2;;M=⟦1,d;0,1⟧;;@det M"), "1");
}

#[test]
fn what_is_missing_is_said() {
    for (rows, word) in [
        (format!("{A};;A∧B"), "B が決まっていません"),
        (format!("{A};;A A"), "∧ で書いてください"),
        (format!("{A};;A+1"), "数や行列でない形式は足せません"),
        (format!("{A};;{W};;A∧W"), "掛けられません"),
        (format!("{A};;{W};;A+W"), "大きさの違う"),
        ("A=⟦0,x dy;dx,0⟧;;A+dA".into(), "次数の違う"),
        (format!("{A};;[A∧A]"), "約束"),
        (format!("{A};;@det (A)"), "積の順で値が変わる"),
        (format!("{A};;A^(-1)"), "積の順で値が変わる"),
        (format!("{A};;A_13"), "成分はありません"),
        ("g=⟦1,x;2,2x⟧;;g^(-1) dg".into(), "逆行列はありません"),
        ("⟦dx,1;0,dy⟧".into(), "次数がそろっていません"),
        (format!("{A};;@tr A∧A"), "どこまで掛かるか"),
        (format!("{A};;@tr A∧dz∧A=0"), "どこまで掛かるか"),
    ] {
        let e = error(&rows);
        assert!(e.contains(word), "{rows}: {e}");
    }
}

// ---- 2. 積の順を保つ ∧ ----

#[test]
fn a_wedge_keeps_the_order_of_matrices() {
    assert_eq!(shown(&format!("{A};;A∧A")), pmatrix(r"dx\wedge dy & 0\\0 & -dx\wedge dy"));
    decided(
        A,
        &["A∧A=⟦dx∧dy,0;0,-dx∧dy⟧", "A∧A≠0", "@tr (A∧A)=0", "A∧A∧A=⟦0,0;0,0⟧", "A^(2)=A∧A"],
        &["A∧A=0", "A∧A=O", "A∧A=⟦dx∧dy,0;0,dx∧dy⟧", "A∧A∧A≠0", "A^(2)=2A∧A"],
    );
    decided(
        W,
        &["W∧W=⟦0,-dx∧dy,dz∧dx;dx∧dy,0,-dy∧dz;-dz∧dx,dy∧dz,0⟧", "(W∧W)∧W=W∧(W∧W)", "@tr (W∧W∧W)=-6dx∧dy∧dz"],
        &["W∧W=⟦0,dx∧dy,dz∧dx;dx∧dy,0,-dy∧dz;-dz∧dx,dy∧dz,0⟧", "W∧W=0", "@tr (W∧W∧W)=6dx∧dy∧dz"],
    );
    // 対角行列は交換するので 0
    decided("D=⟦dx,0;0,x dy⟧", &["D∧D=0", "D∧D=O"], &["D∧D≠0"]);
    // 係数の行列の交換子で書いた形
    let defs = "P=⟦0,1;0,0⟧;;Q=⟦0,0;1,0⟧;;B=P dx+Q dy";
    decided(defs, &["B∧B=(PQ-QP) dx∧dy", "B∧B=[P,Q] dx∧dy"], &["B∧B=(QP-PQ) dx∧dy", "B∧B=(PQ+QP) dx∧dy"]);
}

#[test]
fn traces_and_transposes_change_signs_by_degree() {
    // tr(A∧B) = (−1)^{pq} tr(B∧A)
    let one = "A=⟦dx,y dz;0,x dy⟧;;B=⟦dy,dx;x dx,dz⟧";
    decided(
        one,
        &["@tr (A∧B)=-@tr (B∧A)", "@tr (A∧B)=dx∧dy-x y dx∧dz+x dy∧dz", "(A∧B)^(T)=-B^(T)∧A^(T)", "[A,B]=A∧B+B∧A", "[A,B]=[B,A]"],
        &["@tr (A∧B)=@tr (B∧A)", "@tr (A∧B)=dx∧dy+x y dx∧dz+x dy∧dz", "(A∧B)^(T)=B^(T)∧A^(T)", "[A,B]=A∧B-B∧A", "[A,B]=-[B,A]"],
    );
    let two = "A=⟦dx,0;dy,0⟧;;G=⟦dy∧dz,dz∧dx;0,dx∧dy⟧";
    decided(
        two,
        &["@tr (A∧G)=@tr (G∧A)", "(A∧G)^(T)=G^(T)∧A^(T)", "[A,G]=A∧G-G∧A", "@tr ([A,G])=0"],
        &["@tr (A∧G)=-@tr (G∧A)", "(A∧G)^(T)=-G^(T)∧A^(T)", "[A,G]=A∧G+G∧A"],
    );
    decided(&format!("{A};;P=⟦1,0;0,2⟧"), &["[P,A]=P A-A P", "[P,A]=-[A,P]"], &["[P,A]=P A+A P", "[P,A]=[A,P]"]);
    assert!(kind(&format!("{A};;[A,A]")).contains("(−1)^{pq}"));
}

/// 引き戻し・挿入は、行列の成分ごと
#[test]
fn pullbacks_work_on_each_entry() {
    let defs = "A=⟦0,dx;y dy,0⟧;;F(u,v)=(u v,v^(2))";
    decided(defs, &["F^(∗)(A∧A)=(F^(∗)A)∧(F^(∗)A)", "F^(∗)(dA)=d(F^(∗)A)", "F^(∗)A=⟦0,v du+u dv;2v^(3)dv,0⟧"], &["F^(∗)(A∧A)=-(F^(∗)A)∧(F^(∗)A)", "F^(∗)A=⟦0,v du-u dv;2v^(3)dv,0⟧"]);
    decided("A=⟦0,dx;y dy,0⟧;;X(x,y)=(-y,x)", &["{iota}_(X)A=⟦0,-y;x y,0⟧"], &["{iota}_(X)A=⟦0,y;x y,0⟧"]);
}

/// 3 次の回転を 2 つ・3 つ掛けたもの
#[test]
fn rotations_in_space_are_decided() {
    let turns = "g=⟦cos x,-sin x,0;sin x,cos x,0;0,0,1⟧;;h=⟦1,0,0;0,cos y,-sin y;0,sin y,cos y⟧;;k=⟦cos z,-sin z,0;sin z,cos z,0;0,0,1⟧";
    decided(
        &format!("{turns};;theta=(g h)^(-1) d(g h)"),
        &["theta=⟦0,-cos y dx,sin y dx;cos y dx,0,-dy;-sin y dx,dy,0⟧", "theta^(T)=-theta", "d theta+theta∧theta=0"],
        &["theta=⟦0,cos y dx,sin y dx;cos y dx,0,-dy;-sin y dx,dy,0⟧", "theta^(T)=theta", "d theta-theta∧theta=0"],
    );
    decided(&format!("{turns};;theta=(g h k)^(-1) d(g h k)"), &["d theta+theta∧theta=0"], &["d theta=0"]);
}

/// 短い書き方と、成分で書いた定義
#[test]
fn short_writings_agree_with_the_definitions() {
    decided(
        "A=⟦dx,y dz;0,x dy⟧;;B=⟦dy,dx;x dx,dz⟧",
        &[
            "@submat(A∧B,1,2)=A_11∧B_12+A_12∧B_22",
            "@submat(A∧B,2,1)=A_21∧B_11+A_22∧B_21",
            "@tr (A∧B)=A_11∧B_11+A_12∧B_21+A_21∧B_12+A_22∧B_22",
            "@submat(dA,1,2)=d(A_12)",
            "@submat(A^(T),1,2)=A_21",
            "[A,B]=⟦A_11∧B_11+A_12∧B_21+B_11∧A_11+B_12∧A_21,A_11∧B_12+A_12∧B_22+B_11∧A_12+B_12∧A_22;A_21∧B_11+A_22∧B_21+B_21∧A_11+B_22∧A_21,A_21∧B_12+A_22∧B_22+B_21∧A_12+B_22∧A_22⟧",
        ],
        &["@submat(A∧B,1,1)=B_11∧A_11+A_12∧B_21", "@submat(A∧B,2,1)=A_11∧B_21", "@tr (A∧B)=A_11∧B_11+A_22∧B_22", "@submat(dA,1,2)=-d(A_12)", "@submat(A^(T),1,2)=A_12"],
    );
}

// ---- 3. 曲率と取り替え ----

/// 空間の、交換しない接続
const C: &str = "A=⟦0,x dy;z dx,y dz⟧";

#[test]
fn curvature_and_its_identity() {
    decided(
        "A=⟦0,x dy;-x dy,0⟧;;F=dA+A∧A",
        &["F=⟦0,dx∧dy;-dx∧dy,0⟧", "dA=⟦0,dx∧dy;-dx∧dy,0⟧"],
        &["F=⟦0,dx∧dy;dx∧dy,0⟧", "F=0"],
    );
    // F = (∂_xQ − ∂_yP + [P,Q]) dx∧dy
    decided(
        "P=⟦0,y;0,0⟧;;Q=⟦0,0;x,0⟧;;A=P dx+Q dy",
        &["dA+A∧A=⟦xy,-1;1,-xy⟧ dx∧dy", "dA+A∧A=⟦0,-1;1,0⟧ dx∧dy+[P,Q] dx∧dy"],
        &["dA+A∧A=⟦xy,1;1,-xy⟧ dx∧dy", "dA+A∧A=dA", "dA-A∧A=⟦xy,-1;1,-xy⟧ dx∧dy"],
    );
    decided(
        &format!("{C};;F=dA+A∧A"),
        &["F=⟦-x z dx∧dy,dx∧dy+x y dy∧dz;(1+y z)dz∧dx,dy∧dz+x z dx∧dy⟧", "dF+A∧F-F∧A=0", "dF=F∧A-A∧F", "dF+[A,F]=0", "d(dA)=0", "d @tr (F)=0", "@tr (F∧F)=d @tr (A∧dA+(2)/(3) A∧A∧A)"],
        &["dF+A∧F+F∧A=0", "dF-A∧F+F∧A=0", "dF=0", "dF-[A,F]=0", "F=dA", "F=dA-A∧A"],
    );
    // 決めていない係数の関数でも
    decided("A=⟦P(x,y,z)dx,Q(x,y,z)dy;0,P(x,y,z)dz⟧;;F=dA+A∧A", &["dF+A∧F-F∧A=0"], &[]);
    assert!(kind("A=⟦P(x,y,z)dx,Q(x,y,z)dy;0,P(x,y,z)dz⟧;;A∧A=0").starts_with("一般には成り立たない"));
}

#[test]
fn a_change_of_frame_moves_the_curvature() {
    for g in ["g=⟦1,x;0,1⟧", "g=⟦cos z,-sin z;sin z,cos z⟧", "g=⟦1+x^(2),y;0,1⟧"] {
        decided(
            &format!("{C};;{g};;F=dA+A∧A;;B=g^(-1)A g+g^(-1) dg"),
            &["dB+B∧B=g^(-1)F g", "@tr (dB+B∧B)=@tr (F)"],
            &["dB+B∧B=g F g^(-1)", "dB+B∧B=F", "dB-B∧B=g^(-1)F g"],
        );
        // dg の項を忘れると合わない
        decided(&format!("{C};;{g};;F=dA+A∧A;;B=g^(-1)A g"), &[], &["dB+B∧B=g^(-1)F g"]);
    }
}

#[test]
fn a_pure_change_of_frame_is_flat() {
    let upper = "g=⟦1,x,z;0,1,y;0,0,1⟧;;theta=g^(-1) dg";
    decided(
        upper,
        &["theta=⟦0,dx,dz-x dy;0,0,dy;0,0,0⟧", "d theta+theta∧theta=0", "theta∧theta≠0", "d theta=-theta∧theta"],
        &["theta=⟦0,dx,dz+x dy;0,0,dy;0,0,0⟧", "d theta-theta∧theta=0", "d theta=0", "theta∧theta=0"],
    );
    decided("g(a)=⟦cos a,-sin a;sin a,cos a⟧;;J=⟦0,-1;1,0⟧", &["g^(-1) dg=J da", "g(a)^(-1) dg(a)=J da", "dg=J g da", "d(g^(-1))=-g^(-1) dg g^(-1)"], &["g^(-1) dg=-J da", "dg=0", "d(g^(-1))=g^(-1) dg g^(-1)"]);
    decided("J=⟦0,-1;1,0⟧;;g=e^(xJ)", &["g^(-1) dg=J dx"], &["g^(-1) dg=-J dx"]);
    // 逆行列の無い所は、答えに書く
    let k = kind("g=⟦x,y;0,1⟧;;theta=g^(-1) dg;;d theta+theta∧theta=0");
    assert!(k.starts_with(TRUE) && k.contains("x ≠ 0"), "{k}");
    // 約分で消えても、使った逆行列の条件は残る
    let k = kind(&format!("{A};;g=⟦x,0;0,x⟧;;g^(-1)A g=A"));
    assert!(k.starts_with(TRUE) && k.contains("≠ 0 の所で"), "{k}");
}

#[test]
fn columns_and_sliders() {
    decided(&format!("{A};;v=⟦x;y⟧;;s=d v+A v"), &["s=⟦(1+y)dx;(1+x)dy⟧", "d s+A∧s=(dA+A∧A)v"], &["s=⟦(1+y)dx;(1-x)dy⟧", "d s-A∧s=(dA+A∧A)v"]);
    // スライダーの今の値だけで成り立つ
    let defs = "A=⟦0,k dx;dy,0⟧";
    assert!(kind(&format!("$k=0;;{defs};;A∧A=0")).contains("スライダーの今の値"));
    assert!(kind(&format!("$k=2;;{defs};;A∧A=0")).starts_with(FALSE));
    assert!(kind(&format!("$k=2;;{defs};;@tr (A∧A)=0")).starts_with(TRUE));
}

// ---- 4. 接する曲面の有無 ----

#[test]
fn a_field_of_planes_may_have_no_surface() {
    let none = "作れない";
    let some = "曲面が作れる";
    for (alpha, words) in [
        ("dz-y dx", vec!["どの点のまわりでも", none]),
        ("dz+x dy", vec!["どの点のまわりでも", none]),
        ("z dx+dy", vec!["どの点のまわりでも", none]),
        ("dz+(x+x^(3)/3)dy", vec!["どの点のまわりでも", none]),
        ("dz-y^(2)dx", vec!["≠ 0 の所では", none]),
        ("dz-2x dx", vec!["0 でない所では", some]),
        ("x dx+y dy+z dz", vec!["0 でない所では", some]),
        ("y z dx+x z dy+x y dz", vec!["0 でない所では", some]),
    ] {
        for row in ["{alpha}∧d {alpha}", "d {alpha}∧{alpha}", "{alpha}∧d {alpha}=0", "{alpha}∧d {alpha}≠0"] {
            let k = kind(&format!("{{alpha}}={alpha};;{row}"));
            assert!(words.iter().all(|w| k.contains(w)), "{alpha};;{row}: {k}");
            let integrable = words.contains(&some);
            if row.contains(['=', '≠']) {
                assert!(k.starts_with(if integrable == row.contains('=') { TRUE } else { FALSE }), "{alpha};;{row}: {k}");
            }
        }
    }
    // 名前・次元・スライダーを変えて
    assert!(kind("{beta}=dq-p dt;;{beta}∧d {beta}").contains("作れない"));
    assert!(kind("{alpha}=dx_5-x_1 dx_2-x_3 dx_4;;{alpha}∧d {alpha}").contains("超曲面は"));
    assert!(kind("$k=0;;{alpha}=dz-k y dx;;{alpha}∧d {alpha}=0").contains("作れる"));
    assert!(kind("$k=2;;{alpha}=dz-k y dx;;{alpha}∧d {alpha}=0").contains("作れない"));
    // α∧dα でない行には書かない
    for row in ["dx∧dy∧dz", "{alpha}∧dy∧dz", "{alpha}∧d {beta}", "d {alpha}"] {
        let k = kind(&format!("{{alpha}}=dz-y dx;;{{beta}}=dz+2x dy;;{row}"));
        assert!(!k.contains("曲面"), "{row}: {k}");
    }
}

/// 三角形の網の上の外微分は、行列の行だけで書ける
#[test]
fn a_triangle_mesh_needs_only_number_matrices() {
    // 点 1〜4、辺 12, 13, 23, 24, 34、面 123, 234
    let d0 = "C=⟦-1,1,0,0;-1,0,1,0;0,-1,1,0;0,-1,0,1;0,0,-1,1⟧";
    let d1 = "D=⟦1,-1,1,0,0;0,0,1,-1,1⟧";
    let ok = kind(&format!("{d0};;{d1};;D C=O"));
    assert!(ok.contains("真") || ok.contains("成り立"), "{ok}");
}
