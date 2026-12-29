//! 添字つきのテンソル（`tensors.rs`）。答えは手計算。
//!
//! 行は計算エンジンの文。`定義 ; 定義 ; 見る行`（`a=2` のような数だけの行は、スライダー）
#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use sets::Sets;

fn ctx(text: &str) -> (Sets, String, Vec<String>, Vec<(String, f64)>) {
    let mut parts: Vec<&str> = text.split(" ; ").collect();
    let row = parts.pop().unwrap().to_string();
    let (mut c, mut defs, mut sliders) = (Sets::new().set("line=true"), Vec::new(), Vec::new());
    for p in parts {
        c = match p.split_once('=').filter(|(n, _)| n.trim().chars().all(char::is_alphanumeric)).and_then(|(n, v)| Some((n.trim(), v.trim().parse::<f64>().ok()?))) {
            Some((n, v)) => {
                sliders.push((n.to_string(), v));
                c.slider(n, v)
            }
            None => {
                defs.push(p.to_string());
                c.def(p)
            }
        };
    }
    (c, row, defs, sliders)
}

/// 種類の文と、図の注
fn whole(text: &str) -> String {
    let (c, row, ..) = ctx(text);
    match c.plot(&row) {
        Err(e) => format!("誤り: {e}"),
        Ok(p) => {
            let notes = if let Plot::Scene(s) = &p { s.notes.join(" ／ ") } else { String::new() };
            format!("{} ／ {notes}", c.read(&row).unwrap_or_default())
        }
    }
}

/// 右下の厳密値（空白と \left・\right を除く）
fn exact(text: &str) -> String {
    let (_, row, defs, sliders) = ctx(text);
    let names: Vec<&str> = sliders.iter().map(|s| s.0.as_str()).collect();
    let values: Vec<f64> = sliders.iter().flat_map(|s| [s.1, 0.0]).collect();
    let r = graph_core::exact_eval(&row, &defs.join("\n"), &names.join(","), &values, "", 0.0);
    r.latex().replace("\\left", "").replace("\\right", "").replace(' ', "")
}

fn matrix(rows: &str) -> String {
    format!("\\begin{{pmatrix}}{}\\end{{pmatrix}}", rows.replace(',', "&").replace(';', "\\\\"))
}

#[track_caller]
fn all<T: std::fmt::Display>(rows: &[(&str, T)], ok: impl Fn(&str, &T) -> Result<(), String>) {
    let wrong: Vec<String> = rows.iter().filter_map(|(r, w)| ok(r, w).err().map(|g| format!("{r}\n    「{w}」のはずが {g}"))).collect();
    assert!(wrong.is_empty(), "{} 件:\n{}", wrong.len(), wrong.join("\n"));
}

/// 厳密値
#[track_caller]
fn values(rows: &[(&str, &str)]) {
    all(rows, |r, w| {
        let (got, want) = (exact(r), if w.contains(';') { matrix(w) } else { w.to_string() });
        if got == want { Ok(()) } else { Err(format!("{got}（{}）", whole(r))) }
    });
}

/// 説明の文に、書いた言葉がある
#[track_caller]
fn says(rows: &[(&str, &str)]) {
    all(rows, |r, w| {
        let got = whole(r);
        if got.contains(*w) { Ok(()) } else { Err(got) }
    });
}

#[track_caller]
fn holds(rows: &[&str]) {
    says(&rows.iter().map(|r| (*r, "成り立つ（真）")).collect::<Vec<_>>());
}

const T: &str = "T_(ijk)=i-2j+3k, 1<=i<=2,1<=j<=3,1<=k<=3";
const UVW: &str = "u=(1,2) ; v=(3,4) ; w=(5,6)";
const AB: &str = "A=⟦1,2;3,4⟧ ; B=⟦0,1;1,0⟧";

fn with(base: &str, rows: &[(&str, &str)]) -> Vec<(String, String)> {
    rows.iter().map(|(r, w)| (format!("{base} ; {r}"), w.to_string())).collect()
}

fn texts(v: &[(String, String)]) -> Vec<(&str, &str)> {
    v.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect()
}

/// 成分と切り口。範囲は同じ行でも、別の行でも
#[test]
fn entries_and_slices() {
    let rows = [("T_231", "-1"), ("T_(2,3,1)", "-1"), ("T_(1,1,3)", "8"), ("T_(ij2)", "5,3,1;6,4,2"), ("T_(1jk)", "2,5,8;0,3,6;-2,1,4"), ("T_(i,3,1)", "(-2,-1)"), ("T_(:,:,2)", "5,3,1;6,4,2"), ("T_(2,3,1)+1/2", "-\\frac{1}{2}")];
    for base in [
        T,
        "T_(ijk)=i-2j+3k ; 1<=i<=2,1<=j<=3,1<=k<=3",
        "T_(ijk)=i-2j+3k ; 1<=i<=2 ; j,k∈⦃1,2,3⦄",
        "T_(ijk)=i-2j+3k, i=[1,2], j,k=[1,…,3]",
        "T_(abc)=a-2b+3c, 1<=a<=2,1<=b<=3,1<=c<=3",
        "n=3 ; T_(ijk)=i-2j+3k, 1<=i<=n-1,1<=j<=n,1<=k<=n",
        "T_({alpha} {beta} {gamma})= {alpha} -2 {beta} +3 {gamma} , {alpha} ∈⦃1,2⦄, {beta} , {gamma} ∈⦃1,2,3⦄",
    ] {
        values(&texts(&with(base, &rows)));
        says(&texts(&with(base, &[("T_(3,1,1)", "範囲"), ("T_(1,4,1)", "範囲"), ("T", "2×3×3 のテンソル（軸 3 本、成分 18 個）")])));
    }
    // 2 桁の番号は、カンマが要る
    values(&[("T_(ijk)=100i+10j+k, 1<=i<=12,1<=j<=3,1<=k<=3 ; T_(10,2,3)", "1023"), ("T_(ijk)=100i+10j+k, 1<=i<=12,1<=j<=3,1<=k<=3 ; T_123", "123")]);
}

/// 断面で決める。決めていない断面は未定（0 ではない）
#[test]
fn defined_by_slices() {
    let t = format!("{AB} ; T_(ij1)=A_(ij) ; T_(ij2)=B_(ij)");
    values(&texts(&with(&t, &[("T_(2,1,1)", "3"), ("T_(1,2,2)", "1"), ("T_(ij2)", "0,1;1,0"), ("T_(1jk)", "1,0;2,1"), ("T_(:,2,:)", "2,1;4,0"), ("@det(T_(::1))", "-2")])));
    says(&texts(&with(&t, &[("B_(ij)=T_(ij2)", "成り立つ（真）"), ("T_(ij1)=B_(ij)", "成り立たない（偽）"), ("T", "2×2×2 のテンソル"), ("T_(ij1)=A_(ij)", "T の定義。断面 (:, :, 1) を決める行。2×2×2 のテンソル")])));
    for base in ["T_(::1)=A ; T_(::3)=B", "T_(ij1)=A_(ij) ; T_(ij3)=⟦0,1;1,0⟧"] {
        let t = format!("{AB} ; {base}");
        values(&texts(&with(&t, &[("T_(1,2,3)", "1"), ("T_(2,2,1)", "4")])));
        says(&texts(&with(&t, &[("T_(1,1,2)", "未定"), ("T", "未定"), ("@lpnorm(T,F)", "未定"), ("T_(ijk)=0", "成り立たない（偽）")])));
    }
    // 書いた形の、残りの断面も未定
    says(&[("A=⟦1,2;3,4⟧ ; T_(::1)=A ; T∈ℝ^(2×2×2) ; T_(1,1,2)", "未定"), ("A=⟦0,0;0,0⟧ ; T_(::1)=A ; T∈ℝ^(2×2×2) ; T_(ijk)=0", "決められません")]);
    // ほかの軸の断面
    values(&[("A=⟦1,2;3,4⟧ ; T_(1jk)=A_(jk) ; T_(2jk)=2A_(jk) ; T_(2,1,2)", "4"), ("A=⟦1,2;3,4⟧ ; T_(1jk)=A_(kj) ; T_(1,1,2)", "3")]);
}

/// テンソル積・累乗・足し合わせ
#[test]
fn products() {
    for t in ["T=u⊗v⊗w", "T_(ijk)=u_(i)v_(j)w_(k)", "T=(1,2)⊗(3,4)⊗(5,6)", "T=u⊗(v⊗w)", "T=(1)/(2)(2u)⊗v⊗w"] {
        let t = format!("{UVW} ; {t}");
        values(&texts(&with(&t, &[("T_121", "20"), ("T_(2,1,2)", "36"), ("T_(1jk)", "15,18;20,24"), ("T(u,v,w)", "7625"), ("T(*,v,w)", "(1525,3050)"), ("@dot(T,T)", "7625"), ("@lpnorm(T,F)", "5\\sqrt{305}")])));
        holds(&texts(&with(&t, &[("u_(i)v_(j)w_(k)=T_(ijk)", ""), ("T_(ijk)=w_(k)u_(i)v_(j)", ""), ("u⊗v⊗w=T", ""), ("T(u,v,w)=@sumset((i,j,k); ⊤) T_(ijk)u_(i)v_(j)w_(k)", "")])).iter().map(|x| x.0).collect::<Vec<_>>());
        says(&texts(&with(&t, &[("T_(ijk)=v_(i)u_(j)w_(k)", "成り立たない（偽）。(i, j, k) = (1, 2, 1) の成分は、左が 20、右が 30"), ("T=v⊗u⊗w", "成り立たない（偽）"), ("T_(ijk)=T_(jik)", "成り立たない（偽）。(i, j, k) = (1, 2, 1) の成分は、左が 20、右が 30")])));
    }
    values(&[("v=(1,2) ; T=v^(⊗3) ; T_(2,2,2)", "8"), ("v=(1,2) ; T=v^(⊗3) ; T_(1,2,2)", "4")]);
    let rank2 = "a_1=(1,0) ; a_2=(1,1) ; b_1=(0,1) ; b_2=(1,2) ; T=@sum(r,1,2) a_(r)⊗b_(r)⊗a_(r)";
    values(&texts(&with(rank2, &[("T_(1,1,1)", "1"), ("T_(1,2,1)", "3"), ("T_(2,2,2)", "2")])));
    // 行列どうしの ⊗・数の並びの ⊗ は、今までのまま
    values(&[(&format!("{AB} ; A⊗B"), "0,1,0,2;1,0,2,0;0,3,0,4;3,0,4,0"), (&format!("{UVW} ; u⊗v"), "(3,4,6,8)")]);
}

/// 縮約・トレース・行列の積
#[test]
fn contractions() {
    values(&texts(&with(&format!("{T} ; w=(1,2,3)"), &[("@sumset(k; ⊤) T_(ijk)w_(k)", "36,24,12;42,30,18"), ("@sum(k,1,3) T_(ijk)w_(k)", "36,24,12;42,30,18"), ("@sumset((i,j,k); ⊤) T_(ijk)", "63"), ("@sumset((i,j,k); ⊤) T_(ijk)^(2)", "381")])));
    values(&texts(&with(
        AB,
        &[
            ("@sumset(j; ⊤) A_(ij)B_(jk)", "2,1;4,3"),
            ("@sumset(i; ⊤) A_(ii)", "5"),
            ("C_(ik)=@sumset(j; ⊤) A_(ij)B_(jk) ; C", "2,1;4,3"),
            ("{einsum} (\"ij,jk->ik\",A,B)", "2,1;4,3"),
            ("C={einsum} (\"ij,jk->ik\",A,B) ; C_(2,1)", "4"),
            ("{einsum} (\"ii\",A)", "5"),
            ("{einsum} (\"ij->ji\",A)", "1,3;2,4"),
            ("{einsum} (\"ij->\",A)", "10"),
            ("{einsum} (\"ij,ij->\",A,A)", "30"),
            ("{einsum} (\"ij->i\",A)", "(3,7)"),
        ],
    )));
    says(&texts(&with(
        AB,
        &[
            ("{einsum} (\"ij,jk->ik\",A,B)=A B", "成り立つ（真）"),
            ("{einsum} (\"ij,jk->ik\",A,B)=B A", "成り立たない（偽）"),
            ("{einsum} (\"ij,jk->ik\",A,B)=@sumset(j; ⊤) A_(ij)B_(jk)", ""),
            ("{einsum} (\"ijk->ik\",A)", "軸は 2 本"),
            ("{einsum} (\"ij->ik\",A)", "左にある番号だけ"),
            ("u=(1,2,3) ; {einsum} (\"ij,j->i\",A,u)", "範囲が合いません"),
        ],
    )));
    // 部分だけのトレース
    values(&[("T_(ijk)=i+j k,1<=i<=2,1<=j<=2,1<=k<=3 ; @sumset(i; ⊤) T_(iik)", "(6,9,12)"), ("T_(ijkl)=i j+k l,i,j,k,l∈⦃1,2⦄ ; @sumset((i,j); ⊤) T_(ijij)", "18")]);
}

/// 軸の入れ替え・対称化・ノルム
#[test]
fn rearranged() {
    let s = format!("{T} ; S_(kij)=T_(ijk)");
    values(&texts(&with(&s, &[("S_(1,2,3)", "-1"), ("S_(3,1,1)", "8")])));
    says(&texts(&with(&s, &[("S_(kij)=T_(ijk)", "S_{kij} の定義"), ("S_(ijk)=T_(jki)", "成り立つ（真）"), ("S=T", "成り立たない（偽）。形が違います"), ("S_(ijk)=T_(kij)", "成り立たない（偽）。番号 j の動く範囲"), ("@lpnorm(S,F)=@lpnorm(T,F)", "成り立つ（真）"), ("S", "3×2×3 のテンソル")])));
    let t = "T_(ijk)=i+2j+4k,1<=i<=2,1<=j<=2,1<=k<=2";
    values(&texts(&with(t, &[("T_((ij)1)", "7,\\frac{17}{2};\\frac{17}{2},10"), ("T_([ij]1)", "0,\\frac{1}{2};-\\frac{1}{2},0"), ("T_([12]1)", "\\frac{1}{2}")])));
    says(&texts(&with(
        t,
        &[
            ("S={Sym} (T) ; S_(ijk)=S_(jik)", "成り立つ（真）"),
            ("S={Sym} (T) ; S_(ijk)=T_((ijk))", "成り立つ（真）"),
            ("S={Sym} (T) ; S=T", "成り立たない（偽）"),
            ("{Alt} (T)", "2×2×2 のテンソル"),
            ("2T-T=T", "成り立つ（真）"),
            ("T+T=3T", "成り立たない（偽）"),
        ],
    )));
    says(&[(&format!("{T} ; {{Sym}} (T)"), "軸の大きさがすべて同じ")]);
}

/// $\varepsilon_{ijk}$ の縮約は外積、$\varepsilon_{ijk}\varepsilon_{ilm}$ は $\delta$ の差
#[test]
fn signs() {
    let e = "E_(ijk)={varepsilon}_(ijk),1<=i<=3,1<=j<=3,1<=k<=3";
    values(&[(&format!("{e} ; u=(1,2,3) ; v=(4,5,6) ; @sumset((j,k); ⊤) E_(ijk)u_(j)v_(k)"), "(-3,6,-3)")]);
    says(&[
        (&format!("{e} ; @sumset(i; ⊤) E_(ijk)E_(ilm)=@cdiff(jl)@cdiff(km)-@cdiff(jm)@cdiff(kl)"), "成り立つ（真）。81 個"),
        (&format!("{e} ; @sumset(i; ⊤) E_(ijk)E_(ilm)=@cdiff(jl)@cdiff(km)+@cdiff(jm)@cdiff(kl)"), "成り立たない（偽）"),
        (&format!("{e} ; E_(ijk)=-E_(jik)"), "成り立つ（真）"),
        (&format!("{e} ; E_(ijk)=E_(jki)"), "成り立つ（真）"),
        (&format!("{e} ; E_(ijk)=E_(jik)"), "成り立たない（偽）"),
    ]);
    // 式の成分 (p×q)_i・(A^2)_{ik}
    let pq = format!("{e} ; c=2 ; p=(1,2,c) ; q=(3,0,1)");
    says(&texts(&with(&pq, &[("@sumset((j,k); ⊤) E_(ijk)p_(j)q_(k)= @falling(p×q,i)", "成り立つ（真）"), ("@sumset((j,k); ⊤) E_(ijk)p_(j)q_(k)= @falling(q×p,i)", "成り立たない（偽）")])));
    says(&[(&format!("{AB} ; T_(ijk)=A_(ij)A_(jk) ; @sumset(j; ⊤) T_(ijk)= @falling(A^(2),ik)"), "成り立つ（真）"), (&format!("{AB} ; T_(ijk)=A_(ij)A_(jk) ; @sumset(j; ⊤) T_(ijk)= @falling(A^(3),ik)"), "成り立たない（偽）")]);
    // ε の行が無くても
    says(&[
        ("@sumset(i; ⊤) {varepsilon}_(ijk) {varepsilon}_(ilm)= @cdiff(jl) @cdiff(km) - @cdiff(jm) @cdiff(kl)", "成り立つ（真）。81 個"),
        ("@sum(i,1,3) {varepsilon}_(ijk) {varepsilon}_(ilm)= @cdiff(jl) @cdiff(km) + @cdiff(jm) @cdiff(kl)", "成り立たない（偽）"),
        ("u=(1,2,3) ; v=(4,5,6) ; @falling(u×v,i) = @sumset((j,k); ⊤) {varepsilon}_(ijk)u_(j)v_(k)", "成り立つ（真）"),
        ("u=(1,2,3) ; v=(4,5,6) ; @falling(v×u,i) = @sumset((j,k); ⊤) {varepsilon}_(ijk)u_(j)v_(k)", "成り立たない（偽）"),
        (&format!("{AB} ; @falling(AB,ik) = @sumset(j; ⊤) A_(ij)B_(jk)"), "成り立つ（真）"),
        (&format!("{AB} ; @falling(BA,ik) = @sumset(j; ⊤) A_(ij)B_(jk)"), "成り立たない（偽）"),
        (&format!("{AB} ; @sumset(j; ⊤) A_(ij) @cdiff(jk) =A_(ik)"), "成り立つ（真）"),
        (&format!("{AB} ; @sumset(j; ⊤) A_(ij) @cdiff(jk) =A_(ki)"), "成り立たない（偽）"),
    ]);
    values(&[(&format!("{AB} ; @dot(A,B)"), "5"), (&format!("{UVW} ; @falling(u⊗v⊗w,121)"), "20"), (&format!("{AB} ; @falling(A^(2),ik)"), "7,10;15,22")]);
    // ε だけの行は、番号の数だけの次元
    values(&[("u=(1,2,3) ; v=(4,5,6) ; @sumset((j,k); ⊤) {varepsilon}_(ijk)u_(j)v_(k)", "(-3,6,-3)")]);
}

/// 番号と値の組の集合
#[test]
fn from_sets() {
    let t = "T=⦃((i,j,k),ijk)∣i,j,k∈⦃1,2⦄⦄";
    values(&texts(&with(t, &[("T_(2,1,2)", "4"), ("T_(ij2)", "2,4;4,8")])));
    says(&texts(&with(t, &[("T_(ijk)=ijk", "成り立つ（真）"), ("T_(ijk)=i+j+k", "成り立たない（偽）")])));
    says(&texts(&with(t, &[("((1,2,2),4)∈T", "成り立つ（真）"), ("((1,2,2),5)∈T", "成り立たない（偽）"), ("((1,2,3),6)∈T", "成り立たない（偽）"), ("((1,2,2),5)∉T", "成り立つ（真）")])));
    says(&[("⦃((i,j,k),ijk)∣i,j,k∈⦃1,2⦄⦄", "番号と値の組 8 個の集合")]);
    let pairs = "T=⦃((1,1),5),((1,2),6),((2,1),7),((2,2),8)⦄";
    values(&texts(&with(pairs, &[("T_(2,1)", "7")])));
    // 抜けがある・同じ番号に 2 つの値: テンソルとしては使えない
    for no in ["T=⦃((1,1),5),((1,2),6),((2,1),7)⦄", "T=⦃((1,1),5),((1,1),6)⦄", "T=⦃((i,j),i j)∣i∈⦃1,3⦄,j∈⦃1,2⦄⦄"] {
        let got = whole(&format!("{no} ; T_(1,1)"));
        assert!(got.starts_with("誤り"), "{no}: {got}");
    }
}

/// 形だけで答えられること・長い積は、並べずに
#[test]
fn many_axes() {
    let t = "v=(1,2) ; T=v^(⊗40)";
    says(&texts(&with(t, &[("T=v^(⊗40)", "2×2×⋯×2（40 個） のテンソル（軸 40 本、成分 1099511627776 個）")])));
    values(&texts(&with(t, &[("{size} (T)", "1099511627776"), ("{ndim} (T)", "40"), ("@dot(T,T)", "9094947017729282379150390625")])));
    values(&[(&format!("{T} ; {{shape}} (T)"), "(2,3,3)")]);
    says(&[(&format!("{T} ; T∈ℝ^(2×3×3)"), "成り立つ（真）"), (&format!("{UVW} ; T=u⊗v⊗w ; T∈ℝ^(2×2×3)"), "偽"), ("T∈ℝ^(2×3×4)", "成分 24 個")]);
}

/// ギリシャ文字の番号
#[test]
fn greek_letters() {
    let t = "T_({mu} {nu} {rho})= {mu} {nu} + {rho} , {mu} , {nu} , {rho} ∈⦃1,2⦄";
    values(&texts(&with(t, &[("T_(1,2,2)", "4"), ("@sumset({rho}; ⊤) T_({mu} {nu} {rho})", "5,7;7,11")])));
    says(&texts(&with(t, &[("T_({mu} {nu} 1)", "行は μ、列は ν"), ("T_({mu} {nu} {rho})=T_({nu} {mu} {rho})", "成り立つ（真）"), ("T_({mu} {nu} {rho})=T_({mu} {rho} {nu})", "成り立たない（偽）。(μ, ν, ρ) = (2, 1, 2) の成分は、左が 4、右が 5")])));
}

/// 0 との等式・番号の重なり・‖T‖ の読み
#[test]
fn zero_and_repeated_letters() {
    let t = "u=(1,2) ; T=u⊗u⊗u";
    says(&texts(&with(
        t,
        &[
            ("T-u^(⊗3)=0", "成り立つ（真）"),
            ("T=0", "成り立たない（偽）。番号 (1, 1, 1) の成分は、左が 1、右が 0"),
            ("T≠0", "成り立つ（真）"),
            ("T_(ijk)=T_(kji)=T_(jik)", "成り立つ（真）"),
            ("T_(ijj)", "足していません"),
            ("S=T⊗u⊗u ; {shape} (S)", "5 成分のベクトル (2, 2, 2, 2, 2)"),
            ("@norm(T)=@lpnorm(T,F)", "成り立つ（真）"),
            ("T_(ijk)=u_(i)u_(j)", "番号 k が、等式の片側"),
            ("T_(iij)q_(j)", "q が決まっていません"),
        ],
    )));
    says(&[
        ("T_(ijkl)=ij-kl, i,j,k,l∈⦃1,2⦄ ; T_(ijkl)=-T_(klij)", "成り立つ（真）。16 個"),
        ("T_(ijkl)=ij-kl, i,j,k,l∈⦃1,2⦄ ; T_(ijkl)=T_(klij)", "成り立たない（偽）。(i, j, k, l) = (1, 1, 1, 2)"),
        ("T_(ijk)= @cases(1, (i=j=k); 0) ,1<=i<=3,1<=j<=3,1<=k<=3 ; T_(ijk)= @cdiff(ij) @cdiff(jk)", "成り立つ（真）。27 個"),
    ]);
    values(&[("T_(ijk)=((i)/(j+k)), i,j,k∈⦃1,2⦄ ; @sum(i,1,2) @sum(j,1,2) @sum(k,1,2) T_(ijk)", "\\frac{17}{4}"), ("T_(ijk)=ijk, i,j,k∈⦃1,2⦄ ; u=(1,1) ; v_(k)= @sumset((i,j); ⊤) T_(ijk)u_(i)u_(j) ; v", "(9,18)")]);
}

/// スライダー・根号・虚数
#[test]
fn exact_entries() {
    values(&[
        ("u=(1,2^(1/2)) ; T=u⊗u⊗u ; T_(2,2,2)", "2\\sqrt{2}"),
        ("a=3 ; u=(1,a) ; T=u⊗u⊗u ; T_(2,2,1)", "9"),
        // 番号の i と、虚数単位の i
        ("u=(1,i) ; T=u⊗u⊗u ; T_(2,2,2)", "-i"),
        ("T_(ijk)=i j k, 1<=i<=2,1<=j<=2,1<=k<=2 ; T_(2,2,2)+i", "8+i"),
        ("T_(ijk)=i j k, 1<=i<=2,1<=j<=2,1<=k<=2 ; i^(2)", "-1"),
    ]);
    says(&[("a=3 ; u=(1,a) ; T=u⊗u⊗u ; T_(2,2,2)=a^(3)", "成り立つ（真）"), ("a=3 ; u=(1,a) ; T=u⊗u⊗u ; T_(2,2,2)=a^(2)", "偽")]);
    // 値が変わったら計算し直すように、使ったスライダーと定義を言う
    let (c, row, ..) = ctx("a=3 ; u=(1,a) ; T=u⊗u⊗u ; T_(ij2)");
    assert!(c.used_sliders(&row).unwrap().contains(&"a".to_string()));
    let used = c.used(&row).unwrap();
    assert!(used.contains(&"T".to_string()) && used.contains(&"u".to_string()), "{used:?}");
    // 図の行の数は、スライダーを動かしても変わらない
    let lines = |a: f64| whole(&format!("a={a} ; u=(1,a) ; T=u⊗u⊗u ; T")).matches('／').count();
    assert_eq!(lines(1.0), lines(-2.5));
}

/// テンソルの成分を、ほかの式の中で使う
#[test]
fn inside_other_rows() {
    let t = format!("{UVW} ; T=u⊗v⊗w");
    let (c, row, ..) = ctx(&format!("{t} ; f(x)=T_(1,1,1)x^(2) ; f(2)"));
    assert_eq!(c.mesh(&row).values()[5], 60.0);
    values(&texts(&with(&t, &[("D_(ij)=T_(ij1)+u_(i)u_(j) ; D", "16,22;32,44"), ("D_(ij)=T_(ij1) ; @det(D)", "0"), ("@sum(n,1,3) n", "6")])));
    // 値が行列の行は、今までの行列と同じ
    says(&[(&format!("{t} ; D_(ij)=T_(ij1) ; @rank D"), "rank = 1"), (&format!("{t} ; D=T_(::1) ; @rank D"), "rank = 1"), (&format!("{t} ; @sumset(k; ⊤) (T_(ijk)+T_(jik))"), "行は i、列は j")]);
    assert!(!whole(&format!("{t} ; @sumset(k; ⊤) (T_(ijk)+T_(jik))")).contains("足していません"));
    says(&[(&format!("{t} ; M_(ij)=@sumset(k; ⊤) T_(ijk) ; M_(ij)=11u_(i)v_(j)"), "成り立つ（真）"), (&format!("{t} ; M_(ij)=@sumset(k; ⊤) T_(ijk) ; M_(ij)=11i j"), "成り立たない（偽）")]);
    values(&texts(&with(&t, &[("c=T_111+T_222 ; c+1", "64")])));
    // 決めていない名前・合わない形は、値にしない
    says(&texts(&with(&t, &[("T(u,v)", "2 個あります"), ("T_(1,1)", "番号は 3 個"), ("S=T+u", "形の違う"), ("T T", "どの軸をつなぐか"), ("T_(ij)", "番号は 3 個"), ("T^(T)", "1 通りに決まりません")])));
}

/// 決めていないベクトルを入れた値は、成分の式。どんなベクトルでも成り立つ等式も答える
#[test]
fn any_vectors() {
    let t = "T_(ijk)=i j k,1<=i<=2,1<=j<=2,1<=k<=2";
    holds(&texts(&with(t, &[("T(p,q,s)=@sumset((i,j,k); ⊤) T_(ijk)p_(i)q_(j)s_(k)", ""), ("T(p,q,s)=T(q,p,s)", ""), ("T(2p,q,q)=2T(p,q,q)", "")])).iter().map(|x| x.0).collect::<Vec<_>>());
    says(&[("T_(ijk)=i+2j k,1<=i<=2,1<=j<=2,1<=k<=2 ; T(p,q,s)=T(q,p,s)", "成り立たない（偽）"), ("T_(ijk)=i j k,1<=i<=2,1<=j<=2,1<=k<=2 ; T(p,(1,0),(1,0))", "p₁+2p₂")]);
    values(&[("T_(ijk)=i j k,1<=i<=2,1<=j<=2,1<=k<=2 ; T(p,(1,0),(1,0))", "p_{1}+2p_{2}")]);
}

/// 今までの読みを変えない
#[test]
fn other_readings_stay_right() {
    values(&[
        ("u=(1,2) ; v=(3,4) ; T_(ij)=u_(i)v_(j) ; T", "3,4;6,8"),
        ("a_(n)=2n+1 ; a_(3)", "7"),
        ("A=⟦1,2;3,4⟧ ; A^(T)", "1,3;2,4"),
        ("A=⟦1,2;3,4⟧ ; A^(2)", "7,10;15,22"),
        ("A=⟦1,2;3,4⟧ ; A_12", "2"),
        ("(1+i)^(2)", "2i"),
    ]);
    says(&[("e_1⊗e_1⊗e_1+e_2⊗e_2⊗e_2", "3 階のテンソル"), ("T=e_1⊗e_1⊗e_1+e_2⊗e_2⊗e_2", "T の定義。3 階のテンソル"), ("A=⟦1,2;3,4⟧ ; A_(ij)=A_(ji)", "成り立たない（偽）")]);
    // e_i で書いたテンソルの成分
    values(&[("T=e_1⊗e_1⊗e_1+e_2⊗e_2⊗e_2 ; T_(1,1,1)", "1"), ("T=e_1⊗e_1⊗e_1+e_2⊗e_2⊗e_2 ; T_(1,1,2)", "0")]);
}

/// 短い書き方・定義の式そのまま（∀・Σ・置換の和）・名前や大きさを変えた例。真と偽を対で
#[track_caller]
fn pairs(base: &str, rows: &[(&str, &str)]) {
    says(&texts(&rows.iter().flat_map(|(yes, no)| [(format!("{base} ; {yes}"), "成り立つ（真）".to_string()), (format!("{base} ; {no}"), "成り立たない（偽）".to_string())]).collect::<Vec<_>>()));
}

const ALL3: &str = "@forall(i∈⦃1,2⦄) @forall(j∈⦃1,2⦄) @forall(k∈⦃1,2⦄)";

/// 番号を ∀・∃ で動かした主張
#[test]
fn quantified_indices() {
    let t = "T_(ijk)=i+jk, i,j,k∈⦃1,2⦄";
    let whole = "@forall(i∈ℤ) @forall(j∈ℤ) @forall(k∈ℤ)";
    pairs(t, &[
        (&format!("{ALL3} T_(ijk)=T_(ikj)"), &format!("{ALL3} T_(ijk)=T_(jik)")),
        // 範囲の無い番号は、テンソルの大きさから
        (&format!("{whole} T_(ijk)=T_(ikj)"), &format!("{whole} T_(ijk)=T_(jik)")),
        (&format!("T_(ijk)=T_(ikj) ({whole})"), &format!("T_(ijk)=T_(jik) ({whole})")),
        ("T_(ijk)=T_(ikj),1<=i<=2,1<=j<=2,1<=k<=2", "T_(ijk)=T_(jik),1<=i<=2,1<=j<=2,1<=k<=2"),
        ("T_(ijk)=j+i, k=1", "T_(ijk)=j+i, k=2"),
        ("@exists(i∈⦃1,2⦄) @exists(j∈⦃1,2⦄) @exists(k∈⦃1,2⦄) T_(ijk)=6", "@exists(i∈⦃1,2⦄) @exists(j∈⦃1,2⦄) @exists(k∈⦃1,2⦄) T_(ijk)=7"),
        // 量化の順で変わる
        ("@forall(i∈⦃1,2⦄) @exists(j∈⦃1,2⦄) T_(ij1)=3", "@exists(j∈⦃1,2⦄) @forall(i∈⦃1,2⦄) T_(ij1)=3"),
        ("@forall(i∈⦃1,2⦄) (T_(i11)>2⇒T_(i12)>3)", "@forall(i∈⦃1,2⦄) (T_(i11)>1⇒T_(i12)>3)"),
        (&format!("¬ {ALL3} T_(ijk)=3"), &format!("¬ {ALL3} T_(ijk)>1")),
    ]);
    says(&[
        (&format!("{t} ; {ALL3} T_(ijk)=T_(jik)"), "(i, j, k) = (1, 2, 2) のとき、左が 5、右が 4"),
        (&format!("{t} ; {ALL3} T_(ijk)=T_(ikj)"), "8 個の番号の組すべてで"),
        (&format!("{t} ; @forall(i∈⦃1,2,3⦄) T_(i11)>0"), "範囲の外"),
    ]);
    // 断面で決めたテンソル・式で決めたテンソル
    pairs(&format!("{AB} ; T_(::1)=A ; T_(::2)=B"), &[("@forall(i∈⦃1,2⦄) @forall(j∈⦃1,2⦄) T_(ij1)=A_(ij)", "@forall(i∈⦃1,2⦄) @forall(j∈⦃1,2⦄) T_(ij2)=A_(ij)")]);
    pairs(&format!("{UVW} ; S=u⊗v⊗w"), &[(&format!("{ALL3} S_(ijk)=u_(i)v_(j)w_(k)"), &format!("{ALL3} S_(ijk)=v_(i)u_(j)w_(k)"))]);
    pairs(AB, &[
        ("@forall(i∈⦃1,2⦄) @forall(k∈⦃1,2⦄) @falling(AB,ik) = @sum(j,1,2) A_(ij)B_(jk)", "@forall(i∈⦃1,2⦄) @forall(k∈⦃1,2⦄) @falling(AB,ik) = @sum(j,1,2) B_(ij)A_(jk)"),
        ("@forall(i∈⦃1,2⦄) @forall(j∈⦃1,2⦄) B_(ij)=B_(ji)", "@forall(i∈⦃1,2⦄) @forall(j∈⦃1,2⦄) A_(ij)=A_(ji)"),
    ]);
}

/// 成分ごとの不等式と、番号を動かす最大・最小
#[test]
fn inequalities_and_extremes() {
    let t = format!("{UVW} ; T=u⊗v⊗w");
    pairs(&t, &[
        ("T_(ijk)>0", "T_(ijk)>=16"),
        ("15<=T_(ijk)<=48", "15<T_(ijk)<=48"),
        ("T_(ijk)<=u_(i)v_(j)w_(k)", "T_(ijk)<u_(i)v_(j)w_(k)"),
        ("@max(i∈ℝ) @max(j∈ℝ) @max(k∈ℝ) T_(ijk)=48", "@max(i∈ℝ) @max(j∈ℝ) @max(k∈ℝ) T_(ijk)=40"),
        ("T_121=20", "T_121=21"),
    ]);
    values(&texts(&with(&t, &[("@max(i∈ℝ) @max(j∈ℝ) @max(k∈ℝ) T_(ijk)", "48"), ("@min(i∈ℝ) @min(j∈ℝ) @min(k∈ℝ) T_(ijk)", "15"), ("@choicemax(i) T_(i11)", "30"), ("@lpnorm(T,1)", "231"), ("@lpnorm(T,∞)", "48")])));
    values(&[
        ("A=⟦1,-2;3,-4⟧ ; @choicemax(i) @sumset(j; ⊤) abs(A_(ij))", "7"),
        ("A=⟦1,-2;3,-4⟧ ; @max(i∈ℤ∩[1,2]) @sum(j,1,2) abs(A_(ij))", "7"),
        ("A=⟦1,-2;3,-4⟧ ; @choicemax(i∈⦃1,2⦄) A_(i1)", "3"),
        ("p=(1,5,3) ; @choicemax(i) p_(i)", "5"),
        ("a=0.5 ; u=(1,a) ; T=u⊗u⊗u ; @min(i∈ℝ) @min(j∈ℝ) @min(k∈ℝ) T_(ijk)", "\\frac{1}{8}"),
    ]);
    pairs("A=⟦1,2;3,4⟧", &[("A_(ij)>0", "A_(ij)>=2")]);
    pairs("u=(1,2^(1/2)) ; T=u⊗u⊗u", &[("T_(ijk)<=2 sqrt(2)", "T_(ijk)<2 sqrt(2)")]);
    pairs(&format!("{t} ; S=T-20T"), &[("@lpnorm(S,1)=@sumset((i,j,k); ⊤) abs(S_(ijk))", "@lpnorm(S,1)=@sumset((i,j,k); ⊤) S_(ijk)")]);
    // 未定の成分があれば、真とは言わない。決まった成分で外れれば偽
    let open = "A=⟦1,2;3,4⟧ ; T_(::1)=A ; T_(::3)=A";
    says(&texts(&with(open, &[("T_(ijk)>0", "真か偽か決められません"), ("T_(ijk)>1", "成り立たない（偽）"), ("@max(i∈ℝ) @max(j∈ℝ) @max(k∈ℝ) T_(ijk)", "未定")])));
    // 断面のノルムは : で。文字の残った成分のノルムは決まらない
    says(&[(&format!("{open} ; @norm(T_(ij1))"), "決まりません")]);
    values(&[(&format!("{open} ; @lpnorm(T_(::1),1)"), "6")]);
}

/// 対称化・交代化・行列式を、置換の和の定義のままで
#[test]
fn sums_over_permutations() {
    let t = "T_(ijk)=i+2jk^(2), i,j,k∈⦃1,2,3⦄ ; S={Sym} (T) ; R={Alt} (T)";
    let sum = "((1)/(3!)) @sumset(sigma; sigma∈S_3)";
    let term = "T_(sigma (1) sigma (2) sigma (3))";
    // Σ sgn σ · 2σ(2)σ(3)² = 4
    pairs(t, &[(&format!("R_123={sum} sign ( sigma ){term}"), &format!("R_123={sum} {term}")), (&format!("S_(1,2,3)={sum} {term}"), &format!("S_(1,2,3)={sum} sign ( sigma ){term}"))]);
    values(&texts(&with(t, &[(&format!("@sumset(sigma; sigma∈S_3) sign ( sigma ){term}"), "4"), ("R_123", "\\frac{2}{3}")])));
    pairs("u=(1,2,3) ; v=(1,4,9) ; w=(1,1,1) ; T=u⊗v⊗w ; A=⟦1,2,3;1,4,9;1,1,1⟧", &[(&format!("@sumset(sigma; sigma∈S_3) sign ( sigma ){term}=@det A"), &format!("@sumset(sigma; sigma∈S_3) {term}=@det A"))]);
}

/// どのベクトル・どの数でも成り立つ等式（多重線形）
#[test]
fn multilinear_identities() {
    let plane = "([-∞,∞]×[-∞,∞])";
    let every = |plane: &str| format!("@forall(u∈{plane}) @forall(v∈{plane}) @forall(w∈{plane})");
    for all in [every(plane), every("[-∞,∞]×[-∞,∞]")] {
        pairs("T_(ijk)=i jk, i,j,k∈⦃1,2⦄ ; S_(ijk)=i+jk, i,j,k∈⦃1,2⦄", &[
            (&format!("{all} T(u,v,w)=T(v,u,w)"), &format!("{all} S(u,v,w)=S(v,u,w)")),
            (&format!("{all} S(u,v,w)=@sumset((i,j,k); ⊤) S_(ijk)u_(i)v_(j)w_(k)"), &format!("{all} S(u,v,w)=@sumset((i,j,k); ⊤) S_(ijk)v_(i)u_(j)w_(k)")),
        ]);
    }
    let t = "T_(ijk)=i jk, i,j,k∈⦃1,2⦄";
    pairs(t, &[("T(ap+bq,r,s)=aT(p,r,s)+bT(q,r,s)", "T(ap+bq,r,s)=aT(p,r,s)+T(q,r,s)")]);
    pairs(&format!("{t} ; p=(1,2) ; q=(3,-1)"), &[("@forall(a) @forall(b) T(ap+bq,q,q)=aT(p,q,q)+bT(q,q,q)", "@forall(a) @forall(b) T(ap+bq,q,q)=aT(p,q,q)-bT(q,q,q)")]);
}

/// 形の行だけのテンソルは、成分が全部未定
#[test]
fn only_a_shape() {
    says(&texts(&with("T∈ℝ^(2×2×2)", &[("T", "2×2×2 のテンソル"), ("T", "未定"), ("T_(1,1,1)", "未定"), ("T_(1,1,3)", "範囲の外"), ("T_(ijk)=T_(jik)", "決められません"), ("T(p,q,s)", "未定")])));
    values(&[("T∈ℝ^(2×3×4) ; {size} (T)", "24"), ("T∈ℝ^(2×3×4) ; {shape} (T)", "(2,3,4)")]);
}

/// 内積 ⟨T, u⊗v⊗w⟩ は、T(u,v,w) と同じ
#[test]
fn inner_products() {
    let t = "u=(1,-1) ; v=(2,3) ; w=(1,4) ; T_(ijk)=i jk, i,j,k∈⦃1,2⦄";
    pairs(t, &[("T(u,v,w)=@dot(T,u⊗v⊗w)", "T(u,v,w)=@dot(T,u⊗w⊗w)"), ("abs(T(u,v,w))<=@lpnorm(T,F)@norm(u)@norm(v)@norm(w)", "abs(T(u,v,w))>@lpnorm(T,F)@norm(u)@norm(v)@norm(w)")]);
}

/// 同じ左辺の 2 つ目の行は、確かめる等式（行列の大きさの行でも）
#[test]
fn second_rows_are_checked() {
    pairs("u=(1,2) ; M_(ij)=u_(i)u_(j)", &[("M_(ij)=ij", "M_(ij)=i+j")]);
    pairs("M_(ij)=i j,1<=i<=2,1<=j<=3", &[("M_(ij)=((i j))", "M_(ij)=i+j")]);
    pairs("T_(ijk)=i jk, i,j,k∈⦃1,2⦄", &[("T_(ijk)=ijk", "T_(ijk)=i+j+k"), ("T_122=4", "T_122=5")]);
}

/// 大きさの違う 2 つのテンソルの縮約を、3 通りの書き方で
#[test]
fn contractions_in_three_ways() {
    let gx = "G_(ij)=i+j,1<=i<=3,1<=j<=3 ; X_(jkl)=j k-l,1<=j<=3,1<=k<=2,1<=l<=2";
    for y in ["Y={einsum} (\"ij,jkl->ikl\",G,X)", "Y_(ikl)=@sumset(j; ⊤) G_(ij)X_(jkl)", "Y_(ikl)=@sum(j,1,3) G_(ij)X_(jkl)"] {
        let base = format!("{gx} ; {y}");
        // Σ_j (2+j)(j−2) = Σ j²−4 = 2
        values(&[(&format!("{base} ; Y_(2,1,2)"), "2")]);
        pairs(&base, &[("Y_(ikl)=G_(i1)X_(1kl)+G_(i2)X_(2kl)+G_(i3)X_(3kl)", "Y_(ikl)=@sumset(j; ⊤) G_(ij)X_(jlk)")]);
    }
    pairs("a=(1,0,2) ; b=(1,1) ; c=(3,-1) ; T=2a⊗b⊗c", &[
        ("T(*,b,c)=40a", "T(*,b,c)=20a"),
        ("@sumset((j,k); ⊤) T_(ijk)b_(j)c_(k)=40a_(i)", "@sumset((j,k); ⊤) T_(ijk)b_(j)c_(k)=41a_(i)"),
        ("@lpnorm(T,F)=2@norm(a)@norm(b)@norm(c)", "@lpnorm(T,F)=@norm(a)@norm(b)@norm(c)"),
        ("T_(ijk)=2a_(i)b_(j)c_(k)", "T_(ijk)=a_(i)b_(j)c_(k)"),
    ]);
}

/// テンソルでない読みを変えない: 押し出し f_*μ・番号の表・集合・クロネッカー積の成分
#[test]
fn neighbours_stay_right() {
    let push = "f(x)=x^(2) ; nu =f_(*)( @restrict({lambda},[0,1]) )";
    let got = whole(&format!("{push} ; nu ([0,1/4])"));
    assert!(!got.starts_with("誤り"), "{got}");
    // 番号の表（7×7）は、今までの図のまま
    let table = "a=2 ; T_(ijk)= @indicator( @cases(1, i=j=k; 0) ),1<=i<=7,1<=j<=7,1<=k<=7 ; M_(ij)= @sum(k,1,a) T_(ijk),1<=i<=7,1<=j<=7";
    let (c, row, ..) = ctx(table);
    assert!(c.plot(&row).is_ok(), "{}", whole(table));
    for (cell, want) in [("M_(2,2)", 1.0), ("M_(3,3)", 0.0), ("M_(1,2)", 0.0)] {
        let (c, row, ..) = ctx(&format!("{table} ; {cell}"));
        assert_eq!(c.mesh(&row).values()[5], want, "{cell}");
    }
    // 行列・集合・微分の行に、テンソルの読みを広げない（どれも今までの道が答える）
    values(&[
        ("F(x,y)=(x^(2)-y,xy) ; p=(1,2) ; w=(3,4) ; F_(*p)(w)", "(2,10)"),
        ("u=(1,0,1,1) ; abs(⦃k∣(k∈⦃1,2,3,4⦄)∧(u_(k)=1)⦄)", "3"),
        ("f(x)=x^(3) ; D_({sym})f(2)", "12"),
    ]);
    holds(&["S=⦃((1)/(n))∣n∈ℕ⦄ ; B=@cl(S) ; 0∈B"]);
    let (c, row, ..) = ctx("m=4 ; T_(ijk)=i j k,1<=i<=m,1<=j<=m,1<=k<=m ; M_(ij)(a)=@sum(k,1,a) T_(ijk) ; M_(2,3)(3)");
    assert_eq!(c.mesh(&row).values()[5], 36.0);
    let fuzzy = whole("R=⟦0.4,0.9;0.7,0.2⟧ ; S=⟦0.6,0.3;0.5,0.8⟧ ; Q_(ij)=@choicemax(k) min(R_(ik),S_(kj))");
    assert!(!fuzzy.starts_with("真か偽か") && !fuzzy.starts_with("誤り"), "{fuzzy}");
    // 集合としても使う
    let set = "T=⦃((i,j,k),ijk)∣i,j,k∈⦃1,2⦄⦄";
    values(&texts(&with(set, &[("{count} (T)", "8"), ("T_(2,2,1)", "4")])));
    values(&texts(&with("A=⟦1,2;3,4⟧ ; T=A⊗A", &[("T_23", "6"), ("T_(2,3)", "6"), ("T_(4,4)", "16")])));
}

/// 教科書の定義 $u\otimes v=uv^{\mathsf T}$: ⊗ で作った成分を、相手が同じ大きさの行列のときだけ行列の形に並べて比べる
#[test]
fn the_product_of_two_vectors_is_the_matrix_u_v_transposed() {
    let (a, b) = ("u=(1,2) ; v=(3,1)", "p=(1,0,2) ; q=(5,-1)");
    let kind = |t: String| whole(&t).split(' ').next().unwrap_or_default().to_string();
    for t in [format!("{a} ; u⊗v=uv^(T)"), format!("{a} ; uv^(T)=u⊗v"), format!("{a} ; u⊗v=⟦3,1;6,2⟧"), format!("{a} ; A=u⊗v ; A=uv^(T)"), format!("{b} ; p⊗q=pq^(T)"), format!("{a} ; u⊗v-v⊗u=uv^(T)-vu^(T)"), format!("{a} ; 2u⊗v=2uv^(T)")] {
        assert_eq!(kind(t.clone()), "成り立つ（真）", "{t}");
    }
    for t in [format!("{a} ; u⊗v=vu^(T)"), format!("{a} ; u⊗v=⟦3,6;1,2⟧"), format!("{b} ; p⊗q=2pq^(T)"), format!("{a} ; u⊗v+v⊗u=uv^(T)")] {
        assert!(kind(t.clone()).starts_with("成り立たない（偽）"), "{t}: {}", whole(&t));
    }
    // 大きさの合わない行列・ただの 4 つ組とは、今までどおり比べない
    assert!(whole(&format!("{b} ; p⊗q=qp^(T)")).starts_with("誤り") && whole("(3,1,6,2)=⟦3,1;6,2⟧").starts_with("誤り"));
}
