//! ベクトルの微分方程式（`core/src/vector_ode.rs`）: 一覧の全部の行を渡した形で、正しい主張と間違った主張を対にして確かめる
#[path = "common/view.rs"]
mod view;
use graph_core::scene::{Role, Scene, Target};
use view::Sheet;

type Case<'a> = (&'a [&'a str], &'a [(&'a str, f64)], &'a [(&'a str, &'a str)]);

fn sheet(rows: &[&str], params: &[(&str, f64)]) -> Sheet {
    params.iter().fold(Sheet::new(rows).set("line", true), |s, (n, v)| s.param(n, *v))
}

/// 一覧 `rows` の下に 1 行足したときの、その行の種類の文
fn ask(rows: &[&str], params: &[(&str, f64)], row: &str) -> String {
    let all: Vec<&str> = rows.iter().copied().chain([row]).collect();
    sheet(&all, params).kind(rows.len())
}

fn pairs(cases: &[Case]) {
    for (rows, params, claims) in cases {
        for (right, wrong) in *claims {
            let (a, b) = (ask(rows, params, right), ask(rows, params, wrong));
            assert!(a.starts_with("成り立つ（真）"), "{rows:?} {right}: {a}");
            assert!(b.starts_with("成り立たない（偽）"), "{rows:?} {wrong}: {b}");
        }
    }
}

/// 書き方・行の分け方を変えても同じ答え
#[test]
fn the_same_equation_in_different_spellings() {
    let claims: &[(&str, &str)] = &[
        ("{vec_r} ( pi )=(-1,0)", "{vec_r} ( pi )=(1,0)"),
        ("abs( {vec_r} (t))=1", "abs( {vec_r} (t))=2"),
        ("abs( {vec_r} )=1", "abs( {vec_r} )=2"),
        ("{vec_r} (t)=( cos t, sin t)", "{vec_r} (t)=( sin t, cos t)"),
        ("{vec_r} (t)* {vec_r} '(t)=0", "{vec_r} (t)* {vec_r} '(t)=1"),
        ("{vec_r} ''(t)=- {vec_r} (t)", "{vec_r} ''(t)= {vec_r} (t)"),
        ("r_1(t)= cos t", "r_2(t)= cos t"),
    ];
    let start = "{vec_r} (0)=(1,0)";
    for equation in [
        "{vec_r} '(t)=(- sin t, cos t)",
        "{vec_r} '=(- sin t, cos t)",
        "((d {vec_r})/(dt))=(- sin t, cos t)",
        "((d {vec_r} (t))/(dt))=(- sin t, cos t)",
        "@diff(t) {vec_r} (t)=(- sin t, cos t)",
        "{vec_r} '(t)= ⟦- sin t;cos t⟧",
    ] {
        pairs(&[(&[equation, start], &[], claims), (&[&format!("{equation}, {start}")], &[], claims), (&[start, equation], &[], claims)]);
    }
    // 細字の名前
    let plain: &[(&str, &str)] = &[("r( pi )=(-1,0)", "r( pi )=(1,0)"), ("abs(r(t))=1", "abs(r(t))=2"), ("r(t)=( cos t, sin t)", "r(t)=( cos t, cos t)"), ("r_1( pi )=-1", "r_2( pi )=-1")];
    pairs(&[(&["r'(t)=(- sin t, cos t)", "r(0)=(1,0)"], &[], plain)]);
}

/// 右辺が時間だけの方程式。名前・次元・数・初めの時刻を変えて
#[test]
fn right_sides_in_time_only() {
    pairs(&[
        (&["((d {vec_r})/(dt))=(1,2t,3t^(2))", "{vec_r} (0)= 0"], &[], &[("{vec_r} (2)=(2,4,8)", "{vec_r} (2)=(2,4,9)"), ("{vec_r} (t)=(t,t^(2),t^(3))", "{vec_r} (t)=(t,t^(2),t)")]),
        (&["((d {vec_p})/(ds))=(1,2s)", "{vec_p} (1)=(1,1)"], &[], &[("{vec_p} (3)=(3,9)", "{vec_p} (3)=(3,8)"), ("{vec_p} (s)=(s,s^(2))", "{vec_p} (s)=(s,s)")]),
        (&["{vec_r} ''(t)=(0,-g)", "{vec_r} (0)=(0,0)", "{vec_r} '(0)=(1,2)"], &[("g", 9.8)], &[("{vec_r} (t)=(t,2t-((1)/(2))gt^(2))", "{vec_r} (t)=(t,2t-gt^(2))"), ("{vec_r} '(t)=(1,2-gt)", "{vec_r} '(t)=(1,2-t)")]),
        (
            &["{vec_r} ''= {vec_a}", "{vec_a} =(0,0,-2)", "{vec_r} (0)= {vec_r}_0", "{vec_r} '(0)= {vec_v}_0", "{vec_r}_0=(0,0,1)", "{vec_v}_0=(1,0,0)"],
            &[],
            &[("{vec_r} (1)=(1,0,0)", "{vec_r} (1)=(1,0,1)"), ("{vec_r} (t)= {vec_r}_0+ {vec_v}_0t+((1)/(2)) {vec_a} t^(2)", "{vec_r} (t)= {vec_r}_0+ {vec_v}_0t+ {vec_a} t^(2)")],
        ),
        // 2 つの時刻の条件
        (&["{vec_r} ''(t)=(0,-10)", "{vec_r} (0)=(0,0)", "{vec_r} (1)=(3,1)"], &[], &[("{vec_r} '(0)=(3,6)", "{vec_r} '(0)=(3,5)")]),
        (&["((d {vec_L})/(dt))= 0", "{vec_L} (0)=(0,0,2)"], &[], &[("{vec_L} (5)=(0,0,2)", "{vec_L} (5)=(0,0,1)")]),
    ]);
}

/// 右辺に未知のベクトルのある、線形の方程式
#[test]
fn linear_equations() {
    let turn = "B= ⟦0,-1;1,0⟧";
    let four = "B= ⟦0,1,0,0;-1,0,0,0;0,0,0,2;0,0,-2,0⟧";
    pairs(&[
        (&["u'(t)=Bu(t)", turn, "u(0)=(1,0)"], &[], &[("u(t)=( cos t, sin t)", "u(t)=( sin t, cos t)"), ("abs(u(t))=1", "abs(u(t))=2"), ("u( pi )=(-1,0)", "u( pi )=(1,0)")]),
        (&["{vec_x} '=A {vec_x} + {vec_b}", "A= ⟦0,1;-1,0⟧", "{vec_b} =(0,1)", "{vec_x} (0)=(0,0)"], &[], &[("{vec_x} (t)=(1- cos t, sin t)", "{vec_x} (t)=(1+ cos t, sin t)")]),
        (&["u'(t)=Bu(t)", four, "u(0)=(1,0,1,0)"], &[], &[("u( pi )=(-1,0,1,0)", "u( pi )=(-1,0,1,1)"), ("abs(u(t))= sqrt(2)", "abs(u(t))=2")]),
        (&["{vec_v} '= {vec_v} × {vec_B}", "{vec_B} =(0,0,1)", "{vec_v} (0)=(1,0,2)"], &[], &[("{vec_v} (t)=( cos t,- sin t,2)", "{vec_v} (t)=( cos t, sin t,2)"), ("abs( {vec_v} (t))= sqrt(5)", "abs( {vec_v} (t))=5"), ("{vec_v} (t)* {vec_B} =2", "{vec_v} (t)* {vec_B} =1")]),
        (&["{vec_r} ''=-k {vec_r} -c {vec_r} '", "{vec_r} (0)=(1,0)", "{vec_r} '(0)=(0,2)"], &[("k", 5.0), ("c", 2.0)], &[("{vec_r} (t)=e^(-t)( cos 2t+((1)/(2)) sin 2t, sin 2t)", "{vec_r} (t)=e^(-t)( cos 2t, sin 2t)")]),
        (&["m {vec_r} ''=-k {vec_r}", "{vec_r} (0)=(3,0)", "{vec_r} '(0)=(0,0)"], &[("m", 2.0), ("k", 8.0)], &[("{vec_r} (t)=(3 cos 2t,0)", "{vec_r} (t)=(3 cos t,0)")]),
        (&["{vec_q} ''+4 {vec_q} = 0", "{vec_q} (0)=(0,1,0)", "{vec_q} '(0)=(2,0,0)"], &[], &[("{vec_q} (t)=( sin 2t, cos 2t,0)", "{vec_q} (t)=( cos 2t, sin 2t,0)"), ("{vec_q} × {vec_q} '=(0,0,-2)", "{vec_q} × {vec_q} '=(0,0,2)")]),
        (&["{vec_u} '= {vec_u}", "{vec_u} (0)=(1,2,3,4,5)"], &[], &[("{vec_u} ( ln 2)=(2,4,6,8,10)", "{vec_u} ( ln 2)=(2,4,6,8,1)")]),
        // 使い合う 2 本
        (&["{vec_r} '= {vec_v}", "{vec_v} '=- {vec_r}", "{vec_r} (0)=(1,0)", "{vec_v} (0)=(0,1)"], &[], &[("{vec_r} * {vec_v} =0", "{vec_r} * {vec_v} =1"), ("{vec_v} ( pi )=(0,-1)", "{vec_v} ( pi )=(0,1)")]),
    ]);
}

/// 式で解けない方程式: 保存量・円軌道は厳密に、ほかの値は近似
#[test]
fn central_forces() {
    let kepler = "{vec_r} ''=-(({vec_r})/(abs( {vec_r} )^(3)))";
    let (turning, energy) = ("@diff(t) ( {vec_r} × {vec_r} ')= 0", "@diff(t) (((1)/(2)) abs( {vec_r} ')^(2)-((1)/(abs( {vec_r} ))))=0");
    let wrong = "@diff(t) (((1)/(2)) abs( {vec_r} ')^(2)+((1)/(abs( {vec_r} ))))=0";
    pairs(&[
        (&[kepler, "{vec_r} (0)=(1,0)", "{vec_r} '(0)=(0,1)"], &[], &[("abs( {vec_r} (t))=1", "abs( {vec_r} (t))=2"), ("{vec_r} ( pi )=(-1,0)", "{vec_r} ( pi )=(1,0)"), (turning, "@diff(t) ( {vec_r} * {vec_r} ')=1")]),
        (
            &["{vec_r} ''=-(({vec_r})/(@norm({vec_r}) ^(3)))", "{vec_r} (0)=(1,0,0)", "{vec_r} '(0)=(0,1.2,0)"],
            &[],
            &[
                (turning, "@diff(t) ( {vec_r} × {vec_r} ')=(0,0,1)"),
                (energy, wrong),
                ("((1)/(2)) abs( {vec_r} '(t))^(2)-((1)/(abs( {vec_r} (t))))=-0.28", "((1)/(2)) abs( {vec_r} '(t))^(2)-((1)/(abs( {vec_r} (t))))=-0.27"),
                ("{vec_r} (t)× {vec_r} '(t)=(0,0,1.2)", "{vec_r} (t)× {vec_r} '(t)=(0,0,1)"),
            ],
        ),
        (
            &["{vec_r} ''=- {vec_r} abs( {vec_r} )^(2)", "{vec_r} (0)=(2,0)", "{vec_r} '(0)=(0,1)", "E(t)=((1)/(2)) abs( {vec_r} '(t))^(2)+((1)/(4)) abs( {vec_r} (t))^(4)", "{vec_L} = {vec_r} × {vec_r} '"],
            &[],
            &[("E'(t)=0", "E'(t)=1"), ("E(t)=((9)/(2))", "E(t)=4"), ("((d {vec_L})/(dt))=0", "{vec_r} (t)* {vec_r} '(t)=0"), ("E(5)=((9)/(2))", "E(5)=4")],
        ),
    ]);
    let rows = [kepler, "{vec_r} (0)=(1,0)", "{vec_r} '(0)=(0,1.2)"];
    // 近似の値。別の方法（周期 2π a^{3/2}、a = 1/(2 − 1.44)）で確かめた、1 周した後の点
    let k = ask(&rows, &[], "{vec_r} (2 pi (2-1.44)^(-3/2))");
    assert!(k.contains("約 (1, 0)"), "{k}");
    // 示せない等式は、決めない
    let k = ask(&rows, &[], "abs( {vec_r} (t))<=3");
    assert!(k.starts_with("真か偽か、この方法では決められません"), "{k}");
    // 右辺の値がなくなる所の先
    let falling = [kepler, "{vec_r} (0)=(1,0)", "{vec_r} '(0)=(0,0)"];
    let e = sheet(&[falling[0], falling[1], falling[2], "{vec_r} (5)=(0,0)"], &[]).error(3);
    assert!(e.contains("値は決められません"), "{e}");
}

/// 条件が足りないときは、積分定数がベクトルであることを言い、解の値を言わない
#[test]
fn missing_conditions() {
    let s = sheet(&["{vec_r} '(t)=(1,2t)"], &[]).scene(0);
    assert!(s.notes.iter().any(|n| n.contains("積分定数はベクトル C = (C₁, C₂)")), "{:?}", s.notes);
    let s = sheet(&["{vec_r} ''(t)=(0,-1)"], &[]).scene(0);
    assert!(s.notes.iter().any(|n| n.contains("2 個のベクトル")), "{:?}", s.notes);
    let e = sheet(&["{vec_r} ''=- {vec_r}", "{vec_r} (0)=(1,0)", "{vec_r} (1)=(1,1)", "{vec_r} (2)=(0,0)"], &[]);
    // 2 点の値で 1 つに決まる（sin 1 ≠ 0）ので、3 つ目は主張
    assert!(e.kind(3).starts_with("成り立たない（偽）"), "{}", e.kind(3));
    let e = sheet(&["{vec_r} ''=- {vec_r}", "{vec_r} (0)=(1,0)", "{vec_r} (t)*(0,1)=0"], &[]).kind(2);
    assert!(e.starts_with("真か偽か、この方法では決められません") && e.contains("条件 r′(0) を足す"), "{e}");
    let e = sheet(&["{vec_r} ''=- {vec_r}", "{vec_r} (0)=(1,0)", "{vec_r} (1)"], &[]).error(2);
    assert!(e.contains("条件 r′(0) を足してください"), "{e}");
}

/// 決まった関数・数の方程式・行列の方程式は、今までのまま
#[test]
fn other_rows_stay() {
    pairs(&[
        (&["{vec_r} (t)=( cos t, sin t)"], &[], &[("{vec_r} '(t)=(- sin t, cos t)", "{vec_r} '(t)=( sin t, cos t)"), ("{vec_r} ''(t)=- {vec_r} (t)", "{vec_r} ''(t)= {vec_r} (t)")]),
        (&["u'=-u", "u(0)=1"], &[], &[("u(1)=((1)/(e))", "u(1)=1")]),
        (&["w'(t)=((1)/(1+t))", "w(0)=0"], &[], &[("w(1)= ln 2", "w(1)=1")]),
    ]);
    let k = sheet(&["U'=AU", "A= ⟦0,1;-1,0⟧"], &[]).kind(0);
    assert!(k.starts_with("U の定義（U′ = A(t)U の解"), "{k}");
}

/// 誤りの文は、直し方を言う
#[test]
fn errors_say_what_to_write() {
    let e = sheet(&["{vec_r} '=(1,2,3)", "{vec_r} (0)=(0,0)"], &[]).error(0);
    assert!(e.contains("成分の数が合いません") && e.contains("2 成分") && e.contains("3 成分"), "{e}");
    let e = sheet(&["{vec_r} ''= {vec_F}", "{vec_r} (0)=(1,0)"], &[]).error(0);
    assert!(e.contains("ベクトル F の値が決まっていません"), "{e}");
    let e = sheet(&["{vec_r} '=(1,q)"], &[]).error(0);
    assert!(e.starts_with("変数 'q' はここでは使えません"), "{e}");
    // 条件の中の決めていない文字（画面は、この文でスライダーを待つか、足すボタンを出す）
    let e = sheet(&["{vec_r} ''=- {vec_r}", "{vec_r} (0)=(1,0)", "{vec_r} '(0)=(0,s)"], &[]).error(0);
    assert!(e.starts_with("変数 's' はここでは使えません"), "{e}");
    let e = sheet(&["{vec_r} '(t)=(((1)/(t)),1)", "{vec_r} (1)=(0,1)", "{vec_r} (-1)=(0,-1)"], &[]).error(2);
    assert!(e.contains("続きません"), "{e}");
}

fn arrows(s: &Scene) -> usize {
    s.arrows.iter().filter(|a| a.role == Role::Main).count()
}

/// 図: 軌道・動く点・時間のグラフ・速度と加速度の矢印
#[test]
fn pictures() {
    let rows = ["{vec_r} ''=(0,-1)", "{vec_r} (0)=(0,0)", "{vec_r} '(0)=(2,3)"];
    let s = sheet(&rows, &[]).scene(0);
    assert!(s.kind.starts_with("ベクトルの微分方程式: r は 2 成分、2 階"), "{}", s.kind);
    assert_eq!((s.lines.len(), arrows(&s), s.graphs.len()), (1, 1, 1));
    let frames = s.frames.as_ref().expect("▶ が無い");
    let track = frames.tracks.iter().find(|t| t.target == Target::Arrows).expect("矢印が動かない");
    assert_eq!(track.data.len(), 6 * frames.times.len());
    // 初めの速度の矢印は、(2, 3) の向き
    let d = [track.data[3] - track.data[0], track.data[4] - track.data[1]];
    assert!((d[0] * 3.0 - d[1] * 2.0).abs() < 1e-6 && d[0] > 0.0, "{d:?}");
    let s = sheet(&rows, &[]).set("acceleration", true).scene(0);
    assert_eq!(arrows(&s), 2);
    let s = sheet(&rows, &[]).set("velocity", false).scene(0);
    assert_eq!(arrows(&s), 0);
    // 4 成分は射影
    let s = sheet(&["u'(t)=Bu(t)", "B= ⟦0,1,0,0;-1,0,0,0;0,0,0,2;0,0,-2,0⟧", "u(0)=(1,0,1,0)"], &[]).scene(0);
    assert!(s.notes.iter().any(|n| n.contains("射影")), "{:?}", s.notes);
}

/// 式で書ける解は、厳密値の欄に出る
#[test]
fn exact_solutions() {
    let latex = |rows: &[&str]| {
        let mut own = [rows[0].to_string()];
        let params = graph_core::eval::Params::new();
        let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap();
        graph_core::exact::evaluate(&own[0], &params).latex
    };
    let l = latex(&["{vec_r} '(t)=(- sin t, cos t)", "{vec_r} (0)=(1,0)"]);
    assert_eq!(l, "\\mathbf{r}(t)=\\left(\\cos t,\\ \\sin t\\right)");
    let l = latex(&["{vec_r} ''(t)=(0,-2)"]);
    assert!(l.contains("\\mathbf{C}_{1}") && l.contains("\\mathbf{C}_{2}") && l.contains("-t^{2}"), "{l}");
}

/// スライダーを動かしても、注の数が変わらない（下の行が動かない）
#[test]
fn notes_keep_their_number() {
    let count = |g: f64| sheet(&["{vec_r} ''=(0,-g)-k {vec_r} '", "{vec_r} (0)=(0,0)", "{vec_r} '(0)=(2,2)"], &[("g", g), ("k", 0.3)]).scene(0).notes.len();
    assert_eq!(count(0.7), count(1.9));
    // 円になる s = 1 だけ式で解けても、同じ数
    let kepler = |s: f64| sheet(&["{vec_r} ''=-(({vec_r})/(abs( {vec_r} )^(3)))", "{vec_r} (0)=(1,0)", "{vec_r} '(0)=(0,s)"], &[("s", s)]).scene(0).notes.len();
    assert_eq!(kepler(1.0), kepler(1.2));
}

/// 時刻の書き方: 文字の入った時刻・スライダーの t・別の文字
#[test]
fn times_in_the_argument() {
    let swing: &[&str] = &["{vec_r} ''=- {vec_r}", "{vec_r} (0)= 0", "{vec_r} '(0)=(1,0)"];
    pairs(&[
        (swing, &[], &[("{vec_r} (t)= {vec_r} (t+2 pi )", "{vec_r} (t)= {vec_r} (t+ pi )"), ("{vec_r} (-t)=- {vec_r} (t)", "{vec_r} (-t)= {vec_r} (t)"), ("{vec_r} (2t)=( sin 2t,0)", "{vec_r} (2t)=(2 sin t,0)")]),
        // t がスライダーなら、その時刻の値
        (&["{vec_r} '(t)=(1,2t)", "{vec_r} (0)=(0,0)"], &[("t", 2.0)], &[("{vec_r} (t)=(2,4)", "{vec_r} (t)=(2,5)"), ("{vec_r} (3)=(3,9)", "{vec_r} (3)=(3,8)")]),
    ]);
}

/// 番号の付いたベクトル・2 つの方程式・単位ベクトル・山括弧・太字のギリシャ文字
#[test]
fn textbook_notations() {
    let two: &[&str] = &[
        "{vec_r}_1''=(({vec_r}_2- {vec_r}_1)/(abs( {vec_r}_2- {vec_r}_1)^(3)))",
        "{vec_r}_2''=(({vec_r}_1- {vec_r}_2)/(abs( {vec_r}_1- {vec_r}_2)^(3)))",
        "{vec_r}_1(0)=(1,0)",
        "{vec_r}_2(0)=(-1,0)",
        "{vec_r}_1'(0)=(0,((1)/(2)))",
        "{vec_r}_2'(0)=(0,-((1)/(2)))",
    ];
    pairs(&[
        (two, &[], &[("{vec_r}_1'(t)+ {vec_r}_2'(t)=0", "{vec_r}_1'(t)+ {vec_r}_2'(t)=(1,0)"), ("{vec_r}_1+ {vec_r}_2=0", "{vec_r}_1- {vec_r}_2=0"), ("abs( {vec_r}_1- {vec_r}_2)=2", "abs( {vec_r}_1- {vec_r}_2)=1")]),
        // 同じ一覧に r の方程式もあるとき（番号つきの条件の値がベクトルなので、成分ではない）
        (&[two[0], two[1], two[2], two[3], two[4], two[5], "{vec_r} '=(1,0)", "{vec_r} (0)=(0,0)"], &[], &[("{vec_r}_1+ {vec_r}_2=0", "{vec_r}_1- {vec_r}_2=0"), ("{vec_r} (2)=(2,0)", "{vec_r} (2)=(1,0)")]),
        (&["{vec_r} '(t)=(1,1)", "{vec_r} (0)=(0,0)", "{vec_p} '(t)=(2,-1)", "{vec_p} (0)=(-1,2)"], &[], &[("{vec_r} (1)= {vec_p} (1)", "{vec_r} (2)= {vec_p} (2)"), ("{vec_r} '(t)* {vec_p} '(t)=1", "{vec_r} '(t)* {vec_p} '(t)=2")]),
        (&["{vec_r} '(t)=- sin t {vec_i} + cos t {vec_j}", "{vec_r} (0)= {vec_i}"], &[], &[("{vec_r} ( pi )=- {vec_i}", "{vec_r} ( pi )= {vec_j}")]),
        (&["{vec_r} '(t)= @dot(1,2t)", "{vec_r} (0)= @dot(0,1)"], &[], &[("{vec_r} (2)= @dot(2,5)", "{vec_r} (2)= @dot(2,4)")]),
        (&["{vec_r} '= {vec_omega} × {vec_r}", "{vec_omega} =(0,0,2)", "{vec_r} (0)=(1,0,3)"], &[], &[("{vec_r} (t)=( cos 2t, sin 2t,3)", "{vec_r} (t)=( cos t, sin t,3)"), ("@diff(t) abs( {vec_r} )^(2)=0", "@diff(t) abs( {vec_r} )^(2)=1")]),
        (&["{vec_r} ''=(({vec_F})/(m))", "{vec_F} =(0,-mg)", "{vec_r} (0)=(0,0)", "{vec_r} '(0)=(1,0)"], &[("m", 2.0), ("g", 10.0)], &[("{vec_r} (1)=(1,-5)", "{vec_r} (1)=(1,-10)")]),
        // t を書かない量
        (&["{vec_r} ''=- {vec_r}", "{vec_r} (0)=(1,0)", "{vec_r} '(0)=(0,1)", "E=((1)/(2)) abs( {vec_r} ')^(2)+((1)/(2)) abs( {vec_r} )^(2)"], &[], &[("E=1", "E=2")]),
        // 太字のベクトルに番号を付けた名前だけの行
        (&["{vec_v}_1=(1,2)", "{vec_v}_2=(3,4)"], &[], &[("{vec_v}_1* {vec_v}_2=11", "{vec_v}_1* {vec_v}_2=10")]),
    ]);
}

/// 条件が無くても、どの解でも成り立つ保存則は真。成り立つと示せないものは決めない
#[test]
fn laws_without_conditions() {
    let rows = ["{vec_r} ''=-k {vec_r}"];
    for law in ["@diff(t) ( {vec_r} × {vec_r} ')= 0", "@diff(t) (abs( {vec_r} ')^(2)+k abs( {vec_r} )^(2))=0", "@diff(t) abs( {vec_r} )^(2)=2 {vec_r} * {vec_r} '"] {
        let k = ask(&rows, &[("k", 2.0)], law);
        assert!(k.starts_with("成り立つ（真）"), "{law}: {k}");
    }
    let k = ask(&rows, &[("k", 2.0)], "@diff(t) abs( {vec_r} )^(2)=0");
    assert!(k.starts_with("真か偽か、この方法では決められません"), "{k}");
}

/// 途中で発散する解: 手前の値は近似、先の値は言わない
#[test]
fn solutions_that_blow_up() {
    let rows = ["{vec_r} '= abs( {vec_r} ) {vec_r}", "{vec_r} (0)=(1,0)"];
    let k = ask(&rows, &[], "{vec_r} (((1)/(2)))");
    assert!(k.contains("約 (2, 0)"), "{k}");
    let k = ask(&rows, &[], "{vec_r} (((1)/(2)))=(2,0)");
    assert!(k.starts_with("真か偽か、この方法では決められません"), "{k}");
    let e = sheet(&[rows[0], rows[1], "{vec_r} (2)"], &[]).error(2);
    assert!(e.contains("値は決められません"), "{e}");
    let e = sheet(&["m {vec_r} ''=(0,-1)", "{vec_r} (0)=(0,0)"], &[("m", 0.0)]).error(0);
    assert!(e.contains("係数が 0"), "{e}");
}

/// 値が行列の未知関数・導関数の組は、今までの読みのまま（条件の後ろに主張を書いても）
#[test]
fn matrix_unknowns_and_tuples_keep_their_reading() {
    let rows = |claim: &'static str| ["M= ⟦0,1;0,0⟧", "V'=MV,V(1)=I", claim];
    assert!(sheet(&rows("V(3)= ⟦1,2;0,1⟧"), &[]).kind(2).contains("成り立つ（真）"));
    assert!(sheet(&rows("V(3)= ⟦1,3;0,1⟧"), &[]).kind(2).contains("成り立たない（偽）"));
    assert!(sheet(&rows("V(3)= ⟦1,2;0,1⟧ V(1)"), &[]).kind(2).contains("成り立つ（真）"));
    let plain = sheet(&["x'=y, y'=-x"], &[]).kind(0);
    for row in ["(x',y')=(y,-x)", "⟦x';y'⟧ = ⟦0,1;-1,0⟧ ⟦x;y⟧"] {
        assert_eq!(sheet(&[row], &[]).kind(0), plain, "{row}");
    }
}

/// 方程式がまだ読めない一覧（スライダーができる前）でも、値の要る行は止まらずに誤りを言い、次に読む行の答えを変えない。
/// 文字の値によらず成り立つ保存則は、その文字のままで真と答える（textbook/motions.rs）
#[test]
fn rows_before_the_slider() {
    let equation = "{vec_r} ''=-(({vec_r})/(abs( {vec_r} )^(3))), {vec_r} (0)=(1,0), {vec_r} '(0)=(0,s)";
    for law in ["@diff(t) ( {vec_r} × {vec_r} ')=0", "@diff(t) abs( {vec_r} )^(2)=2 {vec_r} * {vec_r} '", "abs( {vec_r} (t))=1", "{vec_r} (1)"] {
        let e = sheet(&[equation, law], &[]);
        assert!(e.error(0).starts_with("変数 's' はここでは使えません"), "{}", e.error(0));
        if law.contains("@diff(") {
            assert!(e.kind(1).starts_with("成り立つ（真）"), "{law}: {}", e.kind(1));
        } else {
            assert!(e.error(1).starts_with("変数 's' はここでは使えません"), "{law}: {}", e.error(1));
        }
        assert!(sheet(&[equation, law], &[("s", 1.2)]).kind(0).starts_with("ベクトルの微分方程式"));
    }
    let e = sheet(&["{vec_r} ''=-q {vec_r}", "@diff(t) ( {vec_r} × {vec_r} ')=0"], &[]);
    assert!(e.kind(1).starts_with("成り立つ（真）"), "{}", e.kind(1));
}

/// 右辺が滑らかでなく、解が 1 つに決まらない方程式。$\mathbf r'=3|\mathbf r|^{2/3}\mathbf e_1$ は $\mathbf r=\mathbf 0$ と $(t^3,0)$ の両方が解
#[test]
fn solutions_that_branch() {
    for equation in ["{vec_r} '=3 abs( {vec_r} )^(2/3)(1,0)", "{vec_r} '= sqrt(abs( {vec_r} ))(1,0)"] {
        let e = sheet(&[equation, "{vec_r} (0)=(0,0)", "{vec_r} (1)"], &[]).error(2);
        assert!(e.contains("1 つに決まるとは限りません"), "{e}");
        let k = ask(&[equation, "{vec_r} (0)=(0,0)"], &[], "{vec_r} (t)=(1,0)");
        assert!(!k.starts_with("成り立つ") && !k.contains("条件で 1 つに決まる解です"), "{k}");
    }
    // 速さの 2 乗の抵抗は、止まった所でも滑らか
    let k = ask(&["{vec_v} '=(0,-1)- abs( {vec_v} ) {vec_v}", "{vec_v} (0)=(0,0)"], &[], "{vec_v} (1)");
    assert!(k.contains("約 (0, −0.761594)"), "{k}");
}

/// 途切れる解・負の時刻・絶対値: 符号と区間を取り違えない
#[test]
fn signs_and_gaps() {
    pairs(&[
        (&["{vec_r} '=(1,0)", "{vec_r} (0)=(0,0)"], &[], &[("abs( {vec_r} (t))= abs(t)", "abs( {vec_r} (t))=t")]),
        (&["{vec_r} '(t)=(((1)/(t)),1)", "{vec_r} (1)=(0,1)"], &[], &[("{vec_r} (t)=( ln t,t)", "{vec_r} (t)=( ln t,1)")]),
        (&["{vec_r} '(t)=(((1)/(t-1)),0)", "{vec_r} (0)=(0,0)"], &[], &[("{vec_r} (((1)/(2)))=(- ln 2,0)", "{vec_r} (((1)/(2)))=( ln 2,0)")]),
        (&["{vec_r} '(t)=( abs(t),1)", "{vec_r} (0)=(0,0)"], &[], &[("{vec_r} (-1)=(-((1)/(2)),-1)", "{vec_r} (-1)=(((1)/(2)),-1)")]),
    ]);
    for (equation, at) in [("{vec_r} '(t)=( tan t,1)", "{vec_r} (2)"), ("{vec_r} '(t)=(((1)/(t-1)),0)", "{vec_r} (3)"), ("{vec_r} '(t)=(((1)/((t-1)^(2))),0)", "{vec_r} (3)=(-((3)/(2)),0)")] {
        let e = sheet(&[equation, "{vec_r} (0)=(0,0)", at], &[]).error(2);
        assert!(e.contains("続きません"), "{equation}: {e}");
    }
}

/// $\mathbf x'=A\mathbf x$ は、条件を別の行に書いても、同じ行に書いたときと同じ流れの図
#[test]
fn linear_flows_keep_their_picture() {
    let a = "A= ⟦0,1;-1,0⟧";
    let same = sheet(&["{vec_x} '=A {vec_x} , {vec_x} (0)=(1,0)", a], &[]).kind(0);
    let apart = sheet(&["{vec_x} '=A {vec_x}", a, "{vec_x} (0)=(1,0)", "abs( {vec_x} (t))=1"], &[]);
    assert_eq!(apart.kind(0), same);
    assert!(same.starts_with("常微分方程式の解曲線"), "{same}");
    assert!(apart.kind(3).starts_with("成り立つ（真）"));
}
