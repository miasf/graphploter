//! 番号と範囲を付けた定義の族（`textbook/index_rows.rs`・`views/index_rows.rs`）。答えは手計算。
//!
//! 行は計算エンジンの文。`定義 ; 定義 ; 見る行`（`a=2` の形はスライダー）
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn ctx(text: &str) -> (Sets, String) {
    let mut parts: Vec<&str> = text.split(" ; ").collect();
    let row = parts.pop().unwrap().to_string();
    let mut c = Sets::new();
    for p in parts {
        c = match p.split_once('=').filter(|(n, _)| n.trim().chars().all(|c| c.is_alphanumeric() || c == '_')).and_then(|(n, v)| Some((n.trim(), v.trim().parse::<f64>().ok()?))) {
            // 番号の付いた数 F_1=1 は、画面ではスライダー F1
            Some((n, v)) => c.slider(&n.replace('_', ""), v),
            None => c.def(p),
        };
    }
    (c, row)
}

/// 行の値（点なら成分ごと）。誤りなら、その文
fn value(text: &str) -> Result<Vec<f64>, String> {
    let (c, row) = ctx(text);
    let kind = c.read(&row)?;
    let v = c.mesh(&row).values();
    if v.len() < 6 {
        return Err(format!("値がありません（{kind}）"));
    }
    let n = if kind == "点" { v.len().saturating_sub(5) / 2 } else { 1 };
    Ok((0..n).map(|k| v[5 + 2 * k]).collect())
}

#[track_caller]
fn values(rows: &[(&str, &[f64])]) {
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|(row, want)| {
            let got = value(row);
            let same = got.as_ref().is_ok_and(|g| g.len() >= want.len() && g.iter().zip(*want).all(|(a, b)| (a - b).abs() <= 1e-9 * b.abs().max(1.0)));
            (!same).then(|| format!("{row}\n    答え {want:?}、値 {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{} 件:\n{}", wrong.len(), wrong.join("\n"));
}

/// 誤りの文に、書いた言葉が入っているか（値を出さないこと）
#[track_caller]
fn refused(rows: &[(&str, &str)]) {
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|(row, want)| {
            let got = value(row);
            (!got.as_ref().is_err_and(|e| e.contains(want))).then(|| format!("{row}\n    「{want}」のはずが {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{} 件:\n{}", wrong.len(), wrong.join("\n"));
}

/// 種類の文と、図の注
fn whole(text: &str) -> String {
    let (c, row) = ctx(text);
    match c.plot(&row) {
        Err(e) => format!("誤り: {e}"),
        Ok(p) => {
            let notes = if let graph_core::equation::Plot::Scene(s) = &p { s.notes.join(" ／ ") } else { String::new() };
            format!("{} ／ {notes}", c.read(&row).unwrap_or_default())
        }
    }
}

#[track_caller]
fn says(rows: &[(&str, &str)]) {
    let wrong: Vec<String> = rows.iter().map(|(r, w)| (r, w, whole(r))).filter(|(_, w, g)| !g.contains(*w)).map(|(r, w, g)| format!("{r}\n    「{w}」のはずが {g}")).collect();
    assert!(wrong.is_empty(), "{} 件:\n{}", wrong.len(), wrong.join("\n"));
}

/// 範囲の書き方のどれでも同じ値・同じ端。端の番号は入り、その外は誤り
#[test]
fn ranges() {
    let rows = ["1<=i<=m", "i=[1,…],m", "i=[1,2,…],m", "i=[1,…,5]", "(i∈ℤ)∧(1<=i<=m)", "1<=i<m+1, i∈ℤ", "i∈⦃1,2,3,4,5⦄", "i∈J"];
    for r in rows {
        let head = format!("m=5 ; J=⦃1,2,3,4,5⦄ ; c=2 ; q_(i)=3i+c,{r}");
        values(&[(&format!("{head} ; q_1"), &[5.0]), (&format!("{head} ; q_(5)"), &[17.0]), (&format!("{head} ; @sum(k,1,5) q_(k)"), &[55.0]), (&format!("{head} ; q_(m-1)"), &[14.0])]);
        refused(&[(&format!("{head} ; q_0"), "範囲の外"), (&format!("{head} ; q_(6)"), "範囲の外"), (&format!("{head} ; q_(m+1)"), "範囲の外"), (&format!("{head} ; @sum(k,1,6) q_(k)"), "範囲の外"), (&format!("{head} ; q_(3/2)"), "整数")]);
    }
    // 0 から・飛び飛び・とびとびの集合
    values(&[
        ("m=5 ; q_(i)=3i,0<=i<m ; q_0", &[0.0]),
        ("m=5 ; q_(i)=3i,0<=i<m ; q_4", &[12.0]),
        ("q_(i)=3i,i=[2,5,…,11] ; q_8", &[24.0]),
        ("q_(i)=3i,i∈⦃2,3,7⦄ ; q_7", &[21.0]),
        ("m=5 ; J=⦃j∣(j∈ℤ)∧(0<=j<=m-1)⦄ ; q_(i)=3i,i∈J ; q_0", &[0.0]),
        ("q_(i)=3i,i≠2,1<=i<=4 ; q_3", &[9.0]),
    ]);
    refused(&[
        ("m=5 ; q_(i)=3i,0<=i<m ; q_5", "範囲の外"),
        ("m=5 ; q_(i)=3i,0<=i<m ; q_(-1)", "範囲の外"),
        ("q_(i)=3i,i=[2,5,…,11] ; q_7", "範囲の外"),
        ("q_(i)=3i,i∈⦃2,3,7⦄ ; q_4", "範囲の外"),
        ("m=5 ; J=⦃j∣(j∈ℤ)∧(0<=j<=m-1)⦄ ; q_(i)=3i,i∈J ; q_5", "範囲の外"),
        ("q_(i)=3i,i≠2,1<=i<=4 ; q_2", "範囲の外"),
    ]);
}

/// n を変えると、範囲の端も変わる
#[test]
fn moving_end() {
    values(&[("m=3 ; q_(i)=i^2,1<=i<=m ; q_3", &[9.0]), ("m=4 ; q_(i)=i^2,1<=i<=m ; q_4", &[16.0]), ("m=4 ; q_(i)=i^2,1<=i<=m ; @sumset(i; ⊤) q_(i)", &[30.0]), ("m=3 ; q_(i)=i^2,1<=i<=m ; @sumset(i; ⊤) q_(i)", &[14.0])]);
    refused(&[("m=3 ; q_(i)=i^2,1<=i<=m ; q_4", "範囲の外")]);
}

/// 座標の文字 x・点の族・場合分け
#[test]
fn points_and_coordinates() {
    values(&[
        ("m=4 ; x_(i)=i+1,1<=i<=m ; x_3", &[4.0]),
        ("m=4 ; x_(i)=i+1,1<=i<=m ; @sum(i,1,m) x_(i)", &[14.0]),
        ("m=4 ; p_(j)=(j,j^2),0<=j<m, j∈ℤ ; p_3", &[3.0, 9.0]),
        ("m=4 ; p_(j)=(j,j^2),0<=j<m, j∈ℤ ; ((1)/(m)) @sum(j,0,m-1) p_(j)", &[1.5, 3.5]),
        ("m=4 ; p_(j)=(3j,4j),0<=j<m ; D_(ij)=@lpnorm(p_(i)-p_(j),2) ; D_(0,3)", &[15.0]),
        ("q_(i)=@cases(i, i%%2=1; -i, i%%2=0),1<=i<=9 ; @sum(i,1,4) q_(i)", &[-2.0]),
    ]);
    // 範囲の外の x_3 を、座標 z と読まない
    refused(&[("m=2 ; x_(i)=i+1,1<=i<=m ; x_3", "範囲の外"), ("m=2 ; x_(i)=i+1,1<=i<=m ; x_(m+1)", "範囲の外"), ("m=4 ; p_(j)=(3j,4j),0<=j<m ; D_(ij)=@lpnorm(p_(i)-p_(j),2) ; D_(0,4)", "範囲の外")]);
}

/// 番号 2 つ以上: 並べ替え・カンマ・1 桁の並び・和
#[test]
fn many_indices() {
    let t = "J=⦃0,1,2⦄ ; T_(ijkl)=1000i+100j+10k+l, (i,j,k,l)∈J^(4)";
    values(&[
        (&format!("{t} ; T_(2,0,1,2)"), &[2012.0]),
        (&format!("{t} ; T_2012"), &[2012.0]),
        (&format!("{t} ; U_(ijkl)=T_(ljki) ; U_(2,0,1,0)"), &[12.0]),
        (&format!("{t} ; U_(ijkl)=T_(ljki) ; U_(0,0,1,2)"), &[2010.0]),
        (&format!("{t} ; @sumset(k; ⊤) T_(1 0 k 0)"), &[3030.0]),
        ("m=4 ; T_(ijk)=i j k,1<=i<=m,1<=j<=m,1<=k<=m ; M_(ij)(a)=@sum(k,1,a) T_(ijk) ; M_(2,3)(3)", &[36.0]),
        ("m=4 ; T_(ijk)=i j k,1<=i<=m,1<=j<=m,1<=k<=m ; M_(ij)(a)=@sum(k,1,a) T_(ijk) ; M_(2,3)(2)", &[18.0]),
        ("T_(ij)=i+10j ; T_(-3,2)", &[17.0]),
        ("T_(ijk)={varepsilon}_(ijk), i,j,k∈⦃1,2,3⦄ ; T_(2,3,1)", &[1.0]),
        ("T_(ijk)={varepsilon}_(ijk), i,j,k∈⦃1,2,3⦄ ; T_(2,1,3)", &[-1.0]),
        ("A_(ij)= @cdiff(ij),0<=i<=2,0<=j<=2 ; A_(1,1)", &[1.0]),
        ("A_(ij)= @cdiff(ij),0<=i<=2,0<=j<=2 ; A_(1,2)", &[0.0]),
        ("m=4 ; T_(ij)=10i+j,1<=i<j<=m ; T_(2,4)", &[24.0]),
    ]);
    refused(&[
        (&format!("{t} ; T_(3,0,0,0)"), "範囲の外"),
        (&format!("{t} ; T_(0,0,0,-1)"), "範囲の外"),
        (&format!("{t} ; T_(1,2)"), "番号は 4 個"),
        (&format!("{t} ; T_201"), "番号は 4 個"),
        (&format!("{t} ; U_(ijkl)=T_(ljki) ; U_(0,0,0,3)"), "範囲の外"),
        ("m=4 ; T_(ijk)=i j k,1<=i<=m,1<=j<=m,1<=k<=m ; M_(ij)(a)=@sum(k,1,a) T_(ijk) ; M_(2,3)(5)", "範囲の外"),
        ("m=4 ; T_(ij)=10i+j,1<=i<j<=m ; T_(4,2)", "範囲の外"),
        ("m=4 ; T_(ij)=10i+j,1<=i<j<=m ; T_(2,2)", "範囲の外"),
        ("m=4 ; T_(ij)=10i+j,1<=i<j<=m ; @sumset(j; ⊤) T_(1j)", "範囲を書いてください"),
    ]);
}

/// 番号 2 つの行列との境目: 0 からの範囲・大きさ 6 を超える範囲も、番号のまま
#[test]
fn beside_matrices() {
    values(&[
        ("m=4 ; T_(ij)=i+10j,0<=i<m,0<=j<m ; T_(1,2)", &[21.0]),
        ("m=4 ; T_(ij)=i+10j,0<=i<m,0<=j<m ; T_(0,0)", &[0.0]),
        ("m=4 ; T_(ij)=i+10j,1<=i<=m,1<=j<=m ; T_(1,2)", &[21.0]),
        ("m=9 ; T_(ij)=i+10j,1<=i<=m,1<=j<=m ; T_(9,8)", &[89.0]),
        ("A=⟦1,2;3,4⟧ ; A_(2,1)", &[3.0]),
        ("m=2 ; T_(ij)=i+10j,1<=i<=m,1<=j<=m ; T_(2,1)-T_(1,2)", &[-9.0]),
        // 名前だけで使えば、範囲の番号を並べた行列
        ("m=2 ; T_(ij)=i+10j+1,0<=i<m,0<=j<m ; @det(T)+0m", &[-10.0]),
    ]);
    refused(&[
        ("m=4 ; T_(ij)=i+10j,0<=i<m,0<=j<m ; T_(4,0)", "範囲の外"),
        ("m=9 ; T_(ij)=i+10j,1<=i<=m,1<=j<=m ; T_(10,8)", "範囲の外"),
        ("A=⟦1,2;3,4⟧ ; A_(ij)=i+j,0<=i<=2,0<=j<=2", "ほかの行"),
        ("T_(ij)=i+j ; T+1", "番号 2 個の族"),
        ("m=3 ; q_(i)=i,1<=i<=m ; q+1", "番号 1 個の族"),
    ]);
}

/// 剰余の番号は n で回る。別に決めた 1 つの値は、範囲の外でだけ使う
#[test]
fn cyclic_and_single() {
    values(&[
        ("m=5 ; w_(i)=i^2,i∈ℤ/mℤ ; w_(7)", &[4.0]),
        ("m=5 ; w_(i)=i^2,i∈ℤ/mℤ ; w_(-1)", &[16.0]),
        ("m=6 ; w_(i)=i^2,i∈ℤ/mℤ ; w_(7)", &[1.0]),
        ("F_0=0 ; F_1=1 ; F_(k)=F_(k-1)+F_(k-2),k>=2 ; F_(50)", &[12586269025.0]),
    ]);
    refused(&[("F_(k)=F_(k-1)+F_(k-2),k>=2 ; F_(5)", "範囲の外"), ("q_2=7 ; q_(i)=i,1<=i<=4 ; q_2", "別に")]);
}

/// 右辺が集合の族
#[test]
fn sets_by_index() {
    let c = Sets::new().slider("m", 4.0).def("C_(i)=[2i,2i+1),0<=i<m");
    assert_eq!(c.inside("C_3", &[5.9, 6.0, 6.9, 7.0]), [false, true, true, false]);
    refused(&[("m=4 ; C_(i)=[2i,2i+1),0<=i<m ; C_4", "範囲の外"), ("m=4 ; C_(ij)=[i,i+1)×[2j,2j+2),0<=i<m,0<=j<m ; C_(1,4)", "範囲の外")]);
    let c = Sets::new().def("C_(ij)=[i,i+1)×[2j,2j+2)");
    assert_eq!(c.inside("C_(1,2)", &[(1.0, 4.0), (1.5, 5.9), (2.0, 4.0), (1.5, 6.0)]), [true, true, false, false]);
}

/// 範囲が大きくても、使う番号だけ
#[test]
fn large_ranges() {
    values(&[("q_(i)=2i,1<=i<=10^(12) ; q_(999999999999)", &[1999999999998.0]), ("q_(i)=i,1<=i<=3000 ; @sum(i,1,3000) q_(i)", &[4501500.0]), ("q_(i)=(i,1),1<=i<=3000 ; @sum(i,1,3000) q_(i)", &[4501500.0, 3000.0])]);
    refused(&[("q_(i)=i,1<=i<=3000 ; @sum(i,0,3000) q_(i)", "範囲の外"), ("q_(i)=i,1<=i<=3000 ; @sum(i,1,3001) q_(i)", "範囲の外")]);
}

/// 番号と同じ名前のスライダーがあっても、Σ の番号は Σ のもの。今までの数列も
#[test]
fn bound_letters() {
    values(&[
        ("k=3 ; a_(k)=k^2 ; @sum(k,1,3) a_(k)", &[14.0]),
        ("k=3 ; q_(j)=j^2,1<=j<=5 ; @sum(k,1,3) q_(k)", &[14.0]),
        ("k=3 ; q_(j)=j^2,1<=j<=5 ; @sumset(k; k∈⦃1,2⦄) q_(k)", &[5.0]),
        ("k=3 ; q_(j)=j^2,1<=j<=5 ; q_(k)", &[9.0]),
        ("a_(i)=i^2 ; a_3", &[9.0]),
        ("a_1=1 ; a_(i+1)=2a_(i) ; a_5", &[16.0]),
        ("a_(n)=n^2 ; a_4", &[16.0]),
    ]);
}

/// 定義の行の種類の文と、初めの値
#[test]
fn rows_say() {
    says(&[
        ("m=4 ; c=1 ; q_(i)=i+c,1<=i<=m", "） ／ q_1 = 2、q_2 = 3、q_3 = 4、q_4 = 5"),
        ("m=4 ; c=1 ; q_(i)=i+c,1<=i<=m", "q_i の定義（番号の付いた数の族。1 ≤ i ≤ m）"),
        ("m=9 ; q_(i)=i,1<=i<=m", "q_6 = 6、…"),
        ("m=4 ; p_(j)=(j,j^2),0<=j<m", "p_j の定義（番号の付いた点の族。"),
        ("H_(ijk)=i+j k, 1<=i,j,k<=2", "1 ≤ i ≤ 2、1 ≤ j ≤ 2、1 ≤ k ≤ 2"),
        ("T_(ijk)=i+j k, i,j,k∈⦃1,2,3⦄", "図は k = 1 のところ（k のスライダー"),
        ("m=0 ; q_(i)=i,1<=i<=m", "範囲に入る番号がありません"),
    ]);
}

/// 段と番号の 2 つの漸化式。番号は法で回り、段は 0 から
#[test]
fn stages() {
    // 1 段ごとに右へ 1 つ回る: v_i^{(s)} = (i−s) mod 5 の 2 乗
    const TURN: &str = "n=5 ; v_(i)^((0))=i^(2), i=[0,…],n-1 ; v_(i)^((s+1))=v_((i-1)%%n)^((s))";
    // 平均: (1,0,0,0,0,0) から
    const HEAT: &str = "n=6 ; w_(i)^((0))=@indicator( @cases(1, i=0; 0) ), i∈ℤ/nℤ ; w_(i)^((s+1))=((w_(i-1)^((s))+2w_(i)^((s))+w_(i+1)^((s)))/(4))";
    let t = |a: &str, b: &str| format!("{a} ; {b}");
    let (a, b, c, d) = (t(TURN, "v_(0)^((0))"), t(TURN, "v_(0)^((1))"), t(TURN, "v_3^((2))"), t(TURN, "v_(3)^((12))"));
    let (e, f, g, h) = (t(HEAT, "w_(0)^((1))"), t(HEAT, "w_(5)^((1))"), t(HEAT, "w_(-1)^((2))"), t(HEAT, "@sum(i,0,5) w_(i)^((7))"));
    values(&[(&a, &[0.0]), (&b, &[16.0]), (&c, &[1.0]), (&d, &[1.0]), (&e, &[0.5]), (&f, &[0.25]), (&g, &[0.25]), (&h, &[1.0])]);
    let (a, b, c) = (t(TURN, "v_(5)^((1))"), t(TURN, "v_(0)^((-1))"), t(TURN, "v_(2)"));
    refused(&[(&a, "範囲の外"), (&b, "範囲の外"), (&c, "段")]);
}

/// 画面は、見る行そのものも定義の一覧に入れて渡す。自分の写しとぶつからない
#[test]
fn the_row_itself_is_among_the_definitions() {
    const FIRST: &str = "v_(i)^((0))=i^(2), i=[0,…],n-1";
    const NEXT: &str = "v_(i)^((s+1))=v_((i-1)%%n)^((s))";
    let (a, b) = (format!("n=5 ; {FIRST} ; {NEXT} ; {NEXT}"), format!("n=5 ; {FIRST} ; {NEXT} ; {FIRST} ; {NEXT} ; v_(0)^((1))"));
    says(&[(&a, "v_0^{(1)} = 16"), ("m=3 ; q_(i)=i,1<=i<=m ; q_(i)=i,1<=i<=m", "q_3 = 3"), ("m=3 ; q_(i)=i+h,1<=i<=m", "決まっていない文字 h")]);
    values(&[(&b, &[16.0])]);
    // 範囲の重なる、違う 2 行は誤り
    refused(&[("q_(i)=i,1<=i<=4 ; q_(i)=2i,3<=i<=6 ; q_(3)", "2 つの行")]);
    values(&[("q_(i)=i,1<=i<=4 ; q_(i)=2i,5<=i<=6 ; q_(6)", &[12.0]), ("q_(i)=i,1<=i<=4 ; q_(i)=2i,5<=i<=6 ; q_(4)", &[4.0])]);
}

/// 番号が式の標準の単位ベクトル。次元は det の列の数・1_n・法 n から決まる。決まらなければ足りないものを言う
#[test]
fn unit_vectors_by_number() {
    values(&[
        ("S_(ijk)=@det (e_(i),e_(j),e_(k)), i,j,k∈⦃1,2,3⦄ ; S_(2,3,1)", &[1.0]),
        ("S_(ijk)=@det (e_(i),e_(j),e_(k)), i,j,k∈⦃1,2,3⦄ ; S_(3,2,1)", &[-1.0]),
        ("S_(ijk)=@det (e_(i),e_(j),e_(k)), i,j,k∈⦃1,2,3⦄ ; S_(3,2,3)", &[0.0]),
        ("n=4 ; z_(j)=e_(1+(j%%n)), (j∈ℤ)∧(0<=j<=2n) ; @lpnorm(z_(5)-(0,1,0,0),2)", &[0.0]),
        ("n=4 ; z_(j)=e_(1+(j%%n)) ; @lpnorm(z_(6)-(0,0,1,0),2)", &[0.0]),
        ("n=4 ; z_(j)=e_(1+(j%%n)) ; @lpnorm(z_(7)-(0,0,1,0),2)", &[2f64.sqrt()]),
        ("n=5 ; q_(i)=e_(i)-((1)/(n)){one_n}, 1<=i<=n ; @lpnorm(q_(2)-(-0.2,0.8,-0.2,-0.2,-0.2),2)", &[0.0]),
        ("n=5 ; q_(i)=e_(i)-((1)/(n)){one_n}, 1<=i<=n ; d_(ij)=@lpnorm(q_(i)-q_(j),2) ; d_(2,5)", &[2f64.sqrt()]),
        ("n=5 ; q_(i)=e_(i)-((1)/(n)){one_n}, 1<=i<=n ; d_(ij)=@lpnorm(q_(i)-q_(j),2) ; d_(3,3)", &[0.0]),
    ]);
    refused(&[
        ("n=5 ; q_(i)=e_(i)-((1)/(n)){one_n}, 1<=i<=n ; q_(6)", "範囲の外"),
        ("z_(j)=e_(j+1), j∈ℤ", "次元"),
    ]);
}

/// 点の族から作った点に、名前を付ける。長さを数の名前と間違えない
#[test]
fn named_points() {
    const P: &str = "n=4 ; p_(j)=(cos (2 pi j/n)+1, sin (2 pi j/n), 2), j=[0,…],n-1";
    let t = |b: &str| format!("{P} ; {b}");
    let (a, b, c) = (t("m=((1)/(n)) @sum(j,0,n-1) p_(j) ; m"), t("m=((1)/(n)) @sum(j,0,n-1) p_(j) ; @lpnorm(m,2)"), t("d=p_(0)-p_(2) ; @lpnorm(d,2)"));
    values(&[(&a, &[1.0, 0.0, 2.0]), (&b, &[5f64.sqrt()]), (&c, &[2.0]), ("q_(k)=(k,2k,3) ; m=q_(1)+q_(2) ; @lpnorm(m,2)", &[81f64.sqrt()])]);
}

fn scene(text: &str) -> graph_core::scene::Scene {
    let (c, row) = ctx(text);
    match c.plot(&row) {
        Ok(graph_core::equation::Plot::Scene(s)) => *s,
        Ok(_) => panic!("{text}: 図ではない"),
        Err(e) => panic!("{text}: {e}"),
    }
}

/// 番号 1 つは点の列、2 つは表、3 つからは止めた面、点の族は点の集まり
#[test]
fn rows_draw() {
    use graph_core::{raster::RasterKind, scene::Cells};
    // 表の a 行 b 列（上・左から 0 で数える）。値ごとの色なら、説明の字を数に戻す
    let cell = |c: &Cells, a: usize, b: usize| -> f64 {
        let r = &c.raster;
        let v = r.data[(r.h - 1 - a) * r.w + b];
        if v.is_nan() { f64::NAN } else if r.kind == RasterKind::Class { r.labels.get(v as usize).and_then(|t| t.replace('−', "-").parse().ok()).unwrap_or(f64::NAN) } else { f64::from(v) }
    };
    let s = scene("x_(i)=i^(2), 2<=i<=5");
    assert_eq!(s.points[0].points, [2.0, 4.0, 0.0, 3.0, 9.0, 0.0, 4.0, 16.0, 0.0, 5.0, 25.0, 0.0]);
    let s = scene("n=3 ; H_(ij)=10i+j, 0<=i<n, 0<=j<=n");
    let c = s.cells.as_ref().unwrap();
    assert_eq!((c.raster.h, c.raster.w), (3, 4));
    assert_eq!((cell(c, 1, 2), cell(c, 2, 0), cell(c, 0, 3)), (12.0, 20.0, 3.0));
    // 範囲に入らない升は空
    let s = scene("H_(ij)=10i+j, 1<=i<j<=3");
    let c = s.cells.as_ref().unwrap();
    assert_eq!((c.raster.h, c.raster.w, cell(c, 0, 1), cell(c, 1, 1), cell(c, 1, 0).is_nan()), (2, 2, 13.0, 23.0, true));
    // 3 つ目の番号は、下の端か、同じ名前のスライダー
    let s = scene("H_(ijk)=100k+10i+j, 1<=i,j,k<=3");
    assert_eq!(cell(s.cells.as_ref().unwrap(), 2, 1), 132.0);
    assert!(s.notes.iter().any(|n| n.contains("k = 1") && n.contains("スライダー")), "{:?}", s.notes);
    let s = scene("k=3 ; H_(ijk)=100k+10i+j, 1<=i,j,k<=3");
    assert_eq!(cell(s.cells.as_ref().unwrap(), 2, 1), 332.0);
    let s = scene("k=7 ; H_(ijk)=100k+10i+j, 1<=i,j,k<=3");
    assert!(s.cells.is_none() && s.notes.iter().any(|n| n.contains("範囲の外")), "{:?}", s.notes);
    let s = scene("n=6 ; p_(j)=(cos (2 pi j/n), sin (2 pi j/n)), 0<=j<n");
    assert_eq!(s.points[0].points.len(), 18);
    assert!(s.cells.is_none());
}

/// 行 `n` 番目を見たときの、升目の左右の端
fn board(rows: &[&str], n: usize) -> [f64; 2] {
    let c = rows.iter().fold(Sets::new(), |c, r| c.def(r));
    let Ok(graph_core::equation::Plot::Scene(s)) = c.plot(rows[n]) else { panic!("{} が図でない", rows[n]) };
    let r = s.cells.as_ref().unwrap_or_else(|| panic!("{} に表が無い", rows[n])).raster.rect;
    [r[0], r[1]]
}

/// 表になる族が 2 つ以上あれば、式の一覧の順に、重ならないように左から並べる
#[test]
fn tables_stand_side_by_side() {
    let t = "T_(ijk)=i+j-k,1<=i<=3,1<=j<=4,1<=k<=3";
    let u = "U_(ijk)=T_(kji),1<=i<=3,1<=j<=4,1<=k<=3";
    let v = "V_(ij)=i*j,0<=i<=7,2<=j<=8";
    let rows = [t, "a_(i)=i^2,1<=i<=5", u, "p_(ij)=(i,j),1<=i<=9,1<=j<=9", v];
    let [a, b, c] = [board(&rows, 0), board(&rows, 2), board(&rows, 4)];
    assert_eq!(a, [0.5, 4.5]);
    // 見出しの 1 列と、あいだの 1 列
    assert_eq!([b[0] - a[1], b[1] - b[0]], [2.0, 4.0]);
    assert_eq!([c[0] - b[1], c[1] - c[0]], [2.0, 7.0]);
    // 1 つだけなら、番号のとおりの所
    assert_eq!(board(&[t], 0), [0.5, 4.5]);
    assert_eq!(board(&[v], 0), [1.5, 8.5]);
    // 後ろに足しても、前の表は動かない。数でない族・番号 1 つの族は場所を取らない
    assert_eq!(board(&[t, u], 0), a);
    assert_eq!(board(&[t, u], 1), b);
}
