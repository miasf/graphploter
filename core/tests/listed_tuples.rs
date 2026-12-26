//! 組・行列の中の … と、番号で並べた組 `@tupleof(i,1,n)(…)`（`textbook/fills.rs`）。答えは手計算。
//!
//! 行は計算エンジンの文。`定義 ; 定義 ; 見る行`（`a=2` の形はスライダー）
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn ctx(text: &str) -> (Sets, String) {
    let mut parts: Vec<&str> = text.split(" ; ").collect();
    let row = parts.pop().unwrap().to_string();
    let c = parts.into_iter().fold(Sets::new(), |c, p| match p.split_once('=').and_then(|(n, v)| Some((n.trim(), v.trim().parse::<f64>().ok()?))) {
        Some((n, v)) => c.slider(n, v),
        None => c.def(p),
    });
    (c, row)
}

fn value(text: &str) -> Result<f64, String> {
    let (c, row) = ctx(text);
    let kind = c.read(&row)?;
    c.mesh(&row).values().get(5).copied().ok_or(kind)
}

/// 組 `v` の成分の全部（成分の数の次の番号は誤りになること）
fn parts(defs: &str, n: usize) -> Result<Vec<f64>, String> {
    let v = (1..=n).map(|k| value(&format!("{defs} ; v_({k})"))).collect::<Result<Vec<f64>, String>>()?;
    match value(&format!("{defs} ; v_({})", n + 1)) {
        Ok(x) => Err(format!("{} 番目の成分が {x}", n + 1)),
        Err(_) => Ok(v),
    }
}

#[track_caller]
fn tuples(rows: &[(&str, &[f64])]) {
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|(defs, want)| {
            let got = parts(defs, want.len());
            let same = got.as_ref().is_ok_and(|g| g.iter().zip(*want).all(|(a, b)| (a - b).abs() <= 1e-9 * b.abs().max(1.0)));
            (!same).then(|| format!("{defs}\n    答え {want:?}、値 {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{} 件:\n{}", wrong.len(), wrong.join("\n"));
}

#[track_caller]
fn values(rows: &[(&str, f64)]) {
    let wrong: Vec<String> = rows.iter().map(|(r, w)| (r, w, value(r))).filter(|(_, w, g)| !g.as_ref().is_ok_and(|g| (g - *w).abs() <= 1e-9 * w.abs().max(1.0))).map(|(r, w, g)| format!("{r}\n    答え {w}、値 {g:?}")).collect();
    assert!(wrong.is_empty(), "{} 件:\n{}", wrong.len(), wrong.join("\n"));
}

/// 誤りの文に、書いた言葉が入っているか（値を出さないこと）
#[track_caller]
fn refused(rows: &[(&str, &str)]) {
    let wrong: Vec<String> = rows.iter().map(|(r, w)| (r, w, value(r))).filter(|(_, w, g)| !g.as_ref().is_err_and(|e| e.contains(*w))).map(|(r, w, g)| format!("{r}\n    「{w}」のはずが {g:?}")).collect();
    assert!(wrong.is_empty(), "{} 件:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn dots_in_a_tuple_continue_the_written_rule() {
    tuples(&[
        ("v=(1,2,…,6)", &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]),
        ("m=4 ; v=(3,6,…,3m)", &[3.0, 6.0, 9.0, 12.0]),
        ("m=4 ; v=(m,m-1,…,1)", &[4.0, 3.0, 2.0, 1.0]),
        // 等差でない並び: 前は、最後の 2 つの差だけで 1, 2, 4, 6, 8, …, 16 になっていた
        ("v=(1,2,4,…,16)", &[1.0, 2.0, 4.0, 8.0, 16.0]),
        ("k=3 ; v=(1,2,4,…,2^(k))", &[1.0, 2.0, 4.0, 8.0]),
        ("m=4 ; v=(1,4,…,m^2)", &[1.0, 4.0, 9.0, 16.0]),
        ("m=3 ; v=(1,((1)/(2)),…,((1)/(m)))", &[1.0, 0.5, 1.0 / 3.0]),
        // 端の番号は、数える名前のある族・関数・命令でも
        ("m=4 ; s_(i)=i^2+1,1<=i<=m ; v=(s_1,s_2,…,s_(m))", &[2.0, 5.0, 10.0, 17.0]),
        ("m=3 ; f(t)=t^2-t ; v=(f(1),f(2),…,f(m))", &[0.0, 2.0, 6.0]),
        ("m=3 ; v=( cos 1, cos 2,…, cos m)", &[1f64.cos(), 2f64.cos(), 3f64.cos()]),
        ("m=3 ; a=5 ; v=(a,2a,…,m a)", &[5.0, 10.0, 15.0]),
    ]);
}

/// 要素を並べた集合。番号ごとに 1 行ずつ決めた点でも、族でも
#[test]
fn dots_in_a_set_list_its_elements() {
    for defs in ["q_1=(0,0) ; q_2=(1,0) ; q_3=(1,1)", "m=3 ; q_(j)=(sign(j-1),sign(j-1)*(j-2)),1<=j<=m"] {
        for row in ["⦃q_1,…,q_(3)⦄", "⦃q_1,q_2,…,q_(3)⦄"] {
            let (c, row) = ctx(&format!("{defs} ; {row}"));
            for (p, want) in [("(0,0)", "真"), ("(1,1)", "真"), ("(1,2)", "偽"), ("(0,1)", "偽")] {
                let kind = c.read(&format!("{p}∈{row}"));
                assert!(kind.as_ref().is_ok_and(|k| k.contains(want)), "{defs} ; {p}∈{row}: {kind:?}");
            }
            assert!(c.read(&row).is_ok(), "{defs} ; {row}");
        }
    }
    values(&[("m=6 ; f(t)=t^2 ; {count} (⦃f(1),f(2),…,f(m)⦄)+0", 6.0)]);
    refused(&[("⦃1,1,2,…,8⦄", "規則が 1 つに決まりません")]);
}

/// 規則が 1 つに決まらない・終わりの項に届かない並びは、わけを言う
#[test]
fn dots_without_one_rule_are_refused_with_the_reason() {
    refused(&[
        ("(1,1,2,…,8)", "規則が 1 つに決まりません"),
        ("(1,2,1,…,2)", "規則が 1 つに決まりません"),
        ("(2,3,5,7,…,19)", "2, 3, 5, 7"),
        ("(1,3,6,…,21)", "規則を読み取れません"),
        ("(3,6,…,10)", "届きません"),
        ("(1,2,4,…,20)", "20 は並び"),
        ("m=5 ; (1,3,…,m^2+1)", "…"),
        ("m=3 ; s_(i)=i^2,1<=i<=m ; (s_1,…,s_(m+1))", "s_4 は範囲の外です"),
        ("(1,2,…)", "項の数か規則が決まらない"),
        // 引数の並びは今までどおり
        ("m=3 ; f(s_1,…,s_(m))", "…"),
    ]);
}

#[test]
fn dots_in_a_matrix_fill_rows_and_columns() {
    values(&[
        // ヴァンデルモンドの形: 1·2·3·(2−1)(3−1)(3−2)
        ("n=3 ; A=⟦1,2,…,n;1,4,…,n^(2);1,8,…,n^3⟧ ; @det(A)+0", 12.0),
        ("n=4 ; A=⟦1,2,…,n;2,4,…,2n⟧ ; A_(2,3)", 6.0),
        ("m=3 ; A=⟦1;2;…;m⟧ ; A_(3,1)", 3.0),
        // \vdots の行は、上と下の行から
        ("m=3 ; n=4 ; b_(ij)=10i+j,1<=i<=m,1<=j<=n ; B=⟦b_11,…,b_(1n);…,…,…;b_(m1),…,b_(mn)⟧ ; B_(2,3)", 23.0),
        ("m=4 ; n=2 ; b_(ij)=10i+j,1<=i<=m,1<=j<=n ; B=⟦b_11,b_12;b_21,b_22;…,…;b_(m1),b_(m2)⟧ ; B_(3,2)", 32.0),
    ]);
    // 対角に並べた形は、行ごとの規則が決まらない
    refused(&[("n=4 ; ⟦1,0,…,0;0,1,…,0;…,…,…,…;0,0,…,1⟧", "…")]);
}

#[test]
fn a_tuple_over_an_index_range() {
    tuples(&[
        ("m=4 ; s_(i)=i^2,1<=i<=m ; v=@tupleof(i,1,m-1)(s_(i+1)-s_(i))", &[3.0, 5.0, 7.0]),
        ("v=@tupleof(k,0,3)(2^(k))", &[1.0, 2.0, 4.0, 8.0]),
        ("n=3 ; v=@tupleof(j,1,n)(@sum(k,1,j) k)", &[1.0, 3.0, 6.0]),
        // 名前の付いた変換: 渡した組の差
        ("D(x)=@tupleof(i,1,2)(x_(i+1)-x_(i)) ; v=D((1,4,9))", &[3.0, 5.0]),
    ]);
    values(&[("n=3 ; D(s)=@tupleof(i,1,n-1)(s_(i+1)-s_(i)) ; u=(2,3,7) ; @lpnorm(D(u),1)", 5.0)]);
    refused(&[
        ("n=3 ; s_(i)=i^2,1<=i<=n ; @tupleof(i,1,n)(s_(i+1)-s_(i))", "s_4 は範囲の外です"),
        ("@tupleof(i,1,q)(i)", "q"),
    ]);
}
