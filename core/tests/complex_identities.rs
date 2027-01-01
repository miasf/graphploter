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
    assert!(kind(&[], "abs(1+e^(it))=2 abs(cos(t/2))").contains("（真）"));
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
        // 導関数は数値の積分なので、近いことしか分からない
        ("f'(1/2)=e^(1/2)", "決められません"),
        ("f'(1/2)=1", "（偽）"),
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

fn pairs(list: &[(&[&str], &str, &str)]) {
    for (defs, yes, no) in list {
        assert!(kind(defs, yes).contains("（真）"), "{defs:?} {yes}: {}", kind(defs, yes));
        assert!(kind(defs, no).contains("（偽）"), "{defs:?} {no}: {}", kind(defs, no));
    }
}

/// フーリエ変換・ラプラス変換の等式を、文字のまま（`core/src/exact/fourier.rs`）
#[test]
fn transforms_in_letters() {
    pairs(&[
        (&[], "@int(x,-∞,∞)(e^(-x^(2))e^(-ikx))=sqrt(pi)e^(-k^(2)/4)", "@int(x,-∞,∞)(e^(-x^(2))e^(-ikx))=sqrt(pi)e^(-k^(2)/2)"),
        (&[], "@int(x,-∞,∞)(e^(-abs(x))e^(-ikx))=2/(1+k^(2))", "@int(x,-∞,∞)(e^(-abs(x))e^(-ikx))=1/(1+k^(2))"),
        (&[], "@int(x,-∞,∞)(xe^(-x^(2)) sin(kx))=(sqrt(pi)/2)k e^(-k^(2)/4)", "@int(x,-∞,∞)(xe^(-x^(2)) sin(kx))=(sqrt(pi)/2)e^(-k^(2)/4)"),
        (&[], "(1/sqrt(2 pi)) @int(x,-∞,∞)(e^(-x^(2)/2)e^(-ikx))=e^(-k^(2)/2)", "(1/sqrt(2 pi)) @int(x,-∞,∞)(e^(-x^(2)/2)e^(-ikx))=e^(-k^(2))"),
        (&[], "@int(x,-1,1)(e^(-ikx))=(2 sin k)/k", "@int(x,-1,1)(e^(-ikx))=(2 cos k)/k"),
        // 分母が 2 次式の分数（$\pi e^{-|k|}$ の形）
        (&[], "@int(x,-∞,∞)(e^(-ikx)/(1+x^(2)))=pi e^(-abs(k))", "@int(x,-∞,∞)(e^(-ikx)/(1+x^(2)))=2 pi e^(-abs(k))"),
        (&[], "@int(x,-∞,∞)(cos(kx)/(x^(2)+1)^(2))=(pi/2)(1+abs(k))e^(-abs(k))", "@int(x,-∞,∞)(cos(kx)/(x^(2)+1)^(2))=(pi/2)e^(-abs(k))"),
        (&[], "@int(x,-∞,∞)(e^(ikx)/(x^(2)+2x+5))=(pi/2)e^(-ik-2 abs(k))", "@int(x,-∞,∞)(e^(ikx)/(x^(2)+2x+5))=(pi/2)e^(ik-2 abs(k))"),
        // 数を入れた値も、厳密に
        (&[], "@int(x,-∞,∞)(e^(-x^(2))e^(-3ix))=sqrt(pi)e^(-9/4)", "@int(x,-∞,∞)(e^(-x^(2))e^(-3ix))=sqrt(pi)e^(-3/4)"),
        (&["F(k)=@int(x,-∞,∞)(e^(-x^(2))e^(-ikx))"], "F(2)=sqrt(pi)e^(-1)", "F(2)=sqrt(pi)e^(-2)"),
    ]);
    // 収束する範囲・文字が正のときだけの等式
    for (row, range) in [
        ("@int(x,-∞,∞)(e^(-ax^(2)+bx))=sqrt(pi/a)e^(b^(2)/(4a))", "a > 0 のとき成り立つ（真）"),
        ("@int(x,-∞,∞)(e^(-a abs(x))e^(-ikx))=(2a)/(a^(2)+k^(2))", "a > 0 のとき成り立つ（真）"),
        ("@int(t,0,∞)(e^(-st) cos(at))=s/(s^(2)+a^(2))", "s > 0 のとき成り立つ（真）"),
        ("@int(x,-∞,∞)(cos(kx)/(x^(2)+a^(2)))=(pi/a)e^(-a abs(k))", "a > 0 のとき成り立つ（真）"),
        ("@int(x,-∞,∞)(e^(-ikx)/(1+x^(2)))=pi e^(-k)", "k > 0 のとき成り立つ（真）"),
        ("@int(x,-∞,∞)((1/(sqrt(2 pi) sigma))e^(-x^(2)/(2 sigma^(2))))=1", "σ > 0 のとき成り立つ（真）"),
        ("@int(x,0,∞)(sin(ax)/x)=pi/2", "a > 0 のとき成り立つ（真）"),
        ("@int(x,0,∞)(sin^(2)(ax)/x^(2))=(pi a)/2", "a > 0 のとき成り立つ（真）"),
        ("@int(t,0,∞)(t^(n)e^(-st))=n!/s^(n+1)", "n > −1、s > 0 のとき成り立つ（真）"),
        ("@int(x,0,∞)(1/(1+x^(n)))=(pi/n)/(sin(pi/n))", "n > 1 のとき成り立つ（真）"),
    ] {
        assert!(kind(&[], row).contains(range), "{row}: {}", kind(&[], row));
    }
    for row in ["@int(t,0,∞)(e^(-st) cos(at))=a/(s^(2)+a^(2))", "@int(x,0,∞)(sin(ax)/x)=pi a", "@int(t,0,∞)(t^(n)e^(-st))=n!/s^(n)", "@int(x,0,∞)(1/(1+x^(n)))=pi/n"] {
        assert!(kind(&[], row).contains("（偽）"), "{row}: {}", kind(&[], row));
    }
}

/// 定義で書いたフーリエ変換のグラフは、文字のまま計算した式で描く（点ごとに積むと 10 秒ほどかかった）
#[test]
fn transforms_are_drawn_from_the_formula() {
    for (body, at_one) in [
        ("e^(-x^(2))e^(-ikx)", std::f64::consts::PI.sqrt() * (-0.25f64).exp()),
        ("e^(-abs(x))e^(-ikx)", 1.0),
        ("e^(-ikx)/(1+x^(2))", std::f64::consts::PI * (-1.0f64).exp()),
    ] {
        let def = format!("F(k)=@int(x,-∞,∞)({body})");
        let v = value(&[&def], "F(1)");
        assert!((v[0] - at_one).abs() < 1e-9, "{body}: {v:?}");
        // 近似の注記が付かない = 式で描いている
        assert_eq!(kind(&[&def], "y=F(x)"), "y = f(x, z)", "{body}");
    }
    // 収束しない所のある積分は、式にしない（|Im k| < 1 でだけ収束する式に、2i を入れない）
    let ctx = Sets::new().def("F(k)=@int(x,-∞,∞)(e^(-abs(x))e^(-ikx))");
    assert!(ctx.read("F(2i)").map_or(true, |k| !k.contains("（真）")));
    assert!(!kind(&["F(k)=@int(x,-∞,∞)(e^(-abs(x))e^(-ikx))"], "F(2i)=-2/3").contains("（真）"));
}

/// 式の値の条件で決まる番号の和（$\sum_{a+b=n}$・$\sum_{ab\le n}$）と、格子の点の個数
#[test]
fn sums_with_conditions_on_expressions() {
    let r = &["r(n)=@sumset((a,b); a^(2)+b^(2)=n) 1"][..];
    pairs(&[
        (&[], "@sumset((a,b); a+b=4,a>=0,b>=0) ab=10", "@sumset((a,b); a+b=4,a>=0,b>=0) ab=9"),
        (&[], "@sumset((a,b,c); a+b+c=4,a>=1,b>=1,c>=1) abc=6", "@sumset((a,b,c); a+b+c=4,a>=1,b>=1,c>=1) abc=3"),
        (&[], "@sumset((a,b); ab<=6,a>=1,b>=1) 1=14", "@sumset((a,b); ab<=6,a>=1,b>=1) 1=13"),
        (&[], "@sumset((a,b); 2a+3b=12,a>=0,b>=0) 1=3", "@sumset((a,b); 2a+3b=12,a>=0,b>=0) 1=4"),
        (&[], "@sumset((a,b); abs(a)+abs(b)<=2) 1=13", "@sumset((a,b); abs(a)+abs(b)<=2) 1=12"),
        (&[], "@sumset((a,b); a^(4)+b^(2)=17) 1=8", "@sumset((a,b); a^(4)+b^(2)=17) 1=4"),
        // d² ∣ n を動く μ(d) の和は、n が平方の約数を持たないとき 1、持つとき 0
        (&[], "@sumset(d; d^(2)∣30) mu(d)=1", "@sumset(d; d^(2)∣12) mu(d)=1"),
        (r, "r(25)=12", "r(25)=8"),
        (r, "@sum(n,0,25) r(n)=81", "@sum(n,0,25) r(n)=80"),
        (&["f(n)=@sumset(z; z∈ℤ @gauss(i) , abs(z)<=n) 1"], "f(2)=13", "f(2)=12"),
        (&["f(n)=@sumset(k; k∈2ℤ, abs(k)<=n) k^(2)"], "f(4)=40", "f(4)=30"),
        (&[], "abs( ⦃a+bi∣a,b∈ℤ, abs((a+bi))^(2)=25⦄)=12", "abs( ⦃a+bi∣a,b∈ℤ, abs((a+bi))^(2)=25⦄)=8"),
        (&[], "abs( ⦃a+bi∣a,b∈ℤ, abs((a+bi))<=2⦄)=13", "abs( ⦃a+bi∣a,b∈ℤ, abs((a+bi))<=2⦄)=12"),
    ]);
    // 範囲に座標の入る和（点ごとに計算したグラフ）を、積分で確かめる: 階段の面積
    for (row, area) in [
        ("@int(x,0,10)(@sumset(k; k^(2)<=x,k>=1) 1)", 9.0 + 6.0 + 1.0),
        ("@int(x,0,5)(@sumset((a,b); 1<=a<=x,1<=b<=x) 1)", 1.0 + 4.0 + 9.0 + 16.0),
        ("@int(x,0,3)(@sumset((a,b); a^(2)+b^(2)<=x) 1)", 1.0 + 5.0 + 9.0),
        ("@int(x,0,4)(@sumset((a,b); a+b<=x,a>=0,b>=0) 1)", 1.0 + 3.0 + 6.0 + 10.0),
    ] {
        let v = value(&[], row)[0];
        assert!((v - area).abs() < 1e-3, "{row}: {v}");
    }
    for row in ["y=@sumset((a,b); a^(2)+b^(2)=x) 1", "y=@sumset((a,b); a+b=x,a>=0,b>=0) ab"] {
        assert!(kind(&[], row).starts_with("整数の点"), "{row}: {}", kind(&[], row));
    }
    // 下の端が決まらない和は、決めつけない（pa1: 0 からでも 1 からでも同じ値の Σ_{i+j=5} ij = 4 + 6 + 6 + 4 は、範囲を聞かずに答える。中身が 1 なら違う）
    pairs(&[(&[], "@sumset((i,j); i+j=5) ij=20", "@sumset((i,j); i+j=5) ij=10")]);
    for row in ["@sumset((i,j); i+j=5) 1", "@sumset((a,b); ab=6,a>=0,b>=0) 1", "@sumset((a,b); a-b=2,a>=0,b>=0) 1"] {
        assert!(kind(&[], row).contains("範囲を"), "{row}: {}", kind(&[], row));
    }
}

/// クロネッカーの δ_{mn} の値と、直交性の等式（`core/src/discrete/kronecker.rs`）
#[test]
fn kronecker_deltas() {
    pairs(&[
        (&[], "@sum(i,1,3)@sum(j,1,3)@cdiff(ij)=3", "@sum(i,1,3)@sum(j,1,3)@cdiff(ij)=9"),
        (&[], "@sum(j,1,3)@sum(k,1,3)@cdiff(jk)jk=14", "@sum(j,1,3)@sum(k,1,3)@cdiff(jk)jk=36"),
        (&[], "(1/(2pi))@int(x,-pi,pi)(e^(inx)e^(-imx))=@cdiff(nm)", "(1/(2pi))@int(x,-pi,pi)(e^(inx)e^(-imx))=2@cdiff(nm)"),
        (&[], "@int(x,0,pi)(sin(mx)sin(nx))=(pi/2)@cdiff(mn)", "@int(x,0,pi)(sin(mx)sin(nx))=pi @cdiff(mn)"),
    ]);
    // 番号が 0 なら違う等式は、範囲と、違う例を言う
    let s = kind(&[], "@int(x,0,pi)(cos(mx)cos(nx))=(pi/2)@cdiff(mn)");
    assert!(s.starts_with("正の整数 m、n のとき成り立つ（真）") && s.contains("m = 0、n = 0 では"), "{s}");
    // 差分 δ_h f(x) は今までどおり
    assert!(kind(&[], "y=@cdiff(x)(x^(2))").starts_with("y = f(x"), "{}", kind(&[], "y=@cdiff(x)(x^(2))"));
}

/// 複素数・格子の点を動く和と積
#[test]
fn sums_over_complex_numbers() {
    let g = &["G=⦃1,i,-1,-i⦄"][..];
    pairs(&[
        (&[], "@sumset(z; z∈⦃1,i,-1,-i⦄) z^(2)=0", "@sumset(z; z∈⦃1,i,-1,-i⦄) z^(2)=1"),
        // 同じ要素は 1 回だけ
        (&[], "@sumset(z; z∈⦃1,i,i⦄) z=1+i", "@sumset(z; z∈⦃1,i,i⦄) z=1+2i"),
        (g, "@prodset(z; z∈G) (2-z)=15", "@prodset(z; z∈G) (2-z)=17"),
        (&[], "@sumset(z; z^(6)=1) z=0", "@sumset(z; z^(6)=1) z=1"),
        (&[], "@prodset(z; z^(5)=1) (2-z)=31", "@prodset(z; z^(5)=1) (2-z)=33"),
        (&[], "@sumset((a,b); a,b∈ℤ,a^(2)+b^(2)<=4) 1=13", "@sumset((a,b); a,b∈ℤ,a^(2)+b^(2)<=4) 1=12"),
        (&[], "@sumset((a,b); a,b∈ℤ,a^(2)+ab+b^(2)=7) 1=12", "@sumset((a,b); a,b∈ℤ,a^(2)+ab+b^(2)=7) 1=6"),
        (&[], "@sumset((a,b); a,b∈ℤ,abs(a+bi)<=2) abs(a+bi)^(2)=28", "@sumset((a,b); a,b∈ℤ,abs(a+bi)<=2) abs(a+bi)^(2)=48"),
        (&["G=ℤ @gauss(i)"], "@sumset(z; z∈G,abs(z)<=2) abs(z)^(2)=28", "@sumset(z; z∈G,abs(z)<=2) abs(z)^(2)=48"),
        (&[], "@sumset(z; z∈ℤ @gauss(i),z conj(z)=5) 1=8", "@sumset(z; z∈ℤ @gauss(i),z conj(z)=5) 1=4"),
        (&[], "@sum(k,-n,n) k=0", "@sum(k,-n,n) k=1"),
    ]);
    // 点を並べた集合の和は、今までどおり点
    let v = value(&["A=⦃(1,2),(3,4)⦄"], "@sumset(p; p∈A) p");
    assert!((v[0] - 4.0).abs() < 1e-12, "{v:?}");
    // 正定値でない式からは、範囲が決まらない
    assert!(kind(&[], "@sumset((a,b); a,b∈ℤ,a^(2)-b^(2)<=4) 1").contains("範囲を"));
}

/// 座標と同じ名前の関数 z(t)・x(t) の値と導関数
#[test]
fn functions_named_like_coordinates() {
    let (z, x) = (&["z(t)=e^(it)"][..], &["x(t)=cos t"][..]);
    pairs(&[
        (z, "abs(z')=1", "abs(z')=2"),
        (z, "z'=iz(t)", "z'=2iz(t)"),
        (x, "x(0)=1", "x(0)=2"),
        (x, "x(pi)=-1", "x(pi)=1"),
        (&["f(t)=t^(2)"], "f'(t)=2t", "f'(t)=3t"),
        (&[], "(x^(n))'=n x^(n-1)", "(x^(n))'=x^(n-1)"),
        (&[], "(sin(ax))'=a cos(ax)", "(sin(ax))'=cos(ax)"),
    ]);
    // 微分方程式と読める行は、解曲線のまま
    assert!(kind(x, "x''=-x").contains("微分方程式"));
}

/// 文字のまま計算した式が、とびとびの番号でだけ違う等式を「どの整数でも」と言わない
#[test]
fn exceptional_indices_are_found() {
    pairs(&[
        (&[], "@int(x,0,2pi)(cos((2n-1)x))=0", "@int(x,0,2pi)(cos((2n-4)x))=0"),
        (&[], "@int(x,0,2pi)(sin(mx)cos(nx))=0", "@int(x,0,2pi)(cos(mx)cos(nx))=0"),
        (&[], "@int(x,0,2pi)(sin(x)^(3)cos(nx))=0", "@int(x,0,2pi)(sin(x)^(3)sin(nx))=0"),
        (&[], "((1)/(2pi))@int(x,0,2pi)(e^(i(k-4)x))=@cdiff(k,4)", "((1)/(2pi))@int(x,0,2pi)(e^(i(k-4)x))=@cdiff(k,0)"),
    ]);
    for (row, at) in [
        ("@int(x,0,2pi)(cos((n-3)x))=0", "n = 3"),
        ("@int(x,0,2pi)(e^(i(n-7)x))=0", "n = 7"),
        ("@intset((z),abs(z)=1; {d_z})(z^(n))=0", "n = -1（左辺 6.283185 i・右辺 0）"),
        ("@int(x,0,2pi)(e^(i(m-n-7)x))=0", "m = 2、n = -5"),
        ("@int(x,0,2pi)(e^(i(m-2n)x))=0", "m = 2、n = 1"),
    ] {
        let k = kind(&[], row);
        assert!(k.contains("偽") && k.contains(at), "{row}: {k}");
    }
}

/// 円の上の積分の直交性
#[test]
fn powers_on_a_circle_are_orthogonal() {
    pairs(&[
        (&[], "@intset((z),abs(z)=1; {d_z})(z^(m-n-1))=2pi i@cdiff(mn)", "@intset((z),abs(z)=1; {d_z})(z^(m-n))=2pi i@cdiff(mn)"),
        (&[], "((1)/(2pi i))@intset((z),abs(z)=1; {d_z})(z^(k-1))=@cdiff(k*0)", "((1)/(2pi i))@intset((z),abs(z)=1; {d_z})(z^(k))=@cdiff(k*0)"),
        (&[], "@intset((z),abs(z-a)=r; {d_z})(((1)/(z-a)))=2pi i", "@intset((z),abs(z-a)=r; {d_z})(((1)/(z-a)))=pi i"),
    ]);
}

/// 端の 2 点だけを書いた線積分・法線の線積分
#[test]
fn line_integrals_between_points() {
    let ends = |f: &str| format!("@intset((t,t),0<=t<=1; {{vec}},{{d_r}},{{free}})({f})");
    assert!((value(&[], &ends("(2xy,x^(2))"))[0] - 1.0).abs() < 1e-12);
    assert!(kind(&[], &ends("(2xy,x^(2))")).contains("どの経路でも同じ値"));
    assert!((value(&["F(x,y)=(e^(x)cos y,-e^(x)sin y)"], &ends("F"))[0] - (1f64.exp() * 1f64.cos() - 1.0)).abs() < 1e-10);
    // 経路で値が変わる場は、値を出さない
    assert!(kind(&[], &ends("(y,-x)")).contains("経路で値が変わります"));
    // 値の無い点のある場は、そう言う
    assert!(kind(&[], "@intset((1-t,t),0<=t<=1; {vec},{d_r},{free})((((-y)/(x^(2)+y^(2))),((x)/(x^(2)+y^(2)))))").contains("まわり込む"));
    let circle = |f: &str| value(&[], &format!("@intset((x,y),x^(2)+y^(2)=4; {{vec}},{{d_n}})({f})"))[0];
    assert!((circle("(x,y)") - 8.0 * std::f64::consts::PI).abs() < 1e-8);
    assert!(circle("(-y,x)").abs() < 1e-8);
}

/// 点を x + iy と書いた集合と、平面の範囲の上の |z|²
#[test]
fn regions_written_with_real_and_imaginary_parts() {
    let r = &["R=⦃x+iy∣0<=x<=1,0<=y<=1⦄"][..];
    let v = value(r, "@intset((x,y),(x,y)∈∂(R); {d_z})(conj(z))");
    assert!(v[0].abs() < 1e-9 && (v[1] - 2.0).abs() < 1e-9, "{v:?}");
    let v = value(&["R=⦃a+bi∣0<=a<=1,0<=b<=2⦄"], "@intset((x,y),(x,y)∈∂(R); {d_z})(conj(z))");
    assert!(v[0].abs() < 1e-9 && (v[1] - 4.0).abs() < 1e-9, "{v:?}");
    assert!((value(r, "@intset((x,y),(x,y)∈R; {d_A})(abs(z)^(2))")[0] - 2.0 / 3.0).abs() < 1e-9);
    assert!((value(&[], "@intset((x,y),abs(z)<=1; {d_x},{d_y})(abs(z)^(2))")[0] - std::f64::consts::FRAC_PI_2).abs() < 1e-8);
}

#[test]
fn limits_of_a_complex_variable() {
    for (row, want) in [
        ("@lim(z,i) ((z^(2)+1)/(z-i))", [0.0, 2.0]),
        ("@lim(z,1+i) z^(2)", [0.0, 2.0]),
        ("@lim(z,i pi) ((e^(z)+1)/(z-i pi))", [-1.0, 0.0]),
        ("@lim(z,0) ((conj(z)^(2))/(z))", [0.0, 0.0]),
    ] {
        let v = value(&[], row);
        assert!((v[0] - want[0]).abs() < 1e-8 && (v[1] - want[1]).abs() < 1e-8, "{row}: {v:?}");
    }
    assert_eq!(kind(&[], "@lim(z,i) ((z-i)/(z^(2)+1))=1/(2i)"), "成り立つ（真）");
    assert!(kind(&[], "@lim(z,i) ((z-i)/(z^(2)+1))=1/(3i)").starts_with("成り立たない（偽）"));
    // 向きで違う・どの向きからも大きくなる
    for row in ["@lim(z,0) ((conj(z))/(z))", "@lim(w,0) ((conj(w))/(w))", "@lim(z,0) ((Re z)/(z))", "@lim(h,0) ((conj(1+h)-1)/(h))"] {
        assert!(kind(&[], row).starts_with("誤り: 極限は存在しません"), "{row}: {}", kind(&[], row));
    }
    // 値と等しいという主張は、どの値でも偽
    for row in ["@lim(z,0) ((conj(z))/(z))=1", "@lim(z,0) ((conj(z))/(z))=2", "@lim(w,0) ((Re w)/(w))=1"] {
        assert!(kind(&[], row).starts_with("成り立たない（偽）: 極限は存在しません"), "{row}: {}", kind(&[], row));
    }
    assert!(kind(&[], "@lim(z,i) (1/(z-i))").contains("どの向きからでも +∞"));
    // 実数の変数・複素数の印の無い z は、今までどおり
    assert_eq!(value(&[], "@lim(t,0) ((Im e^(it))/(t))"), [1.0, 0.0]);
    assert_eq!(value(&[], "@lim(z,2) ((z^(2)-4)/(z-2))"), [4.0, 0.0]);
}

#[test]
fn derivatives_need_every_direction() {
    let conj = &["f(z)=conj(z)"][..];
    for row in ["f'(z)", "f'(1)", "f'(2)", "f'(1+i)", "f'(1)=1"] {
        assert!(kind(conj, row).contains("複素数の関数として微分できません"), "{row}: {}", kind(conj, row));
    }
    let size = &["f(z)=abs(z)^(2)"][..];
    assert!(kind(size, "f'(1+i)").contains("複素数の関数として微分できません"));
    assert_eq!(value(size, "f'(0)"), [0.0, 0.0]);
    // 微分できる関数・実数の関数
    for (def, row, want) in [
        ("f(z)=z^(2)", "f'(1+i)", [2.0, 2.0]),
        ("f(z)=(Re z+i Im z)^(2)", "f'(1+i)", [2.0, 2.0]),
        ("f(z)=1/z", "f'(i)", [1.0, 0.0]),
        ("f(z)=e^(iz)", "f'(pi)", [0.0, -1.0]),
        ("f(x)=abs(x)", "f'(2)", [1.0, 0.0]),
        ("f(x)=x^(2)", "f'(3)", [6.0, 0.0]),
    ] {
        let v = value(&[def], row);
        assert!((v[0] - want[0]).abs() < 1e-9 && (v[1] - want[1]).abs() < 1e-9, "{def} {row}: {v:?}");
    }
    assert_eq!(kind(&["f(z)=e^(iz)"], "f'(0)=i"), "成り立つ（真）");
    assert!(kind(&["f(z)=e^(iz)"], "f'(0)=1").starts_with("成り立たない（偽）"));
}

#[test]
fn identities_and_bounds_in_complex_letters() {
    for (yes, no) in [
        ("abs(zw)=abs(z)abs(w)", "abs(z+w)=abs(z)+abs(w)"),
        ("conj(zw)=conj(z)conj(w)", "conj(zw)=conj(z)w"),
        ("Re(zw)=Re z Re w-Im z Im w", "Re(zw)=Re z Re w"),
        ("e^(z+w)=e^(z)e^(w)", "(e^(z))^(w)=e^(zw)"),
        ("sqrt(abs(w)^(2))=abs(w)", "sqrt(w^(2))=w"),
        ("abs(z+w)≤abs(z)+abs(w)", "abs(z+w)≥abs(z)+abs(w)"),
        ("abs(abs(z)-abs(w))≤abs(z-w)", "abs(z+w)<abs(z)+abs(w)"),
        ("abs(z_1z_2)=abs(z_1)abs(z_2)", "sqrt(zw)=sqrt(z)sqrt(w)"),
        ("(e^(it))^(3)=e^(3it)", "(e^(it))^(1/2)=e^(it/2)"),
        ("abs(Re w)≤abs(w)", "arg(zw)=arg z+arg w"),
    ] {
        assert!(kind(&[], yes).starts_with("成り立つ（真）"), "{yes}: {}", kind(&[], yes));
        assert!(kind(&[], no).contains("（偽）"), "{no}: {}", kind(&[], no));
    }
    // 空間の座標で読める行は、今までどおり図
    for row in ["conj(z)=z", "abs(e^(iz))=1", "abs(x+y)≤abs(x)+abs(y)"] {
        assert!(!kind(&[], row).contains("成り立"), "{row}: {}", kind(&[], row));
    }
}

#[test]
fn residue_at_infinity() {
    for (row, want) in [("@res(z,∞) (1/z)", -1.0), ("@res(z,∞) ((z^(3))/(z^(2)+1))", 1.0), ("@res(z,∞) (1/z^(2))", 0.0)] {
        let v = value(&[], row);
        assert!((v[0] - want).abs() < 1e-8 && v[1].abs() < 1e-8, "{row}: {v:?}");
    }
}

#[test]
fn oscillating_integrals_over_the_line() {
    // 前は「収束しないようです」・「s = 0 の近くで発散します」だった
    for (yes, no) in [
        ("@int(x,-∞,∞)(e^(ix)/(1+x^(2)))=pi/e", "@int(x,-∞,∞)(e^(ix)/(1+x^(2)))=pi"),
        ("@int(x,-∞,∞)(e^(ix)/(x-i))=2 pi i/e", "@int(x,-∞,∞)(e^(ix)/(x+i))=2 pi i/e"),
        ("@int(s,1-i∞,1+i∞)(e^(s)/s^(2))=2 pi i", "@int(s,1-i∞,1+i∞)(e^(-s)/s^(2))=2 pi i"),
        ("(1/(2 pi i)) @int(s,1-i∞,1+i∞)(e^(2s)/(s^(2)+1))=sin 2", "(1/(2 pi i)) @int(s,1-i∞,1+i∞)(e^(2s)/(s^(2)+1))=cos 2"),
        ("@int(s,-i∞,i∞)(1/(s^(2)-1))=-pi i", "@int(s,-i∞,i∞)(1/(s^(2)-1))=pi i"),
    ] {
        assert_eq!(kind(&[], yes), "成り立つ（真）", "{yes}");
        assert!(kind(&[], no).starts_with("成り立たない（偽）"), "{no}: {}", kind(&[], no));
    }
    // 収束しないものは、値を出さない
    for row in ["@int(x,0,∞)(e^(ix))", "@int(x,-∞,∞)(1/(x+i))", "@int(x,-∞,∞)(e^(ix)/x)"] {
        assert!(kind(&[], row).starts_with("誤り: "), "{row}: {}", kind(&[], row));
    }
    let v = value(&[], "@int(x,0,∞)(e^(ix^(2)))");
    let want = (std::f64::consts::PI / 8.0).sqrt();
    assert!((v[0] - want).abs() < 1e-9 && (v[1] - want).abs() < 1e-9, "フレネル積分: {v:?}");
}

#[test]
fn inverse_laplace_transform_as_a_function() {
    let defs = &["F(s)=1/(s^(2)+4)", "f(t)=(1/(2 pi i)) @int(s,1-i∞,1+i∞)(F(s)e^(st))"][..];
    assert_eq!(kind(defs, "f(1)=sin(2)/2"), "成り立つ（真）");
    assert!(kind(defs, "f(1)=sin(2)").starts_with("成り立たない（偽）"));
    // グラフは、x > 0 で sin(2x)/2、x < 0 で 0（点ごとに積むと、描くのに何分もかかった）
    assert!(kind(defs, "y=f(x)").starts_with("y = f(x"));
    assert!(value(defs, "f(-1)")[0].abs() < 1e-12);
}

#[test]
fn limits_with_complex_values() {
    for (yes, no) in [
        ("@lim(t,0) ((e^(it)-1)/t)=i", "@lim(t,0) ((e^(it)-1)/t)=2i"),
        ("@lim(n,∞) (1+i/n)^(n)=e^(i)", "@lim(n,∞) (1+i/n)^(n)=e"),
        ("@lim(n,∞) (1+(i pi)/n)^(n)=-1", "@lim(n,∞) (1+(i pi)/n)^(n)=1"),
    ] {
        assert_eq!(kind(&[], yes), "成り立つ（真）", "{yes}");
        assert!(kind(&[], no).starts_with("成り立たない（偽）"), "{no}: {}", kind(&[], no));
    }
    let v = value(&[], "@lim(r,0) @intset((z),abs(z)=r; {d_z})(e^(z)/z)");
    assert!(v[0].abs() < 1e-8 && (v[1] - std::f64::consts::TAU).abs() < 1e-8, "{v:?}");
    assert!(kind(&[], "@lim(t,∞) e^(it)").contains("振動"));
    assert!(kind(&[], "@lim(t,∞) (1+it)").contains("虚部が +∞"));
}

#[test]
fn fractions_in_congruences_are_inverses() {
    // 1/2 ≡ 3 (mod 5) を、小数の余り 2.5 と比べて「偽」と答えていた
    for (yes, no) in [
        ("mod((1/2)-(3),5)=0", "mod((1/2)-(2),5)=0"),
        ("mod((@sum(x,1,6) (1/x))-(0),49)=0", "mod((@sum(x,1,6) (1/x))-(0),343)=0"),
        ("mod((@sum(x,1,4) (1/x))-(0),25)=0", "mod((@sum(x,1,4) (1/x))-(0),125)=0"),
        ("mod((6!)-(-1),7)=0", "mod((6!)-(1),7)=0"),
        ("mod((0.5)-(1.5),1)=0", "mod((0.5)-(1.2),1)=0"),
        ("@residue((@prodset(x; 1<=x<=6) x);(-1);7)", "@residue((@prodset(x; 1<=x<=6) x);(1);7)"),
        ("@residue((@sumset(x; 1<=x<=6) (1/x));(0);7)", "@residue((@sumset(x; 1<=x<=6) (1/x));(1);7)"),
        // 項が整数でない和（ガウス和）は、ふつうの和
        ("@residue((@sumset(x; 0<=x<=4) e^(2 pi i x^(2)/5));(sqrt(5));5)", "@residue((@sumset(x; 0<=x<=4) e^(2 pi i x^(2)/5));(0);5)"),
    ] {
        assert!(kind(&[], yes).starts_with("成り立つ（真）"), "{yes}: {}", kind(&[], yes));
        assert!(kind(&[], no).starts_with("成り立たない（偽）"), "{no}: {}", kind(&[], no));
    }
    assert!(kind(&[], "mod((1/5)-(0),5)=0").starts_with("意味が決まりません"));
    assert_eq!(kind(&[], "@residue((@sumset(x; 0<=x<=5) x);6)"), "法 6 で 3");
}

#[test]
fn line_integrals_over_a_union_of_curves() {
    let defs = &["C_1=⦃(t,0)∣0<=t<=1⦄", "C_2=⦃(1,t)∣0<=t<=1⦄"][..];
    assert!((value(defs, "@lebint(C_1∪C_2; {dx}; y)(x)")[0] - 1.0).abs() < 1e-9);
    assert!((value(defs, "@lebint(C_1∪C_2; {dx}; x)(x)")[0] - 0.5).abs() < 1e-9);
    // 数直線の集合の合併は、今までどおり長さで
    assert!((value(&["A=[0,1]", "B=[2,3]"], "@lebint(A∪B; {dx}; x)(x)")[0] - 3.0).abs() < 1e-9);
}

/// 二重の級数と、0 を除く整数の和（`core/src/expand/wide_sums.rs`）。値は手計算（オイラーの和・$\zeta$ の積・$4\zeta(2)\beta(2)$）
#[test]
fn double_series() {
    let pi = std::f64::consts::PI;
    let (z2, z3) = (pi * pi / 6.0, 1.2020569031595942);
    for (row, want) in [
        ("@sum(n,1,∞) ((1)/(n^(2))) @sum(m,1,n) ((1)/(m))", 2.0 * z3),
        ("@sum(n,1,∞) @sum(m,1,n) ((1)/(n^(3)m))", pi.powi(4) / 72.0),
        ("@sum(m,1,∞) @sum(n,1,∞) ((1)/(m^(2)n^(2)))", z2 * z2),
        ("@sum(m,1,∞) @sum(n,1,∞) ((1)/((m+n)^(4)))", z3 - pi.powi(4) / 90.0),
        ("@sum(m,0,∞) @sum(n,0,∞) ((1)/(2^(m)3^(n)))", 3.0),
        ("@sumset(n; n∈ℤ,n≠0) ((1)/(n^(2)))", 2.0 * z2),
        ("@sumset(n; n∈ℤ∖⦃0,1⦄) ((1)/(n^(2)(n-1)^(2)))", 4.0 * z2 - 6.0),
        ("@sumset((m,n); m∈ℤ,n∈ℤ,(m,n)≠(0,0)) ((1)/((m^(2)+n^(2))^(2)))", 4.0 * z2 * 0.915965594177219),
        ("@sumset((m,n); m∈ℤ,m>=1,n∈ℤ,n>=1) ((1)/((m+n)^(3)))", z2 - z3),
    ] {
        let got = value(&[], row)[0];
        assert!((got - want).abs() < 1e-8 * (1.0 + want.abs()), "{row}: {got} ≠ {want}");
    }
    // 発散するもの・足す順番で変わるものは、値を出さない
    for row in [
        "@sum(n,1,∞) ((1)/(n)) @sum(m,1,n) ((1)/(m))",
        "@sum(m,1,∞) @sum(n,1,∞) ((1)/((m+n)^(2)))",
        "@sum(m,1,∞) ((1)/(m^(2))) @sum(n,1,∞) ((1)/(n))",
        "@sumset(n; n∈ℤ,n≠0) ((1)/(n))",
        "@sumset((m,n); m∈ℤ,n∈ℤ,(m,n)≠(0,0)) ((1)/(m^(2)+n^(2)))",
    ] {
        assert!(kind(&[], row).starts_with("誤り: "), "{row}: {}", kind(&[], row));
    }
}

/// 実部と虚部・極形式で決めた複素関数（`core/src/textbook/complex_heads.rs`）
#[test]
fn functions_given_by_real_and_imaginary_parts() {
    let near = |got: [f64; 2], want: [f64; 2]| (got[0] - want[0]).hypot(got[1] - want[1]) < 1e-9;
    let square = &["f(x+iy)=x^(2)-y^(2)+2ixy"][..];
    assert!(near(value(square, "f(1+2i)"), [-3.0, 4.0]));
    assert!(near(value(&["g(x+yi)=e^(x)(cos y+i sin y)"], "g(i pi )"), [-1.0, 0.0]));
    assert!(near(value(&["u(x,y)=x^(2)-y^(2)", "v(x,y)=2xy", "f(x+iy)=u(x,y)+iv(x,y)"], "f(2+i)"), [3.0, 4.0]));
    assert!(near(value(&["h(re^(i theta ))=sqrt(r)e^(i theta /2)"], "h(-4)"), [0.0, 2.0]));
    // 恒等式は、真と偽を対で
    for (row, want) in [("f(z)=z^(2)", "（真）"), ("f(z)=z^(2)+1", "（偽）")] {
        // 画面は、2 つ目の定義の行も一覧に入れて渡す
        let got = kind(&[square[0], row], row);
        assert!(got.contains(want), "{row}: {got}");
    }
    // ふつうの式で決めた関数の 2 つ目の式は、等しいときだけ「真」。違えば方程式の図のまま、上の行とは違うと言う
    assert!(kind(&["f(z)=z(z+1)", "f(z)=z^(2)+z"], "f(z)=z^(2)+z").contains("（真）"));
    let other = kind(&["f(z)=z(z+1)", "f(z)=z^(2)+3"], "f(z)=z^(2)+3");
    assert!(other.starts_with("陰関数") && !other.contains("（真）"), "{other}");
    // もう決めた関数なら、2 つの式の照合
    let own = &["f(z)=z^(2)"][..];
    assert!(kind(own, "f(x+iy)=x^(2)-y^(2)+2ixy").contains("（真）"), "{}", kind(own, "f(x+iy)=x^(2)-y^(2)+2ixy"));
    // 違う式なら、等しくなる点の図（方程式）のまま
    assert_eq!(kind(own, "f(x+iy)=x^(2)+y^(2)+2ixy"), "陰関数");
    // 根の図は、そのまま
    assert!(!kind(&["f(z)=z^(3)-1"], "f(x+iy)=0").contains("定義"));
}
