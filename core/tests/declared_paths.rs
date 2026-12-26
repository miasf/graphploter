//! 別の行で決めた経路の上の積分（`core/src/textbook/paths.rs`）。教科書のどの書き方でも同じ値になり、範囲を黙って決めない

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn sheet(rows: &[&str]) -> Sets {
    rows.iter().fold(Sets::new(), |s, r| s.def(r))
}

fn value(rows: &[&str], line: &str) -> [f64; 2] {
    let v = sheet(rows).mesh(line).values();
    [v[5] as f64, v[6] as f64]
}

fn near(rows: &[&str], line: &str, want: [f64; 2]) {
    let v = value(rows, line);
    assert!((v[0] - want[0]).hypot(v[1] - want[1]) < 1e-6, "{rows:?} / {line}: {v:?}（正解 {want:?}）");
}

/// C は 0 → 1 + i の線分。∫ z̄ dz = 1（正則でないので、範囲と道筋が要る）
#[test]
fn one_segment_in_every_spelling() {
    for rows in [
        &["C(t)= @cases((1+i)t,0<=t<=1)"][..],
        &["C(t)=(1+i)t", "0<=t<=1"],
        &["C= ⦃(x,y,z)∣z=(1+i)t,0<=t<=1⦄"],
        &["C= ⦃(x,y,z)∣z(t)=(1+i)t,0<=t<=1⦄"],
        &["C= ⦃(1+i)t∣0<=t<=1⦄"],
        &["C(t)=(t,t)", "0<=t<=1"],
        &["C(t)= (@cases(t,0<=t<=1),@cases(t,0<=t<=1))"],
    ] {
        near(rows, "@intset(C; {d_z})(conj(z))", [1.0, 0.0]);
        // 折れ線 0 → 1 → 1 + i では 1 + i（道筋で変わる）
        near(rows, "@intset(C; {d_z})(z)", [0.0, 1.0]);
    }
    near(&["{gamma} (t)= @cases(2e^(it),0<=t<=pi)"], "@intset({gamma}; {d_z})(1/z)", [0.0, std::f64::consts::PI]);
}

#[test]
fn real_curves() {
    let want = (5f64.powf(1.5) - 1.0) / 12.0;
    near(&["C(t)=(t,t^2)", "0<=t<=1"], "@intset((x,y),(x,y)∈C; {d_s})(x)", [want, 0.0]);
    near(&["C(t)= (@cases(t,0<=t<=1),@cases(t^2,0<=t<=1))"], "@intset((x,y),(x,y)∈C; {d_s})(x)", [want, 0.0]);
    near(&["C= ⦃(x,y,z)∣{vec_r} (t)=(t,t^2),0<=t<=1⦄"], "@intset((x,y),(x,y)∈C; {d_s})(x)", [want, 0.0]);
}

/// 範囲が無ければ、1 周して戻る経路だけ 0 ≤ t ≤ 2π。戻らない経路・別の文字の範囲は断る
#[test]
fn a_missing_range_is_asked_for() {
    near(&["C(t)=2e^(it)"], "@intset(C; {d_z})(1/z)", [0.0, 2.0 * std::f64::consts::PI]);
    for rows in [&["C(t)=(1+i)t"][..], &["C(t)=(1+i)t", "0<=s<=1"]] {
        let e = sheet(rows).read("@intset(C; {d_z})(conj(z))").unwrap_err();
        assert!(e.contains("範囲が決まっていません"), "{e}");
    }
}

/// 範囲だけの行は、ほかの関数を変えない
#[test]
fn a_range_row_changes_only_paths() {
    near(&["f(t)=t^2", "0<=t<=1"], "@int(x,0,3)(f(x))", [9.0, 0.0]);
    near(&["C(t)=(1+i)t", "0<=t<=1"], "C(2)", [2.0, 2.0]);
}

/// 商 ℂ/Λ の道 γ(t) = [it]（[ ] は類）。dz は格子でずらしても同じなので、持ち上げた道で決まる。z dz は決まらない
#[test]
fn a_path_of_classes_is_lifted() {
    for (rows, want) in [
        (&["{gamma} (t)= @gauss(it)", "0<=t<=1"][..], [0.0, 1.0]),
        (&["{gamma} (t)= @gauss((2+i)t)", "0<=t<=1"], [2.0, 1.0]),
        (&["{gamma} (t)= @cases(@gauss(it),0<=t<=2)"], [0.0, 2.0]),
    ] {
        near(rows, "@intset({gamma}; {d_z})(1)", want);
        let e = sheet(rows).read("@intset({gamma}; {d_z})(z)").unwrap_err();
        assert!(e.contains("商の道"), "{e}");
    }
    // 値としての [2.5] は、今までどおり切り捨て
    near(&["g(t)= @gauss(2.5t)"], "g(1)", [2.0, 0.0]);
}

/// 向きを逆にした経路 −C（印 `{rev}`）: dz の積分は符号が変わり、|dz| は変わらない（前は dz でも印を黙って落としていた）。
/// 多価関数は、逆にした経路の出発点から続ける（同じ経路を逆向きに書いた式と同じ値）
#[test]
fn reversed_paths() {
    let half = &["C(t)=e^(it)", "0<=t<= pi"][..];
    let pi = std::f64::consts::PI;
    near(half, "@intset(C; {d_z})(1/z)", [0.0, pi]);
    near(half, "@intset(C; {d_z},{rev})(1/z)", [0.0, -pi]);
    near(half, "@intset(C; {absd_z},{rev})(1)", [pi, 0.0]);
    near(&["C= ⦃z∣(z∈ℂ)∧(abs(z)=2)⦄"], "@intset(C; {d_z},{rev})(1/(z-1))", [0.0, -2.0 * pi]);
    near(&["C(t)=(1+i)t", "0<=t<=1"], "@intset(C; {d_z},{rev})(conj(z))", [-1.0, 0.0]);
    let turned = [-0.19526214587563473, 0.47140452079103107];
    near(&[], "@intset(e^(it),0<=t<=(3 pi)/2; {d_z},{rev})(sqrt(z))", turned);
    near(&[], "@intset(e^(i((3 pi)/2-t)),0<=t<=(3 pi)/2; {d_z})(sqrt(z))", turned);
}

/// 式で書いた経路の上の複素積分の厳密値。特異点のある枝の選び方など、別の計算と合わないものは答えを出さない
#[test]
fn exact_values_along_paths() {
    let exact = |defs: &str, row: &str| graph_core::exact_eval(row, defs, "", &[], "", 0.0).latex();
    let half = "C(t)=e^(it)\n0<=t<= pi";
    let line = "C(t)=(1+i)t\n0<=t<=1";
    for (defs, row, want) in [
        (half, "@intset(C; {d_z})(1/z)", r"\pi i"),
        (half, "@intset(C; {d_z},{rev})(1/z)", r"-\pi i"),
        (half, "@intset(C; {d_z})(z^2)", r"-\frac{2}{3}"),
        (half, "@intset(C; {d_z})(conj(z))", r"\pi i"),
        (line, "@intset(C; {d_z})(conj(z))", "1"),
        (line, "@intset(C; {d_z})(e^z)", "e^{1+i}-1"),
        ("", "@intset(t+it^2,0<=t<=1; {d_z})(Re z)", r"\frac{1}{2}+\frac{2}{3}i"),
        ("", "@intset(e^(it),0<=t<=2pi; {d_z})(1/(z+2))", "0"),
        ("", "@intset(1+it,-1<=t<=1; {d_z})(1/z)", r"\frac{\pi}{2}i"),
        ("", "@intset(1+it,-1<=t<=1; {d_z},{rev})(1/z)", r"-\frac{\pi}{2}i"),
        (half, "@intset(C; {absd_z},{rev})(1)", r"\pi"),
        // 枝のある関数（続けた値は主値と違うことがある）・極の上を通る
        ("", "@intset(e^(it),0<=t<=(3pi)/2; {d_z})(sqrt(z))", ""),
        ("", "@intset(e^(it),0<=t<=(3pi)/2; {d_z},{rev})(sqrt(z))", ""),
        ("", "@intset(t,-1<=t<=1; {d_z})(1/z)", ""),
    ] {
        assert_eq!(exact(defs, row), want, "{defs} の下の {row}");
    }
}

/// 座標の名前で決めた曲線 x(t)・z(t) も、積分・微分係数・値の中で使える（前は微分方程式か、座標との積に読んでいた）
#[test]
fn curves_named_by_coordinates() {
    let near = |rows: &str, want: [f64; 2]| {
        let mut parts: Vec<&str> = rows.split(" ; ").collect();
        let row = parts.pop().unwrap();
        let ctx = parts.iter().fold(sets::Sets::new().set("line=true"), |c, d| c.def(d));
        ctx.read(row).unwrap_or_else(|e| panic!("{rows}: {e}"));
        let v = ctx.mesh(row).values();
        assert!((v[5] - want[0]).abs() < 1e-9 && (v[6] - want[1]).abs() < 1e-9, "{rows}: {:?}", &v[5..7]);
    };
    let tau = std::f64::consts::TAU;
    let circle = "x(t)=cos(t) ; y(t)=sin(t)";
    near(&format!("{circle} ; @int(t,0,2 pi)(sqrt(x'(t)^(2)+y'(t)^(2)))"), [tau, 0.0]);
    near(&format!("{circle} ; @int(t,0,2 pi)(x(t)y'(t))"), [tau / 2.0, 0.0]);
    near(&format!("{circle} ; x(0)"), [1.0, 0.0]);
    near(&format!("{circle} ; x'(pi/2)"), [-1.0, 0.0]);
    near("z(t)=e^(i t) ; @int(t,0,pi)((z'(t))/(z(t)))", [0.0, tau / 2.0]);
    // 行が無ければ、x'(3) は値にならない（前は 6 と答えていた）。微分方程式の初期値は、今までどおり
    let empty = sets::Sets::new().set("line=true");
    assert!(empty.read("x'(3)").is_err());
    assert!(sets::Sets::new().set("line=true").def("x(t)=cos(t)").def("x'=y").read("x'=y").is_ok());
}

/// 名前を付けた曲面の上の面積分。範囲を後ろに書いても、別の行に書いても、集合で書いても同じ値
#[test]
fn surfaces_named_by_a_row() {
    let ten = 10f64.sqrt();
    for rows in [
        &["S(u,v)= (@cases(u,0<=u<=1, 0<=v<=1),@cases(v,0<=u<=1, 0<=v<=1),@cases(3u,0<=u<=1, 0<=v<=1))"][..],
        &["S(u,v)=(u,v,3u)", "0<=u<=1", "0<=v<=1"],
        &["S(u,v)=(u,v,3u)", "0<=u<=1, 0<=v<=1"],
        &["S= ⦃(x,y,z)∣{vec_r} (u,v)=(u,v,3u),0<=u<=1,0<=v<=1⦄"],
        &["S= ⦃(u,v,3u)∣0<=u<=1,0<=v<=1⦄"],
    ] {
        near(rows, "@intset((x,y),(x,y)∈S; {d_S})(1)", [ten, 0.0]);
        // 上向きの法線 (−3, 0, 1)/√10 を通る流束。向きは u → v の順
        let mut field = rows.to_vec();
        field.push("{vec_F} (x,y,z)=(0,0,1)");
        near(&field, "@intset((x,y),(x,y)∈S; {vec},{d_S})({vec_F})", [1.0, 0.0]);
        near(&field, "@intset((x,y),(x,y)∈S; {d_S})(z)", [1.5 * ten, 0.0]);
    }
    // 端がもう 1 つの文字による範囲・x と y を引数にした曲面・動く定数
    near(&["S(u,v)=(u,v,3u)", "0<=u<=1", "0<=v<=u"], "@intset((x,y),(x,y)∈S; {d_S})(1)", [ten / 2.0, 0.0]);
    near(&["S(x,y)= (@cases(x,0<=x<=2, 0<=y<=1),@cases(y,0<=x<=2, 0<=y<=1),@cases(3x,0<=x<=2, 0<=y<=1))"], "@intset((x,y),(x,y)∈S; {d_S})(1)", [2.0 * ten, 0.0]);
    let e = sheet(&["S(u,v)=(u,v,3u)", "0<=u<=1"]).read("@intset((x,y),(x,y)∈S; {d_S})(1)").unwrap_err();
    assert!(e.contains("曲面 S の範囲が決まっていません"), "{e}");
    let e = sheet(&["S(u,v)=u+v"]).read("@intset((x,y),(x,y)∈S; {d_S})(1)").unwrap_err();
    assert!(!e.contains("曲面 S の範囲"), "{e}");
}
