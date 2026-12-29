//! 決めていないベクトルの宣言 $u,v\in\mathbb R^3$ と、そのベクトルを使う文（`core/src/matrix_letters/vectors.rs`）。
//! 前は u・v を数の文字と読み、$u\times v=-v\times u$ を「偽」、$\lvert u\cdot v\rvert=\lvert u\rvert\lvert v\rvert$ を「真」と答えていた
#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn kind(rows: &[&str]) -> String {
    Sheet::new(rows).set("line", true).kind(rows.len() - 1)
}

/// 正しい主張と間違った主張の対
#[test]
fn statements_about_declared_vectors() {
    let three = ["u∈ℝ^(3)", "v∈ℝ^(3)", "w∈ℝ^(3)"];
    let pairs: [(&[&str], &str, &str); 14] = [
        (&three, "u×v=-v×u", "u×v=v×u"),
        (&three, "u*v=v*u", "u*v=-(v*u)"),
        (&three, "u×(v×w)=v(u*w)-w(u*v)", "u×(v×w)=w(u*v)-v(u*w)"),
        (&three, "abs(u*v)<=abs(u)abs(v)", "abs(u*v)=abs(u)abs(v)"),
        (&three, "abs(u+v)<=abs(u)+abs(v)", "abs(u+v)=abs(u)+abs(v)"),
        (&three, "abs(u×v)^(2)=abs(u)^(2)abs(v)^(2)-(u*v)^(2)", "abs(u×v)=abs(u)abs(v)"),
        (&three, "@tr (u⊗v)=u*v", "@tr (u⊗v)=2(u*v)"),
        (&three, "(u⊗v)w=u(v*w)", "(u⊗v)w=v(u*w)"),
        (&three, "u_1v_1+u_2v_2+u_3v_3=u*v", "u_1v_1+u_2v_2=u*v"),
        (&["u,v∈ℝ^(3)", "c=u×v"], "c*u=0", "c*c=0"),
        (&["u,v∈ℝ^(3)", "u*v=0"], "abs(u+v)^(2)=abs(u)^(2)+abs(v)^(2)", "abs(u+v)=abs(u)+abs(v)"),
        (&["n∈ℝ^(3)", "abs(n)=1"], "n*n=1", "n_1=1"),
        (&["x,y∈ℝ^(5)"], "abs(x*y)<=abs(x)abs(y)", "x*y>=0"),
        (&["p,q∈ℝ^(2)", "f(s)=abs(s)^(2)"], "f(p+q)+f(p-q)=2f(p)+2f(q)", "f(p+q)=f(p)+f(q)"),
    ];
    let one = |(rows, right, wrong): (&[&str], &str, &str)| {
        let ask = |row: &str| kind(&rows.iter().copied().chain([row]).collect::<Vec<_>>());
        let (a, b) = (ask(right), ask(wrong));
        assert!(a.starts_with("成り立つ（真）"), "{rows:?} {right}: {a}");
        assert!(b.starts_with("成り立たない（偽）"), "{rows:?} {wrong}: {b}");
    };
    // 1 組に数秒かかるものがあるので、並べて
    std::thread::scope(|s| {
        for p in pairs {
            std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, move || one(p)).unwrap();
        }
    });
}

/// $\mathbb R^n$: 調べた n だけで「真」と言わない。n のスライダーがあれば、その大きさ
#[test]
fn any_dimension_is_not_called_proved() {
    let k = kind(&["u,v∈ℝ^(n)", "abs(u*v)<=abs(u)abs(v)"]);
    assert!(k.starts_with("n = 2, 3, 4 のどれでも成り立つ") && !k.contains("（真）"), "{k}");
    let k = kind(&["u,v∈ℝ^(n)", "abs(u*v)=abs(u)abs(v)"]);
    assert!(k.starts_with("成り立たない（偽）"), "{k}");
    let k = kind(&["u,v∈ℝ^(n)", "@sum(i,1,n) u_(i)v_(i)=u*v"]);
    assert!(k.starts_with("n = 2, 3, 4 のどれでも成り立つ"), "{k}");
    let k = Sheet::new(&["u,v∈ℝ^(n)", "u*v=v*u"]).set("line", true).param("n", 3.0).kind(1);
    assert!(k.starts_with("成り立つ（真）"), "{k}");
}

#[test]
fn declaration_rows_say_what_they_do() {
    assert!(kind(&["u,v∈ℝ^(3)"]).starts_with("u、v は、成分が実数の 3 次元のベクトル"), "{}", kind(&["u,v∈ℝ^(3)"]));
    let k = kind(&["u,v∈ℝ^(3)", "c=u×v"]);
    assert!(k.starts_with("c の定義（決めていないベクトル u、v の式"), "{k}");
    let k = kind(&["u∈ℝ^(3)", "abs(u)=1"]);
    assert!(k.starts_with("u についての仮定"), "{k}");
    // 成分を決めたベクトル・座標の点は、今までどおり
    assert!(kind(&["u∈ℝ^(3)", "u=(1,2,2)", "abs(u)=3"]).starts_with("成り立つ（真）"));
    assert!(kind(&["x∈ℝ^(3)", "abs(x)<=1"]).starts_with("不等式の領域"));
    // 複素数のベクトルは、断る
    let e = Sheet::new(&["u,v∈ℂ^(3)", "u*v=v*u"]).set("line", true).error(1);
    assert!(e.contains("成分が複素数のベクトル"), "{e}");
}
