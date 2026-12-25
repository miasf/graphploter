//! 決めていない文字の恒等式（`core/src/discrete/complex_letters.rs`）と、2 重の複素積分（`core/src/expand/double_contour.rs`）。真と偽を対で

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn sheet(defs: &[&str]) -> Sets {
    // 画面は、集合の行でない行に印を付けない（web の lineMark.ts）。印の無い行として
    defs.iter().fold(Sets::new(), |s, d| s.def(d))
}

fn kind(defs: &[&str], row: &str) -> String {
    sheet(defs).read(row).unwrap_or_else(|e| format!("誤り: {e}"))
}

fn value(defs: &[&str], row: &str) -> [f64; 2] {
    let v = sheet(defs).mesh(row).values();
    [v[5], v[6]]
}

#[test]
fn identities_in_real_letters() {
    for (defs, yes, no) in [
        (&[][..], "e^(it)=cos t+i sin t", "e^(it)=cos t-i sin t"),
        (&[], "abs(e^(i theta))=1", "abs(e^(i theta))=2"),
        (&[], "abs(e^((2+3i)t))=e^(2t)", "abs(e^((2+3i)t))=e^(3t)"),
        (&[], "conj(e^(i theta))=e^(-i theta)", "conj(e^(i theta))=e^(i theta)"),
        (&[], "(a+bi)(a-bi)=a^(2)+b^(2)", "(a+bi)(a-bi)=a^(2)-b^(2)"),
        (&[], "abs(a+bi)=sqrt(a^(2)+b^(2))", "abs(a+bi)=a+b"),
        (&[], "(cos theta+i sin theta)^(n)=cos(n theta)+i sin(n theta)", "(cos theta+i sin theta)^(n)=cos(n theta)-i sin(n theta)"),
        (&[], "sqrt(t^(2))=abs(t)", "sqrt(t^(2))=t"),
        (&[], "cos^(2)(t)+sin^(2)(t)=1", "cos^(2)(t)+sin^(2)(t)=2"),
        (&["W(z)=z+1/z"], "Im W(e^(it))=0", "Im W(e^(it))=2 sin t"),
        (&["W(z)=z+1/z"], "W(e^(it))=2 cos t", "W(e^(it))=2i sin t"),
    ] {
        assert!(kind(defs, yes).starts_with("成り立つ（真）"), "{yes}: {}", kind(defs, yes));
        assert!(kind(defs, no).starts_with("成り立たない（偽）。反例: "), "{no}: {}", kind(defs, no));
    }
    // 主値の枝で違う・成り立つ値もある式・式の計算では決まらない式
    assert!(kind(&[], "ln(e^(it))=it").contains("（偽）"));
    assert!(kind(&[], "e^(it)=1").starts_with("いつでも成り立つ式ではありません（偽）"));
    assert!(kind(&[], "abs(1+e^(it))=2 abs(cos(t/2))").starts_with("調べた"));
    assert!(kind(&[], "abs(re^(i theta))=r").contains("r > 0"));
}

/// 値を決める式・スライダーの式は、今までの案内のまま
#[test]
fn equations_to_solve_are_not_claims() {
    for row in ["t^(2)=4", "sin t=1/2", "a+b=2", "a+b=a-b", "r=2cos theta", "ma=F"] {
        assert!(!kind(&[], row).contains('偽'), "{row}: {}", kind(&[], row));
    }
}

/// $\oint_{|w|=1}\oint_{|z|=1}$: 中の文字と外の文字を取り違えない。経路が特異点に当たるときは値を出さない
#[test]
fn two_loops() {
    let square = -4.0 * std::f64::consts::PI.powi(2);
    let two = |outer: &str, inner: &str, f: &str| value(&[], &format!("@intset((w),abs(w)={outer}; {{d_w}})(@intset((z),{inner}; {{d_z}})({f}))"));
    let near = |v: [f64; 2], want: f64| (v[0] - want).hypot(v[1]) < 1e-9 * (1.0 + want.abs());
    assert!(near(two("1", "abs(z)=1", "1/(zw)"), square));
    assert!(near(two("1", "abs(z)=1", "e^(z+w)/(z^(2)w^(3))"), square / 2.0));
    // 外の円が、内の円の外・中
    assert!(near(two("2", "abs(z)=1", "1/(z(w-z))"), square));
    assert!(near(two("1", "abs(z)=2", "1/(z(z-w))"), 0.0));
    // 中の円の中心が、外の文字で動く
    assert!(near(two("1", "abs(z-w)=1/2", "1/((z-w)w)"), square));
    // 逆の順
    assert!(near(value(&[], "@intset((z),abs(z)=1; {d_z})(@intset((w),abs(w)=1; {d_w})(1/(zw)))"), square));
    // 点の間隔と同じ速さで回る項を、0 でないと取り違えない
    assert!(near(two("1", "abs(z)=1", "z^(63)w^(127)"), 0.0));
    let hit = kind(&[], "@intset((w),abs(w)=1; {d_w})(@intset((z),abs(z)=1; {d_z})(1/(z-w)))");
    assert!(hit.starts_with("誤り"), "{hit}");
    let row = |v: &str| kind(&[], &format!("@intset((w),abs(w)=1; {{d_w}})(@intset((z),abs(z)=1; {{d_z}})(e^(z+w)/(z^(2)w^(3))))={v}"));
    assert!(row("-2pi^(2)").contains("（真）") && row("-4pi^(2)").contains("（偽）"), "{}", row("-2pi^(2)"));
}

/// 複素数を並べた行 $C=[0,1,1+i]$ は折れ線の経路
#[test]
fn polygons_by_name() {
    let c = &["C=[0,1,1+i]"][..];
    assert!(kind(c, "@intset(C; {d_z})(conj(z))=1+i").contains("（真）"));
    assert!(kind(c, "@intset(C; {d_z})(conj(z))=1").contains("（偽）"));
    assert!(kind(&["C=[0,1+i,0]"], "@intset(C; {d_z})(e^(z))=0").contains("（真）"));
    assert!(kind(c, "C=[0,1,1+i]").contains("複素数の並び（3 個）"), "{}", kind(c, "C=[0,1,1+i]"));
}

/// 転置で書いた縦のベクトル $\psi=(1,i)^{\mathsf T}/\sqrt2$ と、共役転置。$i$ は虚数単位のまま
#[test]
fn conjugate_transposes() {
    for def in ["u=(1,i)^(T)", "u=(1,i)", "u=sqrt(2)(1,i)^(T)/sqrt(2)"] {
        assert!(kind(&[def], "u^(∗)u=2").starts_with("成り立つ（真）"), "{def}: {}", kind(&[def], "u^(∗)u=2"));
        assert!(kind(&[def], "u^(∗)u=0").starts_with("成り立たない（偽）"), "{def}");
    }
    let state = &["psi=(1,i)^(T)/sqrt(2)", "phi=i psi", "rho=psi psi^(∗)"][..];
    for (row, want) in [
        ("psi^(∗)psi=1", "（真）"),
        ("@norm(psi)=1", "（真）"),
        ("phi phi^(∗)=rho", "（真）"),
        ("phi phi^(∗)=-rho", "（偽）"),
        ("rho^(2)=rho", "（真）"),
        ("@tr rho=1", "（真）"),
        ("@tr rho=2", "（偽）"),
    ] {
        assert!(kind(state, row).contains(want), "{row}: {}", kind(state, row));
    }
    // 転置の印の T は、決めていない文字でない
    let two = &["u=(1,2)^(T)"][..];
    assert!(kind(two, "u^(T)u=5").contains("（真）") && !kind(two, "u^(T)u=5").contains("どの"));
    // ψ を決めていないときの ψ(x) はディガンマ関数
    assert!((value(&[], "psi(1)")[0] + 0.5772156649015329).abs() < 1e-9);
}

/// 別の文字が残る経路の積分（コーシーの積分公式）。中の点・外の点・虚軸の上の点・導関数。経路の上の極では、主値でなく「値なし」
#[test]
fn cauchy_formula() {
    let f = &["f(z)=((1)/(2 pi i)) @intset((w),abs(w)=1; {d_w})(((e^(w))/(w-z)))"][..];
    for (row, want) in [
        ("f(1/2)=e^(1/2)", "（真）"),
        ("f(i/2)=e^(i/2)", "（真）"),
        ("f(0)=1", "（真）"),
        ("f(2)=0", "（真）"),
        ("f(2i)=0", "（真）"),
        ("f(i/2)=1", "（偽）"),
        ("f'(1/2)=e^(1/2)", "（真）"),
    ] {
        assert!(kind(f, row).contains(want), "{row}: {}", kind(f, row));
    }
    // 極 z が経路の上に乗る点は、左右が打ち消し合った主値 e/2 にしない
    for row in ["f(1)=e/2", "f(-1)=1/(2e)", "f(1)=0"] {
        assert!(!kind(f, row).contains("（真）") && !kind(f, row).contains("（偽）"), "{row}: {}", kind(f, row));
    }
    // 経路も z で動く
    let moving = &["f(z)=((1)/(2 pi i)) @intset((w),abs(w-z)=1; {d_w})(((w^(3))/(w-z)))"][..];
    assert!(kind(moving, "f(2)=8").contains("（真）"), "{}", kind(moving, "f(2)=8"));
    // 残った文字の値によらない極
    let fixed = &["f(z)=@intset((w),abs(w)=1; {d_w})(((1)/((w-1)(w-z))))"][..];
    assert!(kind(fixed, "f(1/2)").contains("経路の上に特異点"), "{}", kind(fixed, "f(1/2)"));
    assert!(kind(&[], "@intset((w),abs(w)=1; {d_w})(@intset((z),abs(z)=1; {d_z})(((1)/((z+1) w))))").contains("経路の上に特異点"));
}

/// z でない文字で決めた曲線の名前と、その上の二重の積分
#[test]
fn curves_in_other_letters() {
    for def in ["C=⦃w∣(w∈ℂ)∧(abs(w)=1)⦄", "C=⦃z∣(z∈ℂ)∧(abs(z)=1)⦄", "C=⦃{zeta}∣({zeta}∈ℂ)∧(abs({zeta})=1)⦄", "C=⦃(x,y,z)∣abs(z)=1⦄"] {
        for (row, want) in [
            ("@intset(C; {d_z})(((1)/(z)))=2 pi i", "（真）"),
            ("@intset(C; {d_w})(((1)/(w)))=2 pi i", "（真）"),
            ("@intset(C; {d_w})(((1)/(w)))=0", "（偽）"),
            ("@intset((z),abs(z)=1; {d_z})(@intset(C; {d_w})(((1)/(z w))))=-4 pi^(2)", "（真）"),
            ("@intset((z),abs(z)=1; {d_z})(@intset(C; {d_w})(((1)/(z w))))=4 pi^(2)", "（偽）"),
        ] {
            assert!(kind(&[def], row).contains(want), "{def} / {row}: {}", kind(&[def], row));
        }
    }
    // 数直線の区間の和の名前は、今までどおり実の積分
    let union = kind(&["C=([0,1]∪[2,3])"], "@intset(C; {d_w})(w^(2))=6");
    assert!(union.contains("（偽）") && union.contains("6.666"), "{union}");
}
