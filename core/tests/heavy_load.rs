//! 大きい入力の負荷（`docs/perf/load.md`）: 行の多い一覧・漸化式の遠い項・大きい行列・多い合併・入れ子の和でも、断らずに、小さい入力と同じ決まりで答えること。
//! 真の行と、数か番号を 1 つ変えた偽の行の対。答えは手計算（式の横に書く）。時計は見ない（区切りはテストの時計で）

#[path = "common/rows.rs"]
mod rows;

use graph_core::{definitions, mesh, needed_rows, plot, timing, MeshResult};

const T: &str = "真";
const F: &str = "偽";

/// (定義, 真の行, 偽の行)
#[track_caller]
fn pairs(list: &[(&str, &str, &str)]) {
    let mut bad = Vec::new();
    for (defs, yes, no) in list {
        for (row, want) in [(yes, T), (no, F)] {
            if let Some(e) = rows::wrong(defs, row, want) {
                bad.push(format!("[{defs}] {row}: {want} のはずが {e}"));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

// ---------------------------------------------------------------- 漸化式の遠い項

#[test]
fn far_terms_of_recurrences() {
    pairs(&[
        // 2 に近づき、55 項ほどで f64 の 2 になる
        ("a_(n+1)=a_(n)/2+1,a_0=5", "a_1000000<=2", "a_1000000>2"),
        // 周期 2: 0.25, 0.75, …
        ("b_(n+1)=1-b_(n),b_0=0.25", "abs(b_1000000-(0.25))<1/4", "abs(b_1000001-(0.25))<1/4"),
        // 番号を足す: b_N = N(N−1)/2
        ("b_(n+1)=b_(n)+n,b_0=0", "abs(b_100000-(4999950000))<1/4", "abs(b_100000-(4999950001))<1/4"),
        // 1, 2, 1, −1, −2, −1 の周期 6。100000 = 6·16666 + 4
        ("c_(n+2)=c_(n+1)-c_(n),c_0=1,c_1=2", "abs(c_100000-(-2))<1/4", "abs(c_100001-(-2))<1/4"),
        // 2 本の連立: p は 3, 6, 3, 6, …
        ("p_(n+1)=q_(n)+1,p_0=3 ; q_(n+1)=p_(n)-1,q_0=5", "abs(p_100000-(3))<1/4", "abs(p_100001-(3))<1/4"),
        // 27 から 111 項で 1、その後は 1, 4, 2 の周期 3。100000 − 111 = 3·33296 + 1
        ("d_(n+1)=@cases(d_(n)/2, mod(d_(n),2)=0; 3d_(n)+1, mod(d_(n),2)=1),d_0=27", "abs(d_100000-(4))<1/4", "abs(d_100001-(4))<1/4"),
        // スライダーで決まる規則: 不動点 1 − 1/c（c = 2.5 で 0.6）
        ("$c=2.5 ; s_(n+1)=c s_(n)(1-s_(n)),s_0=0.3", "abs(s_200000-0.6)<10^(-9)", "abs(s_200000-0.5)<10^(-9)"),
        // i を掛ける: 周期 4
        ("s_(n+1)=i s_(n),s_0=1", "abs(s_100002-(-1))<1/4", "abs(s_100001-(-1))<1/4"),
        // 前の項を 2 つ使う規則の、1 つ飛ばし: 4 で割った余りで 0, 1, 1, 0
        ("g_(n+2)=1-g_(n),g_0=0,g_1=1", "abs(g_200001-1)<1/4", "abs(g_200003-1)<1/4"),
        // 関数を通す規則: f の不動点 cos x = x
        ("f(x)= cos (x) ; a_(n+1)=f(a_(n)),a_0=1", "abs(a_50000- cos (a_50000))<10^(-12)", "abs(a_50000-1)<10^(-12)"),
    ]);
}

/// 1 万項までの道と、その先の道の境で、値がつながる
#[test]
fn far_terms_meet_the_near_ones() {
    let value = |defs: &str, row: &str| -> f64 {
        mesh::set_fixed_timing(true);
        let params = Default::default();
        let mut own = [row.to_string()];
        let _defs = graph_core::generic::install(defs, &mut own, &params).unwrap();
        graph_core::equation::eval_constant_with(&own[0], &params).unwrap_or_else(|e| panic!("{defs} {row}: {e}")).0
    };
    // h_N = Σ_{k<N} 1/(k+1)。近い項は、もとの道で 1 つずつ足したもの
    let (defs, mut sum) = ("h_(n+1)=h_(n)+1/(n+1),h_0=0", 0.0f64);
    let mut want = Vec::new();
    for k in 0..12_000 {
        sum += 1.0 / (k as f64 + 1.0);
        want.push(sum);
    }
    for n in [9_999usize, 10_000, 10_001, 12_000] {
        assert_eq!(value(defs, &format!("h_{n}")).to_bits(), want[n - 1].to_bits(), "h_{n}");
    }
}

/// 初めの値の丸めで変わってしまう遠い項は、もっともらしい数を言わずに断る
#[test]
fn chaotic_far_terms_are_refused() {
    let said = rows::Sets::new().def("a_(n+1)=3.7a_(n)(1-a_(n)),a_0=0.3").error("a_100000");
    assert!(said.contains("数値では決められません"), "{said}");
}

/// 命令の列にできない規則（中に Σ のある漸化式）も、前から順に求める: a_{n+1} = −(a_n + a_{n−1}) は 1, 2, −3 の周期 3。11000 = 3·3666 + 2
#[test]
fn far_terms_with_a_sum_in_the_rule() {
    pairs(&[("a_(n+1)=-@sum(k,0,1) a_(n-k),a_0=1,a_1=2", "abs(a_11000+3)<1/4", "abs(a_11001+3)<1/4")]);
}

/// 遠い項の行に、式と違う値を書いた行は偽（1 だけ違う整数も）
#[test]
fn far_terms_with_a_written_value() {
    mesh::set_fixed_timing(true);
    let s = rows::Sets::new().def("b_(n+1)=b_(n)+n,b_0=0");
    let said = |row: &str| s.read(row).unwrap();
    assert!(said("b_100000=4999950000").contains("成り立つ（真）"), "{}", said("b_100000=4999950000"));
    assert!(said("b_100000=4999950001").contains("成り立たない（偽）"), "{}", said("b_100000=4999950001"));
}

// ---------------------------------------------------------------- 大きい行列

#[test]
fn matrices_larger_than_64() {
    let m = "M= @matrixof(i,1,100;j,1,100)(min(i,j))";
    pairs(&[
        // min(i,j) = L Lᵀ（L は 1 の下三角）なので行列式は 1、トレースは Σ i = 5050
        (m, " @det (M)=1", " @det (M)=2"),
        (m, " @tr (M)=5050", " @tr (M)=5051"),
        // 逆行列は 2 と −1 の 3 重対角（右下だけ 1）
        (m, "M M^(-1)=I_100", "M M=I_100"),
        // i + j の階数は 2
        ("N= @matrixof(i,1,80;j,1,80)(i+j)", " @rank (N)=2", " @rank (N)=3"),
        // スライダーの入る 70×70: det(M + a·11ᵀ) = 1 + a·1ᵀM⁻¹1 = 1 + a
        ("$a=0.5 ; K= @matrixof(i,1,70;j,1,70)(min(i,j)+a)", "abs( @det (K)-1.5)<10^(-9)", "abs( @det (K)-1.6)<10^(-9)"),
        // スライダーの入る 7×7（前は 6×6 まで）: 対角が 1 + a、ほかが a の行列式は 1 + 7a
        ("$a=2 ; K= @matrixof(i,1,7;j,1,7)(a+@cases(1,i=j;0))", " @det (K)=15", " @det (K)=14"),
    ]);
}

// ---------------------------------------------------------------- 多い合併・共通部分

#[test]
fn unions_of_300() {
    mesh::set_fixed_timing(true);
    let s = rows::Sets::new().half(6.0);
    // 半径 k/100 の円板 300 枚の合併は、半径 3 の円板。中心のずれた円板の合併は、両端の点で見る
    s.member("@bigcup(k; 1<=k<=300) ⦃(x,y)∣x^(2)+y^(2)<=(k/100)^(2)⦄", &[(0.0, 2.9), (-2.0, 2.0)], &[(0.0, 3.1), (2.5, 2.5)]);
    s.member("@bigcup(k; 1<=k<=300) ⦃(x,y)∣(x-k/60)^(2)+y^(2)<=1/100⦄", &[(0.02, 0.0), (5.0, 0.05), (2.5, -0.09)], &[(-0.2, 0.0), (5.2, 0.0), (2.5, 0.2)]);
    // 半平面 x ≤ k/100 の共通部分は x ≤ 1/100
    s.member("@bigcap(k; 1<=k<=300) ⦃(x,y)∣x<=k/100⦄", &[(0.0, 1.0), (-3.0, 0.0)], &[(0.02, 0.0), (2.0, 1.0)]);
}

// ---------------------------------------------------------------- 入れ子の和

#[test]
fn triangular_sums_with_a_coordinate() {
    // f(0) = Σ_{i≤300} i = 45150、g(0) = Σ_{i≤300} i/i² = H_300
    let f = "f(x)= @sum(i,1,300) @sum(j,1,i) cos (j x)";
    let g = "g(x)= @sum(i,1,300) @sum(j,1,i) cos (j x)/i^(2)";
    pairs(&[
        (f, "f(0)=45150", "f(0)=45151"),
        // f(π) = Σ_i Σ_{j≤i} (−1)^j = −（奇数の i の数）= −150
        (f, "abs(f(pi)+150)<10^(-3)", "abs(f(pi)+149)<10^(-3)"),
        (g, "abs(g(0)- @sum(i,1,300) 1/i)<10^(-3)", "abs(g(0)- @sum(i,1,299) 1/i)<10^(-3)"),
    ]);
}

fn curve(defs: &str, row: &str, names: &str, values: &[f64]) -> MeshResult {
    definitions(&format!("{defs}\n{row}"));
    let view = [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0];
    plot(row, &view, 40, 24, "t", &[0.0, 5.0], names, values, "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
        .unwrap_or_else(|_| panic!("{row} が描けない"))
}

/// 文と、頂点・線・値のビット
fn bits(mut m: MeshResult) -> (String, Vec<u32>) {
    let lists = [m.take_outline(), m.take_outline_dashed(), m.take_holes(), m.take_extra(), m.take_scene_data()];
    let values = m.values().into_iter().flat_map(|v| [v.to_bits() as u32, (v.to_bits() >> 32) as u32]);
    (m.kind(), m.positions().iter().chain(lists.iter().flatten()).map(|v| v.to_bits()).chain(m.indices()).chain(values).collect())
}

/// 時間で区切っても、続けると、区切らずに計算したものと同じになる
#[test]
fn cut_work_ends_with_the_same_bits() {
    let cases = [
        // 点の途中まで
        (4.0, "", "y= @sum(i,1,150) @sum(j,1,i) cos (j x)/i^(2)"),
        // 進めている途中の項は、値としても図としても見せない
        (40.0, "h_(n+1)=h_(n)+1/(n+1),h_0=0", "h_3000000"),
        (40.0, "h_(n+1)=h_(n)+1/(n+1),h_0=0", "y=h_3000000-x"),
    ];
    for (step, defs, row) in cases {
        mesh::set_fixed_timing(true);
        let whole = bits(curve(defs, row, "", &[]));
        mesh::set_fixed_timing(false);
        timing::forget_all();
        // 見るたびに `step` ミリ秒進む時計（区切りは 250 ms）
        let (first, last, calls) = timing::with_test_clock(step, || {
            let first = curve(defs, row, "", &[]);
            let (said, kind) = (first.unfinished(), first.kind());
            let (mut last, mut calls) = (first, 1);
            while !last.unfinished().is_empty() {
                last = curve(defs, row, "", &[]);
                calls += 1;
                assert!(calls < 10_000, "{row}: 終わらない");
            }
            ((said, kind), last, calls)
        });
        assert!(calls > 1 && !first.0.is_empty(), "{row}: 区切られていない");
        // 途中の頼みは、もっともらしい図・値を返さない
        assert!(first.1.starts_with("計算中（"), "{row}: {}", first.1);
        // 描く細かさは時計でも変わるので、終わった後に、覚えた値のまま時計を止めて描き直して比べる
        mesh::set_fixed_timing(true);
        let again = bits(curve(defs, row, "", &[]));
        assert_eq!(bits(last).0, whole.0, "{row}");
        assert!(again == whole, "{row}: 区切った後のビットが違う");
    }
    mesh::set_fixed_timing(true);
}

// ---------------------------------------------------------------- 行の多い一覧

/// 関係の無い定義 200 行（曲線・点・集合・それらを使う行）
fn others() -> String {
    (1..=50).map(|k| format!("f_{k}(x)=sin({k}x)/{k} ; p_{k}=({k}/10,cos({k})) ; A_{k}=⦃(x,y)∣x^(2)+y^(2)<={k}/9⦄ ; q_{k}=(p_{}+p_{k})/2", (k - 1).max(1))).collect::<Vec<_>>().join(" ; ")
}

/// 一覧の中の真偽は、関係の無い行があっても同じ
#[test]
fn long_lists_give_the_same_answers() {
    let list = others();
    let with = |defs: &str| format!("{list} ; {defs}");
    let (a, b, c, d, e) = (with("h(x)=2x+1"), with("$a=3 ; h(x)=a x ; g(x)=h(h(x))"), with("B=A_9∩A_4"), with("C=A_9∪⦃(5,5)⦄"), with("s_(n+1)=s_(n)+2,s_0=1"));
    pairs(&[
        (&a, "h(3)=7", "h(3)=8"),
        // (3·3)x = 9x
        (&b, "g(2)=18", "g(2)=12"),
        // 合併は半径 1 と 2/3 の円板の小さい方
        (&c, "(0.5,0)∈B", "(0.8,0)∈B"),
        (&d, "(5,5)∈C", "(5,4)∈C"),
        (&e, "abs(s_10-21)<1/4", "abs(s_10-20)<1/4"),
        // 番号を決めない使い方は、並びの全部を使う
        (&list, "f_2(0)=0", "f_2(0)=1"),
        (&list, "(1,cos(10))=p_10", "(1,cos(9))=p_10"),
    ]);
}

/// 関係の無い定義を外して読んでも、外さずに読んでも、同じ図・同じ文・同じ「使った名前」
#[test]
fn leaving_out_rows_changes_nothing() {
    mesh::set_fixed_timing(true);
    let list = others().replace(" ; ", "\n");
    let rows = [
        ("", "y=f_3(x)+a"),
        ("h(x)=f_1(x)+f_2(x)", "y=h(x)"),
        ("", "A_9∖A_4"),
        ("", "q_7"),
        ("", "x^(2)+y^(2)=a"),
        ("L=⦃p_1,p_2,p_3⦄", "L∪⦃p_4⦄"),
        ("a_(n+1)=a_(n)/2+1,a_0=1", "y=a_5 x"),
        ("m(t)=(cos t,sin t)", "m(t)"),
        ("X∼@N(0,1)", "y=f_4(x)"),
        ("F(x)=@int(t,0,x) f_2(t)\nF(0)=0", "y=F(x)"),
        ("", "f_7(x)=sin(7x)/7"),
        ("", "[p_1,p_5]"),
    ];
    for (defs, row) in rows {
        let defs = format!("{list}\n{defs}");
        let draw = |whole: bool| {
            needed_rows::set_whole(whole);
            let m = curve(&defs, row, "a", &[0.7, 0.0]);
            (m.used_params(), m.used_defs(), bits(m))
        };
        let (all, few) = (draw(true), draw(false));
        needed_rows::set_whole(false);
        assert!(all.0 == few.0 && all.2 == few.2, "{row}: {:?} / {:?}", (&all.0, &all.2 .0), (&few.0, &few.2 .0));
        // 全部を読むと、関係の無い点の行 q_7=(p_6+p_7)/2 も「使った」に入っていた
        let names: Vec<&str> = all.1.split(',').collect();
        assert!(few.1.split(',').filter(|n| !n.is_empty()).all(|n| names.contains(&n)), "{row}: {} / {}", few.1, all.1);
    }
}
