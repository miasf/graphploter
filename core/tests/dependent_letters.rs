//! ほかの行 $y=x^3$・$x^2+y^2=25$・$x=\cos t,\ y=\sin t$・$z=x^2y$ で決まる文字の導関数（`core/src/generic/dependent.rs`）。答えは手計算

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn sheet(rows: &[&str]) -> Sets {
    rows.iter().fold(Sets::new().set("line=true"), |s, r| s.def(r))
}

#[track_caller]
fn near(rows: &[&str], line: &str, want: f64) {
    let v = sheet(rows).mesh(line).values()[5] as f64;
    assert!((v - want).abs() < 1e-5, "{rows:?} / {line}: {v}（正解 {want}）");
}

#[track_caller]
fn says(rows: &[&str], line: &str, want: &str) {
    let got = sheet(rows).read(line).unwrap_or_else(|e| e);
    assert!(got.contains(want), "{rows:?} / {line}: {got}（{want} のはず）");
}

#[test]
fn values_at_a_point() {
    let cube = &["y=x^3"][..];
    for line in ["y'(2)", "@at(@diff(x) y,x,2)", "@at(y',x,2)"] {
        near(cube, line, 12.0);
    }
    near(cube, "y''(2)", 12.0);
    near(cube, "2y'(2)+y''(1)", 30.0);
    near(&["x=y^2"], "@at(@diff(y) x,y,3)", 6.0);
    near(&["y=xe^x"], "y'(0)", 1.0);
    // いちばん後に渡した行の y
    near(&["y=x^2", "y=x^3"], "y'(2)", 12.0);
    let z = &["z=x^2y"][..];
    near(z, "@at(@diff(x) z,(x,y),(3,4))", 24.0);
    near(z, "@restrict(@diff(x) z,(3,4))", 24.0);
    near(z, "@at(@diff(x) @diff(y) z,(x,y),(3,4))", 6.0);
    let circle = &["x=cos(t)", "y=sin(t)"][..];
    near(circle, "@at(@diff(x) y,t,1)", -(1f64.cos() / 1f64.sin()));
    near(circle, "@at(@diff(x,2) y,t,1)", -1.0 / 1f64.sin().powi(3));
}

#[test]
fn curves_that_are_not_solved() {
    let circle = &["x^2+y^2=25"][..];
    near(circle, "@at(@diff(x) y,(x,y),(3,4))", -0.75);
    near(circle, "@restrict(@diff(x) y,(3,4))", -0.75);
    // y'' = −r²/y³
    near(circle, "@at(@diff(x,2) y,(x,y),(3,4))", -25.0 / 64.0);
    near(&["2xy=12"], "@at(@diff(x) y,(x,y),(2,3))", -1.5);
    // 曲線の上に無い点・点が決まらない書き方には、値を出さない
    says(circle, "@at(@diff(x) y,(x,y),(3,5))", "曲線の上にありません");
    says(circle, "@at(@diff(x) y,x,3)", "点が決まりません");
}

#[test]
fn statements_and_equations() {
    let cube = &["y=x^3"][..];
    // 前は y を座標と読んで「左 0」だった
    says(cube, "@at(@diff(x) y,x,2)=12", "（真）");
    says(cube, "@at(@diff(x) y,x,2)=11", "（偽）");
    says(cube, "y'(2)=12", "（真）");
    says(cube, "y'(2)=0", "（偽）");
    says(&["x^2+y^2=25"], "@at(@diff(x) y,(x,y),(3,4))=-3/4", "（真）");
    says(&[], "@at(@diff(x) y,x,2)=12", "決まりません");
    says(&["f(x)=x^3"], "@at(@diff(x) f,x,2)=12", "（真）");
    // 値を入れていない式は、今までどおり微分方程式
    says(cube, "y'=3x^2", "微分方程式");
    says(cube, "@diff(x) y=2y", "微分方程式");
    // 微分方程式の行があれば、条件（この曲線の文にしない）
    let got = sheet(&["y'=y", "y=x^3"]).read("y'(2)=12");
    assert!(!got.as_ref().is_ok_and(|k| k.contains("（真）")), "{got:?}");
}

#[test]
fn points_as_tuples() {
    let f = &["f(x,y)=x^2y"][..];
    near(f, "@at(@diff(x) f,(x,y),(3,4))", 24.0);
    near(f, "@restrict(@diff(x) f,(3,4))", 24.0);
    near(&[], "@at(xy,(x,y),(3,4))", 12.0);
    near(&["P=(3,4)", "f(x,y)=x^2y"], "@at(@diff(y) f,(x,y),P)", 9.0);
    says(&[], "@at(xy,(x,y),(3,4,5))", "成分の数が違います");
    // 1 変数の関数の (0,1) は、今までどおり開区間への制限
    says(&["f(x)=x^2"], "@restrict(f,(0,1))", "像集合");
}
