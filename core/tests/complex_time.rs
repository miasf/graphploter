//! 複素の時間の微分方程式・動く経路・随伴族の曲面・複素ベクトルの回転の行（担当 xv4）。答えは手計算。
//! どの分野も、(1) 短い書き方、(2) 定義の式そのまま、(3) 名前・数を変えた例の 3 通りで、真の行と偽の行を対にする
#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn sheet(rows: &[&str]) -> Sheet {
    // `$s=0.3` はスライダー
    let plain: Vec<&str> = rows.iter().copied().filter(|r| !r.starts_with('$')).collect();
    rows.iter().filter_map(|r| r.strip_prefix('$')?.split_once('=')).fold(Sheet::new(&plain), |s, (n, v)| s.param(n, v.parse().unwrap()))
}

fn kind(rows: &[&str]) -> String {
    let n = rows.iter().filter(|r| !r.starts_with('$')).count();
    match sheet(rows).read(n - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

fn judged(truth: bool, rows: &[&str]) {
    let k = kind(rows);
    let want = if truth { "成り立つ（真）" } else { "成り立たない（偽）" };
    assert!(k.starts_with(want), "{rows:?}: {k}");
}

fn has(rows: &[&str], word: &str) {
    let k = kind(rows);
    assert!(k.contains(word), "{rows:?}: {k}（「{word}」が無い）");
}

const SQUARE: &str = "w'(t)=w(t)^(2), w(0)=1";
const ROOT: &str = "w'(t)=((1)/(2w(t))), w(0)=1";
/// 1 のまわりの上の半円・下の半円（どちらも 0 → 2）
const UP: &str = "C_1(s)=@cases(1-e^(-is),0<=s<=pi)";
const DOWN: &str = "C_2(s)=@cases(1-e^(is),0<=s<=pi)";
/// −1 のまわりを 1 周（0 から）
const TURN: &str = "C(s)=@cases(-1+e^(is),0<=s<=2pi)";

/// $\frac1{1-t}$ は、極 1 のどちら側を通っても同じ値
#[test]
fn a_pole_gives_one_value() {
    judged(true, &[SQUARE, UP, DOWN, "w(C_1(pi))=w(C_2(pi))"]);
    judged(true, &[SQUARE, UP, "w(C_1(pi))=-1"]);
    judged(false, &[SQUARE, UP, "w(C_1(pi))=1"]);
    judged(true, &[SQUARE, DOWN, "w の C_2 に沿った解析接続 = -1"]);
    judged(false, &[SQUARE, DOWN, "w の C_2 に沿った解析接続 = 1"]);
    // まっすぐ: w(i) = 1/(1−i)
    judged(true, &[SQUARE, "w(i)=((1+i)/(2))"]);
    judged(false, &[SQUARE, "w(i)=((1-i)/(2))"]);
    judged(true, &[SQUARE, "w'(i)=((i)/(2))"]);
    judged(false, &[SQUARE, "w'(i)=((1)/(2))"]);
    // 経路の途中まで: 1 − e^{−iπ/2} = 1 + i。1/(1 − (1+i)) = i
    judged(true, &[SQUARE, UP, "w(C_1(pi/2))=i"]);
    judged(false, &[SQUARE, UP, "w(C_1(pi/2))=-i"]);
}

/// 経路の上の方程式 $W'(s)=\gamma'(s)f(W)$ をそのまま書いた行
#[test]
fn the_equation_along_the_path() {
    judged(true, &["W'(s)=ie^(-is)W(s)^(2), W(0)=1", "W(pi)=-1"]);
    judged(false, &["W'(s)=ie^(-is)W(s)^(2), W(0)=1", "W(pi)=1"]);
    judged(true, &[UP, "W'(s)=C_1'(s)W(s)^(2), W(0)=1", "W(pi)=-1"]);
    judged(false, &[UP, "W'(s)=C_1'(s)W(s)^(2), W(0)=1", "W(pi)=2"]);
    judged(true, &[TURN, "W'(s)=((C'(s))/(2W(s))), W(0)=1", "W(2pi)=-1"]);
    judged(false, &[TURN, "W'(s)=((C'(s))/(2W(s))), W(0)=1", "W(2pi)=1"]);
}

/// $\sqrt{1+t}$ は 1 周で符号が変わり、$\frac1{1-t}$ は変わらない
#[test]
fn one_turn() {
    judged(true, &[ROOT, TURN, "w(C(2pi))=-1"]);
    judged(false, &[ROOT, TURN, "w(C(2pi))=1"]);
    judged(true, &[ROOT, TURN, "w(C(2pi))=-w(C(0))"]);
    judged(false, &[ROOT, TURN, "w(C(2pi))=w(C(0))"]);
    // 2 周で戻る
    let twice = "D(s)=@cases(-1+e^(is),0<=s<=4pi)";
    judged(true, &[ROOT, twice, "w(D(4pi))=1"]);
    judged(false, &[ROOT, twice, "w(D(2pi))=1"]);
    // 極 1 のまわりを 1 周
    let round = "C(s)=@cases(1-e^(is),0<=s<=2pi)";
    judged(true, &[SQUARE, round, "w(C(2pi))=w(C(0))"]);
    judged(false, &[SQUARE, round, "w(C(2pi))=-w(C(0))"]);
}

/// 名前・階数・右辺を変えた例
#[test]
fn other_equations() {
    // v = e^{t}
    judged(true, &["@diff(t) v=v, v(0)=1", "v(i pi)=-1"]);
    judged(false, &["@diff(t) v=v, v(0)=1", "v(i pi)=1"]);
    // tan i = i tanh 1
    judged(true, &["g'(t)=1+g(t)^(2), g(0)=0", "g(i)=i tanh(1)"]);
    judged(false, &["g'(t)=1+g(t)^(2), g(0)=0", "g(i)=tanh(1)"]);
    judged(true, &["w'=1+w^(2), w(0)=0", "C(s)=@cases(pi/2-(pi/2)e^(is),0<=s<=pi)", "w(C(pi))=0"]);
    judged(false, &["w'=1+w^(2), w(0)=0", "C(s)=@cases(pi/2-(pi/2)e^(is),0<=s<=pi)", "w(C(pi))=1"]);
    // cos i = cosh 1、(cos)′(i) = −sin i = −i sinh 1
    judged(true, &["w''=-w, w(0)=1, w'(0)=0", "w(i)=cosh(1)"]);
    judged(false, &["w''=-w, w(0)=1, w'(0)=0", "w(i)=cos(1)"]);
    judged(true, &["w''=-w, w(0)=1, w'(0)=0", "w'(i)=-i sinh(1)"]);
    // 条件を別の行に。a' = a³: 1/√(1−2t)、t = −3/2 で 1/2
    judged(true, &["a'(t)=a(t)^(3)", "a(0)=1", "a(-3/2)=1/2"]);
    judged(false, &["a'(t)=a(t)^(3)", "a(0)=1", "a(-3/2)=-1/2"]);
    // ∛(1+t): 1 周で e^{2πi/3} 倍
    judged(true, &["w'(t)=((1)/(3w(t)^(2))), w(0)=1", TURN, "w(C(2pi))=-1/2+(sqrt(3)/2)i"]);
    judged(false, &["w'(t)=((1)/(3w(t)^(2))), w(0)=1", TURN, "w(C(2pi))=1"]);
    // ln(1+t): 1 周で 2πi 増える
    judged(true, &["w'(t)=((1)/(1+t)), w(0)=0", TURN, "w(C(2pi))=2pi i"]);
    judged(false, &["w'(t)=((1)/(1+t)), w(0)=0", TURN, "w(C(2pi))=0"]);
}

/// $w'=f(t)$ の形は不定積分とも読めるが、複素数の時間・経路の値を聞く行では、初期条件つきの微分方程式
#[test]
fn equations_without_the_unknown() {
    for rows in [&["w'(t)=((1)/(1+t)), w(0)=0"][..], &["w'(t)=((1)/(1+t))", "w(0)=0"]] {
        let with = |r: &[&'static str]| [rows, r].concat();
        judged(true, &with(&["w(i)=ln(1+i)"]));
        judged(false, &with(&["w(i)=ln(1-i)"]));
        judged(false, &with(&["w(i)=((ln(2))/(2))"]));
        judged(true, &with(&["C(s)=@cases(-1+e^(is),0<=s<=pi/2)", "w(C(pi/2))=pi i/2"]));
        // 実数の時間の値は、今までどおり
        judged(true, &with(&["w(1)=ln(2)"]));
        judged(false, &with(&["w(1)=ln(3)"]));
    }
    // ∫ で書いた原始関数: 整式なら虚数でも同じ式、ln|1+x| は実数の区間だけ
    judged(true, &["F(x)=@int(x)(x^(2))", "F(0)=0", "F(i)=-i/3"]);
    judged(false, &["F(x)=@int(x)(x^(2))", "F(0)=0", "F(i)=i/3"]);
    has(&["F(x)=@int(x)(((1)/(1+x)))", "F(0)=0", "F(i)=ln(1+i)"], "決められません");
}

/// 図の説明は、書いた文字のまま（w を y と読み替えない）
#[test]
fn the_picture_keeps_the_letters() {
    for (row, t, w) in [("w'(t)=i w(t), w(0)=1", 't', 'w'), ("u'(s)=-2i u(s), u(0)=1", 's', 'u'), ("z'(t)=i z(t), z(0)=1", 't', 'z')] {
        let k = Sheet::new(&[row]).set("motion", true).kind(0);
        assert!(k.contains(&format!("複素の時間 {t} でたどった解 {w}")) && !k.contains("縦の軸"), "{row}: {k}");
    }
}

/// 値の無い所・決まらない所は、理由を言う
#[test]
fn refusals() {
    let line = "C(s)=@cases(2s,0<=s<=1)";
    has(&[SQUARE, line, "w(C(1))"], "特異点 t = 1");
    has(&[SQUARE, "C(s)=@cases(1+s,0<=s<=1)", "w(C(1))"], "初期条件の点");
    has(&[SQUARE, UP, "w(C_1(7))"], "範囲の外");
    has(&["w'(t)=conj(w(t)), w(0)=1", "w(i)"], "誤り");
    // 解の式の無い方程式: 近似と書き、等しいとは言わない
    has(&["w'(t)=w(t)^(2)+t, w(0)=1", "w(i)"], "近似");
    has(&["w'(t)=w(t)^(2)+t, w(0)=1", "w(i)=1"], "成り立たない（偽）");
}

const G0: &str = "{gamma}_0(t)=@cases(e^(it),0<=t<=pi)";
const G1: &str = "{gamma}_1(t)=@cases(e^(-it),0<=t<=pi)";

/// 経路の変形: 下付きのスライダー・名前だけの和・範囲つきの式のどれでも、極を越えると 2πi だけ跳ぶ
#[test]
fn moving_paths() {
    let ways = [
        vec![G0, G1, "{gamma}_(s)(t)=@cases((1-s) {gamma}_0(t)+s {gamma}_1(t),0<=t<=pi)"],
        vec![G0, G1, "{gamma}_(s)=(1-s) {gamma}_0+s {gamma}_1"],
        vec!["{gamma}_(s)(t)=@cases((1-s)e^(it)+se^(-it),0<=t<=pi)"],
    ];
    for w in &ways {
        for (s, v, no) in [("$s=0.3", "pi i", "-pi i"), ("$s=0.7", "-pi i", "pi i"), ("$s=0", "pi i", "0"), ("$s=1", "-pi i", "pi i")] {
            let (yes, wrong) = (format!("@intset({{gamma}}_(s); {{d_z}})(1/z)={v}"), format!("@intset({{gamma}}_(s); {{d_z}})(1/z)={no}"));
            judged(true, &[&w[..], &[s, &yes]].concat());
            judged(false, &[&w[..], &[s, &wrong]].concat());
        }
        // 極の上を通る s = 1/2 では、値が無い
        has(&[&w[..], &["$s=0.5", "@intset({gamma}_(s); {d_z})(1/z)"]].concat(), "特異点");
        // 正則なら変わらない: ∫z² dz = −2/3
        judged(true, &[&w[..], &["$s=0.7", "@intset({gamma}_(s); {d_z})(z^2)=-2/3"]].concat());
        judged(false, &[&w[..], &["$s=0.7", "@intset({gamma}_(s); {d_z})(z^2)=2/3"]].concat());
    }
    // 定義の式 ∫ f(γ(t)) γ′(t) dt
    for (s, v, no) in [("$s=0.3", "pi i", "-pi i"), ("$s=0.7", "-pi i", "pi i")] {
        let sum = "@int(t,0,pi)((({gamma}_(s)'(t))/({gamma}_(s)(t))))";
        judged(true, &[ways[2][0], s, &format!("{sum}={v}")]);
        judged(false, &[ways[2][0], s, &format!("{sum}={no}")]);
    }
    // 別の名前・動かし方・中身
    let bump = "{eta}_(s)({tau})=@cases((1-s)(1+2{tau})+s(1+2{tau}+i sin(pi {tau})),0<={tau}<=1)";
    judged(true, &[bump, "$s=0.3", "@intset({eta}_(s); {d_z})(1/z)=ln(3)"]);
    judged(false, &[bump, "$s=0.3", "@intset({eta}_(s); {d_z})(1/z)=ln(2)"]);
    let ring = "C(t)=@cases(2e^(it)+q,0<=t<=2pi)";
    judged(true, &[ring, "$q=0.5", "@intset(C; {d_z})(1/(z-1))=2pi i"]);
    judged(true, &[ring, "$q=5", "@intset(C; {d_z})(1/(z-1))=0"]);
    judged(false, &[ring, "$q=5", "@intset(C; {d_z})(1/(z-1))=2pi i"]);
    // 式の和の上の積分をじかに
    judged(true, &[G0, G1, "$s=0.25", "@intset((x,y),(x,y)∈(1-s) {gamma}_0+s {gamma}_1; {d_z})(1/z)=pi i"]);
    judged(false, &[G0, G1, "$s=0.75", "@intset((x,y),(x,y)∈(1-s) {gamma}_0+s {gamma}_1; {d_z})(1/z)=pi i"]);
    // γ_0・γ_{1/4} の行が無くても、s に数を入れた経路
    let family = "{gamma}_(s)(t)=@cases((1-s)e^(it)+se^(-it),0<=t<=pi)";
    judged(true, &[family, "$s=0.3", "@intset({gamma}_0; {d_z})(1/z)-@intset({gamma}_1; {d_z})(1/z)=2pi i"]);
    judged(false, &[family, "$s=0.3", "@intset({gamma}_0; {d_z})(1/z)-@intset({gamma}_1; {d_z})(1/z)=0"]);
    // 範囲の違う経路は足さない
    has(&[G0, "{gamma}_1(t)=@cases(e^(-it),0<=t<=1)", "{gamma}_(s)=(1-s) {gamma}_0+s {gamma}_1", "$s=0.3", "@intset({gamma}_(s); {d_z})(1/z)"], "誤り");
}

/// 番号の下付きは、今までどおり
#[test]
fn counting_subscripts_stay() {
    let k = kind(&["f_(n)(x)=x^n", "$n=3", "f_(n)(2)=8"]);
    assert!(k.starts_with("成り立つ（真）"), "{k}");
}

/// 範囲の付いた関数の中の、2 変数の関数の呼び出しは、組ではない（グラフのまま）
#[test]
fn calls_are_not_tuples() {
    for rows in [
        vec!["r(j,t)=(-1)^(floor(2^(j)t))", "$b=2", "u(x)=@cases((r(b,x)+3.4),0<=x<1)"],
        vec!["r(j,t)=j t", "$b=2", "u(x)=@cases(r(b,x),0<=x<1)"],
        vec!["u(x)=@cases(max(x,1/2),0<=x<1)"],
    ] {
        let k = kind(&rows);
        assert!(k.starts_with("u の定義（y = u(x)）"), "{rows:?}: {k}");
    }
    let k = kind(&["$a=2", "P(t)=@cases(a(cos(t),sin(t)),0<=t<=1)"]);
    assert!(k.contains("曲線"), "{k}");
}

const PHI: &str = "{Phi}(z)=(cosh(z),-i sinh(z),z)";
/// $\operatorname{Re}(e^{-i\theta}\Phi(u+iv))$ を実部で書いたもの
const REAL: &str = "S(u,v)=(cos(theta)cosh(u)cos(v)+sin(theta)sinh(u)sin(v),cos(theta)cosh(u)sin(v)-sin(theta)sinh(u)cos(v),u cos(theta)+v sin(theta))";

/// 随伴族の曲面: 第一基本形は θ によらず、E = G = cosh²u、F = 0、r_uu + r_vv = 0
#[test]
fn associate_surfaces() {
    for s in [vec![PHI, "S(u,v)=Re(e^(-i theta){Phi}(u+iv))"], vec![REAL], vec!["S(u,v)=Re(e^(-i theta)(cosh(u+iv),-i sinh(u+iv),u+iv))"]] {
        for t in ["$theta=0.5", "$theta=0", "$theta=1.2"] {
            for (truth, line) in [
                (true, "(@diff(u) S)*@diff(u) S=cosh(u)^2"),
                (false, "(@diff(u) S)*@diff(u) S=sinh(u)^2"),
                (true, "(@diff(v) S)*@diff(v) S=cosh(u)^2"),
                (true, "(@diff(u) S)*@diff(v) S=0"),
                (false, "(@diff(u) S)*@diff(v) S=1"),
                (true, "S_(uu)+S_(vv)=0"),
                (false, "S_(uu)-S_(vv)=0"),
                (true, "@diff(u,2) S+@diff(v,2) S=(0,0,0)"),
                (true, "@norm(@diff(u) S)=cosh(u)"),
                (false, "@norm(@diff(u) S)=cosh(u)+1"),
            ] {
                judged(truth, &[&s[..], &[t, line]].concat());
            }
        }
    }
    // 線の長さの定義の式: ∫_{−1}^{1} cosh u du = 2 sinh 1、∫_0^π |cosh 0| dv = π
    for s in ["S(u,v)=Re(e^(-i theta)(cosh(u+iv),-i sinh(u+iv),u+iv))", REAL] {
        for t in ["$theta=0.5", "$theta=0", "$theta=1.5"] {
            judged(true, &[s, t, "@int(u,-1,1)(@norm(S_(u)(u,0)))=2sinh(1)"]);
            judged(false, &[s, t, "@int(u,-1,1)(@norm(S_(u)(u,0)))=2"]);
            judged(true, &[s, t, "@int(v,0,pi)(@norm(S_(v)(0,v)))=pi"]);
        }
    }
    // エネパー曲面: E = G = (1+u²+v²)²/4、F = 0
    let enneper = "S(u,v)=Re(e^(-i theta)((u+iv)/2-(u+iv)^3/6,i((u+iv)/2+(u+iv)^3/6),(u+iv)^2/2))";
    judged(true, &[enneper, "$theta=0.5", "@int(u,-1,1)(@norm(S_(u)(u,0)))=4/3"]);
    judged(false, &[enneper, "$theta=0.5", "@int(u,-1,1)(@norm(S_(u)(u,0)))=1"]);
    for t in ["$theta=0.5", "$theta=0"] {
        judged(true, &[enneper, t, "S_(u)*S_(u)=(1+u^2+v^2)^2/4"]);
        judged(false, &[enneper, t, "S_(u)*S_(u)=(1+u^2+v^2)^2/3"]);
        judged(true, &[enneper, t, "S_(u)*S_(v)=0"]);
        judged(false, &[enneper, t, "S_(u)*S_(v)=u v"]);
        judged(true, &[enneper, t, "@norm(S_(v))=(1+u^2+v^2)/2"]);
    }
    judged(true, &["{Phi}({zeta})=(cosh({zeta}),-i sinh({zeta}),{zeta})", "{Phi}'({zeta})*{Phi}'({zeta})=0"]);
    judged(false, &["{Phi}({zeta})=(cosh({zeta}),-i sinh({zeta}),2{zeta})", "@forall({zeta}∈ℂ) {Phi}'({zeta})*{Phi}'({zeta})=0"]);
}

/// 複素ベクトル: 長さは変わらず、共役なしの内積は $e^{2i\theta}$ 倍
#[test]
fn turned_vectors() {
    for v in ["{vec_v}=(1,i,0)", "{vec_v}=(1,2i,1)", "{vec_v}=(1+i,2,-i)"] {
        for (truth, line) in [
            (true, "@forall(theta) @norm(e^(i theta) {vec_v})=@norm({vec_v})"),
            (false, "@forall(theta) @norm(e^(i theta) {vec_v})=2@norm({vec_v})"),
            (true, "@forall(theta) (e^(i theta) {vec_v})*(e^(i theta) {vec_v})=e^(2i theta)({vec_v}*{vec_v})"),
        ] {
            judged(truth, &[v, line]);
        }
        judged(true, &[v, "$theta=0.5", "@norm(e^(i theta) {vec_v})=@norm({vec_v})"]);
        judged(false, &[v, "$theta=0.5", "@norm(e^(i theta) {vec_v})=@norm({vec_v})+1"]);
    }
    let v = "{vec_v}=(1,2i,1+i)";
    judged(true, &[v, "@forall(theta) Re(e^(i theta) {vec_v})=cos(theta)Re {vec_v}-sin(theta)Im {vec_v}"]);
    judged(false, &[v, "@forall(theta) Re(e^(i theta) {vec_v})=cos(theta)Re {vec_v}+sin(theta)Im {vec_v}"]);
    judged(true, &[v, "@forall(theta) @norm(Re(e^(i theta) {vec_v}))^2+@norm(Im(e^(i theta) {vec_v}))^2=7"]);
    judged(false, &[v, "@forall(theta) @norm(Re(e^(i theta) {vec_v}))^2+@norm(Im(e^(i theta) {vec_v}))^2=6"]);
    judged(true, &["{vec_v}=(1,i,0)", "@forall(theta) @norm(Re(e^(i theta) {vec_v}))=1"]);
    judged(false, &["{vec_v}=(1,2i,0)", "@forall(theta) @norm(Re(e^(i theta) {vec_v}))=1"]);
    judged(true, &["{vec_v}=(1,2i,1)", "@norm(e^(i theta) {vec_v})=sqrt(6)"]);
    judged(false, &["{vec_v}=(1,2i,1)", "@norm(e^(i theta) {vec_v})=sqrt(5)"]);
    // 曲線として書いた実部
    has(&["{vec_v}=(1,i,0)", "P(t)=@cases(Re(e^(it) {vec_v}),0<=t<=2pi)"], "曲線 P(t)");
    has(&["P(t)=@cases(Re(e^(it)(1,i,0)),0<=t<=2pi)"], "曲線 P(t)");
}

/// 混ぜた経路の行に範囲を書かなくても、混ぜる 2 つの経路の範囲
#[test]
fn ranges_from_the_two_paths() {
    let own = ["{eta}_0(t)=@cases(2e^(it),0<=t<=pi)", "{eta}_1(t)=@cases(2e^(-it),0<=t<=pi)", "{eta}_(s)(t)=(1-s){eta}_0(t)+s{eta}_1(t)"];
    let with = |s: &'static str, row: &'static str| -> Vec<&'static str> { own.into_iter().chain([s, row]).collect() };
    judged(true, &with("$s=0.3", "@intset({eta}_(s); {d_z})(1/z)=pi i"));
    judged(false, &with("$s=0.3", "@intset({eta}_(s); {d_z})(1/z)=-pi i"));
    // π の分数倍は、小数でなく π のまま
    has(&with("$s=0.3", "@intset({eta}_(s); {d_z})(1/z)=-pi i"), "πi");
    judged(true, &with("$s=0.7", "@intset({eta}_(s); {d_z})(1/z)=-pi i"));
    judged(true, &with("$s=0.3", "@int(t,0,pi)(({eta}_(s)'(t))/({eta}_(s)(t)))=pi i"));
    judged(false, &with("$s=0.3", "@int(t,0,pi)(({eta}_(s)'(t))/({eta}_(s)(t)))=0"));
    judged(true, &with("$s=0.3", "@intset({eta}_(s); {d_z})(z^(2))=-16/3"));
    // z̄ の積分は、s と一緒に少しずつ変わる: 4(1−2s)πi
    judged(true, &with("$s=0.3", "@intset({eta}_(s); {d_z})(conj(z))=8pi i/5"));
    judged(false, &with("$s=0.3", "@intset({eta}_(s); {d_z})(conj(z))=4pi i"));
    judged(true, &with("$s=0.5", "@intset({eta}_(s); {d_z})(conj(z))=0"));
    // 原始関数が log の方程式: 1 周で 2πi 増える
    let log = ["w'(t)=1/(t-1), w(0)=0", "C(s)=@cases(1-e^(is),0<=s<=2pi)"];
    judged(true, &[log[0], log[1], "w(C(2pi))=2pi i"]);
    judged(false, &[log[0], log[1], "w(C(2pi))=0"]);
    // 長さを √(X_p·X_p) と書いても、∀ の反例
    let s = "X(p,q)=Re(e^(-i theta)(cosh(p+iq),-i sinh(p+iq),p+iq))";
    judged(true, &[s, "$theta=0.5", "@int(p,-1,1)(sqrt(X_(p)(p,0)*X_(p)(p,0)))=2sinh(1)"]);
    judged(false, &[s, "$theta=0.5", "@int(p,-1,1)(sqrt(X_(p)(p,0)*X_(p)(p,0)))=2"]);
    judged(true, &["{vec_v}=(1,i,2)", "@forall(theta) @norm(e^(i theta){vec_v})=@norm({vec_v})"]);
    judged(false, &["{vec_v}=(1,i,2)", "@forall(theta) @norm(e^(theta){vec_v})=@norm({vec_v})"]);
}

/// 係数に $x$ のある 2 階以上の方程式も、最高階について解いてから虚数の時刻まで続ける（$y'$ の仮の名前を、文字の積と読み違えない）
#[test]
fn coefficients_with_the_time() {
    has(&["y''+xy'+y=0, y(0)=1, y'(0)=0", "y(i)=e^(1/2)"], "数値では合います");
    judged(false, &["y''+xy'+y=0, y(0)=1, y'(0)=0", "y(i)=e"]);
    has(&["x^2y''-2xy'+2y=0, y(1)=1, y'(1)=3", "y(i)=-2-i"], "数値では合います");
    judged(false, &["x^2y''-2xy'+2y=0, y(1)=1, y'(1)=3", "y(i)=-2+i"]);
    // 実数の時刻は、解の式で
    judged(true, &["x^2y''-2xy'+2y=0, y(1)=1, y'(1)=3", "y(2)=6"]);
    judged(false, &["x^2y''-2xy'+2y=0, y(1)=1, y'(1)=3", "y(2)=5"]);
}
