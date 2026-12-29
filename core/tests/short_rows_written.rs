//! 細かい記法の残り（`core/src/textbook/short_rows`）を、短い書き方・教科書の定義の式のまま・名前や数を変えた形の 3 通りで。
//! 真の行と偽の行を対で置く。答えは手計算（二項係数・スターリング数・差分の定義）。1 つの組の、終わりの行が問い、前の行がその定義。
//! 文は `latexToText`・`latexToSetText` の出力
#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn kind(lines: &[&str]) -> String {
    match Sheet::new(lines).read(lines.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

/// 合わない行を全部集めてから落とす
#[track_caller]
fn judged(list: &[(bool, &[&str])]) {
    let bad: Vec<String> = list
        .iter()
        .filter_map(|(truth, lines)| {
            let k = kind(lines);
            let want = if *truth { "成り立つ（真）" } else { "成り立たない（偽）" };
            (!k.starts_with(want)).then(|| format!("{want} {lines:?}: {k}"))
        })
        .collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    // 画面は、どの行も読み、自分の行を定義の並びの終わりにもう 1 度渡す。どの行も答えが終わり、問いの行の答えは同じ
    for (_, lines) in list {
        for k in 0..lines.len() {
            let mut twice = lines.to_vec();
            twice.push(lines[k]);
            let again = kind(&twice);
            if k + 1 == lines.len() {
                assert_eq!(again, kind(lines), "{lines:?}");
            }
        }
    }
}

/// 決めた曲線の上の積分と、a の条件
#[test]
fn contours() {
    judged(&[
        (true, &["C= ⦃(x,y,z)∣abs(z)=2⦄", "@intset(C; {d_z})(((1)/(z-1))) =2 pi i"]),
        (false, &["C= ⦃(x,y,z)∣abs(z)=2⦄", "@intset(C; {d_z})(((1)/(z-3))) =2 pi i"]),
        (true, &["C= ⦃(x,y,z)∣abs(z)=2⦄", "@forall(a∈ℂ) abs(a)<2⇒ @intset(C; {d_z})(((1)/(z-a))) =2 pi i"]),
        (false, &["C= ⦃(x,y,z)∣abs(z)=2⦄", "@forall(a∈ℂ) abs(a)>2⇒ @intset(C; {d_z})(((1)/(z-a))) =2 pi i"]),
        (true, &["C= ⦃(x,y,z)∣abs(z)=2⦄", "abs(a)>2⇒ @intset(C; {d_z})(((1)/(z-a))) =0"]),
        (false, &["C= ⦃(x,y,z)∣abs(z)=2⦄", "abs(a)<2⇒ @intset(C; {d_z})(((1)/(z-a))) =0"]),
        (true, &["K= ⦃w∣(w∈ℂ)∧(abs(w-1)=3)⦄", "@intset(K; {d_w})(((1)/(w-2))) =2 pi i"]),
        (false, &["K= ⦃w∣(w∈ℂ)∧(abs(w-1)=3)⦄", "@intset(K; {d_w})(((1)/(w-5))) =2 pi i"]),
        (true, &["C= ⦃(x,y,z)∣abs(z)=2⦄", "@intset(C; {d_z})(((1)/(z-a))) = @cases(2 pi i, ( abs(a)<2); 0, ( abs(a)>2))"]),
        (false, &["C= ⦃(x,y,z)∣abs(z)=2⦄", "@intset(C; {d_z})(((1)/(z-a))) = @cases(0, ( abs(a)<2); 2 pi i, ( abs(a)>2))"]),
        (false, &["C= ⦃(x,y,z)∣abs(z)=2⦄", "@forall(a∈ℂ) @intset(C; {d_z})(((1)/(z-a))) =2 pi i"]),
        (true, &["C= ⦃(x,y,z)∣abs(z)=2⦄", "@intset(C; {d_z})(((1)/(z-a))) =2 pi i, abs(a)<2"]),
        (false, &["C= ⦃(x,y,z)∣abs(z)=2⦄", "@intset(C; {d_z})(((1)/(z-a))) =2 pi i, abs(a)>2"]),
        (true, &["C= ⦃(x,y,z)∣abs(z)=3⦄", "@forall(b) abs(b)<3⇒((1)/(2 pi i)) @intset(C; {d_z})(((e^(z))/(z-b))) =e^(b)"]),
        (false, &["C= ⦃(x,y,z)∣abs(z)=3⦄", "@forall(b) abs(b)<3⇒((1)/(2 pi i)) @intset(C; {d_z})(((e^(z))/(z-b))) =e^(-b)"]),
        (false, &["C= ⦃(x,y,z)∣abs(z)=3⦄", "@forall(b) abs(b)<4⇒((1)/(2 pi i)) @intset(C; {d_z})(((e^(z))/(z-b))) =e^(b)"]),
        (true, &["D= ⦃z∣abs(z)<=1⦄", "@forall(w∈ℂ) abs(w)<1⇒ @intset((x,y),(x,y)∈∂(D); {d_z})(((1)/(z-w))) =2 pi i"]),
        (false, &["D= ⦃z∣abs(z)<=1⦄", "@forall(w∈ℂ) abs(w)<1⇒ @intset((x,y),(x,y)∈∂(D); {d_z})(((1)/(z-w))) =0"]),
        (true, &["C= ⦃(x,y,z)∣abs(z)=2⦄", "abs(a-1)<((1)/(20))⇒ @intset(C; {d_z})(((1)/(z-a))) =2 pi i"]),
        (false, &["C= ⦃(x,y,z)∣abs(z)=2⦄", "abs(a-3)<((1)/(20))⇒ @intset(C; {d_z})(((1)/(z-a))) =2 pi i"]),
        (true, &["C= ⦃(x,y,z)∣abs(z)=2⦄", "abs(a)>30⇒ @intset(C; {d_z})(((1)/(z-a))) =0"]),
        (false, &["C= ⦃(x,y,z)∣abs(z)=2⦄", "abs(a-1)<1.01⇒ @intset(C; {d_z})(((1)/(z-a))) =2 pi i"]),
        (true, &["C= ⦃(x,y,z)∣abs(z)=2⦄", "abs(a-1)<1⇒ @intset(C; {d_z})(((1)/(z-a))) =2 pi i"]),
        (true, &["C= ⦃(x,y,z)∣abs(z)=2⦄", "abs(a)<=1⇒ @intset(C; {d_z})(((1)/(z-a))) =2 pi i"]),
        (false, &["C= ⦃(x,y,z)∣abs(z)=2⦄", "abs(a)>=3⇒ @intset(C; {d_z})(((1)/(z-a))) =2 pi i"]),
        (true, &["K= ⦃w∣(w∈ℂ)∧(abs(w-i)=2)⦄", "@forall(c) abs(c)<1⇒ @intset(K; {d_w})(((1)/(w-c))) =2 pi i"]),
        (true, &["K(t)=2e^(it)", "abs(b)<2⇒ @intset(K; {d_w})(((1)/(w-b))) =2 pi i"]),
        (false, &["K(t)=2e^(it)", "abs(b)<2⇒ @intset(K; {d_w})(((1)/(w-b))) =-2 pi i"]),
        (false, &["K= ⦃w∣(w∈ℂ)∧(abs(w-i)=2)⦄", "@forall(c) abs(c-i)<2⇒ @intset(K; {d_w})(((1)/((w-c)^(2)))) =2 pi i"]),
    ]);
}

/// 2 つの番号の漸化式: ∀ の付いた行・場合分け・Σ の式
#[test]
fn recurrences() {
    judged(&[
        (true, &["c_(i+1,j+1)=c_(i,j)+c_(i,j+1), c_(i,0)=1, c_(0,j)=0,j>=1", "c_(6,3)=20"]),
        (true, &["@forall(i∈ℤ∩[0,∞)) @forall(j∈ℤ∩[0,∞)) c_(i+1,j+1)=c_(i,j)+c_(i,j+1)", "@forall(i∈ℤ∩[0,∞)) c_(i,0)=1", "@forall(j∈ℤ∩[1,∞)) c_(0,j)=0", "c_(6,3)=20"]),
        (false, &["@forall(i∈ℤ∩[0,∞)) @forall(j∈ℤ∩[0,∞)) c_(i+1,j+1)=c_(i,j)+c_(i,j+1)", "@forall(i∈ℤ∩[0,∞)) c_(i,0)=1", "@forall(j∈ℤ∩[1,∞)) c_(0,j)=0", "c_(6,3)=21"]),
        (true, &["c_(n,k)= @cases(1, (k=0); 0, (n=0,k>=1); c_(n-1,k-1)+c_(n-1,k), (n>=1,k>=1))", "c_(6,3)=20"]),
        (false, &["c_(n,k)= @cases(1, (k=0); 0, (n=0,k>=1); c_(n-1,k-1)+c_(n-1,k), (n>=1,k>=1))", "c_(6,3)=19"]),
        (true, &["S(n,k)= @cases(1, (n=k=0); 0, (n=0∨k=0); kS(n-1,k)+S(n-1,k-1))", "S(5,2)=15"]),
        (false, &["S(n,k)= @cases(1, (n=k=0); 0, (n=0∨k=0); kS(n-1,k)+S(n-1,k-1))", "S(5,2)=16"]),
        (true, &["a_(m,n)=a_(m-1,n)+2a_(m,n-1), a_(m,0)=1, a_(0,n)=1", "a_(2,2)=17"]),
        (false, &["a_(m,n)=a_(m-1,n)+2a_(m,n-1), a_(m,0)=1, a_(0,n)=1", "a_(2,2)=12"]),
        (true, &["S(n,k)=kS(n-1,k)+S(n-1,k-1), S(0,0)=1, S(n,0)=0 (n>=1), S(0,k)=0,k>=1", "S(5,3)=((1)/(3!)) @sum(j,0,3) (-1)^(3-j) nCr(3,j) j^(5)"]),
        (false, &["S(n,k)=kS(n-1,k)+S(n-1,k-1), S(0,0)=1, S(n,0)=0 (n>=1), S(0,k)=0,k>=1", "S(5,3)=((1)/(2!)) @sum(j,0,3) (-1)^(3-j) nCr(3,j) j^(5)"]),
        (true, &["q_(m+1,r)=q_(m,r)+q_(m,r-1) (m>=0,r>=1), q_(m,0)=1, q_(0,r)=0,r>=1", "q_(7,2)=21"]),
        (false, &["q_(m+1,r)=q_(m,r)+q_(m,r-1) (m>=0,r>=1), q_(m,0)=1, q_(0,r)=0,r>=1", "q_(7,2)=20"]),
        (true, &["@forall(n∈ℤ∩[1,∞)) @forall(k∈ℤ∩[1,∞)) s(n,k)=s(n-1,k-1)+(n-1)s(n-1,k)", "s(0,0)=1", "@forall(n∈ℤ∩[1,∞)) s(n,0)=0", "@forall(k∈ℤ∩[1,∞)) s(0,k)=0", "s(5,2)=50"]),
        (false, &["@forall(n∈ℤ∩[1,∞)) @forall(k∈ℤ∩[1,∞)) s(n,k)=s(n-1,k-1)+(n-1)s(n-1,k)", "s(0,0)=1", "@forall(n∈ℤ∩[1,∞)) s(n,0)=0", "@forall(k∈ℤ∩[1,∞)) s(0,k)=0", "s(5,2)=35"]),
        (true, &["s(n,k)= @cases(1, (n=0,k=0); 0, (n=0,k>=1); 0, (n>=1,k=0); s(n-1,k-1)+(n-1)s(n-1,k), (n,k>=1))", "s(5,2)=50"]),
        (false, &["s(n,k)= @cases(1, (n=0,k=0); 0, (n=0,k>=1); 0, (n>=1,k=0); s(n-1,k-1)+(n-1)s(n-1,k), (n,k>=1))", "s(5,2)=49"]),
        (true, &["p_(i,j)= @cases(1, (i=0∨j=0); p_(i-1,j)+p_(i,j-1))", "p_(3,3)= nCr(6,3)"]),
        (false, &["p_(i,j)= @cases(1, (i=0∨j=0); p_(i-1,j)+p_(i,j-1))", "p_(3,3)= nCr(6,2)"]),
        (true, &["p_(i,j)= @cases(1, (i=0∨j=0); p_(i-1,j)+p_(i,j-1)+p_(i-1,j-1))", "p_(3,3)=63"]),
        (false, &["p_(i,j)= @cases(1, (i=0∨j=0); p_(i-1,j)+p_(i,j-1)+p_(i-1,j-1))", "p_(3,3)=64"]),
        (false, &["c_(i+1,j+1)=c_(i,j)+c_(i,j+1), c_(i,0)=1, c_(0,j)=0,j>=1", "@forall(n∈ℤ∩[0,∞)) @forall(k∈ℤ∩[0,∞)) c_(n,k)= nCr(n+1,k)"]),
        (true, &["C(n,k)=((n!)/(k!(n-k)!))", "C(6,3)=20"]),
        (true, &["C(n,k)= nCr(n,k)", "C(6,3)=C(5,2)+C(5,3)"]),
        (false, &["c_(i+1,j+1)=c_(i,j)+c_(i,j+1), c_(i,0)=1, c_(0,j)=0,j>=1", "c_(n,k)=c_(n,n-k)+1"]),
    ]);
}

/// 微分の作用素: 行 D=d/dx・微分の記号のまま・極限の定義・どの関数でも
#[test]
fn operators() {
    judged(&[
        (true, &["D= @diff(x)", "(xD)^(2)=x^(2)D^(2)+xD"]),
        (true, &["@forall(f) x @diff(x) (x @diff(x) f )=x^(2) @diff(x,2) f +x @diff(x) f"]),
        (true, &["x @diff(x) (x @diff(x) f )=x^(2) @diff(x,2) f +x @diff(x) f"]),
        (true, &["@diff(x) (xf(x))-x @diff(x) f(x)=f(x)"]),
        (true, &["D= @diff(t)", "(tD)^(2)=t^(2)D^(2)+tD"]),
        (false, &["D= @diff(t)", "(tD)^(2)=t^(2)D^(2)"]),
        (true, &["D= @diff(x)", "@forall(f) D(xf)-xD(f)=f"]),
        (false, &["D= @diff(x)", "@forall(f) D(xf)-xD(f)=0"]),
        (true, &["D(f)=f'", "D(x^(3))=3x^(2)"]),
        (false, &["D(f)=f'", "D(x^(3))=3x^(3)"]),
        (true, &["D(f)(x)= @lim(h,0) ((f(x+h)-f(x))/(h))", "D(x^(3))=3x^(2)"]),
        (true, &["D= @diff(x)", "(D^(2)-3D+2)(e^(x)+5e^(2x))=0"]),
        (false, &["D= @diff(x)", "(D^(2)-3D+2)(e^(x)+5e^(3x))=0"]),
        (true, &["D= @diff(x)", "@forall(f) [D,x]f=f"]),
        (false, &["D= @diff(x)", "@forall(f) [D,x]f=xf"]),
        (false, &["D= @diff(x)", "Dxf=xDf"]),
        (true, &["D= @diff(t)", "@forall(u) D(t^(2)u)-t^(2)Du=2tu"]),
        (false, &["D= @diff(t)", "@forall(u) D(t^(2)u)-t^(2)Du=tu"]),
        (true, &["@diff(t) (t^(2)u(t))-t^(2) @diff(t) u(t)=2tu(t)"]),
        (true, &["@forall(u) @diff(t) (t^(2)u(t))-t^(2) @diff(t) u(t)=2tu(t)"]),
        (false, &["@forall(u) @diff(t) (t^(2)u(t))-t^(2) @diff(t) u(t)=tu(t)"]),
        (true, &["T(g)(t)= @lim(h,0) ((g(t+h)-g(t))/(h))", "T(t^(4))=4t^(3)"]),
        (false, &["T(g)(t)= @lim(h,0) ((g(t+h)-g(t))/(h))", "T(t^(4))=t^(3)"]),
        (true, &["D(f)(x)= @lim(h,0) ((f(x+h)-f(x))/(h))", "[D,x]=1"]),
        (false, &["D(f)(x)= @lim(h,0) ((f(x+h)-f(x))/(h))", "[D,x]=0"]),
        (true, &["D(f)=f'", "D(x^(3))=3x^(2)"]),
        (true, &["L(f)(x)= @lim(k,0) ((f(x+k)-f(x))/(k))", "J(f)(x)= @int(t,0,x)(f(t))", "p(x)= sin x", "J(L(p))(x)=p(x)-p(0)"]),
        (false, &["L(f)(x)= @lim(k,0) ((f(x+k)-f(x))/(k))", "J(f)(x)= @int(t,0,x)(f(t))", "p(x)= cos x", "J(L(p))(x)=p(x)"]),
        (true, &["L(f)(x)= @lim(k,0) ((f(x+k)-f(x))/(k))", "p(x)=x^(3)", "L(p)(2)=12"]),
    ]);
}

/// 命題: 矢印・∀p,q・{⊤,⊥}
#[test]
fn truth_tables() {
    judged(&[
        (true, &["@forall(p) @forall(q) (p⇒q)⇔(¬p∨q)"]),
        (false, &["@forall(p) @forall(q) (p⇒q)⇔(q⇒p)"]),
        (true, &["@forall(p∈⦃⊤,⊥⦄) @forall(q∈⦃⊤,⊥⦄) (p⇒q)⇔(¬p∨q)"]),
        (true, &["@forall(r) @forall(s) (r⊃s)⇔(¬r∨s)"]),
        (false, &["@forall(r) @forall(s) (r⊃s)⇔(¬s∨r)"]),
        (true, &["@forall(r) r∨¬r"]),
        (true, &["@forall(p) @forall(q) @forall(r) ((p⇒q)∧(q⇒r))⇒(p⇒r)"]),
        (false, &["@forall(p) @forall(q) @forall(r) ((p⇒q)∧(p⇒r))⇒(q⇒r)"]),
        (true, &["@forall(P∈⦃⊤,⊥⦄) @forall(Q∈⦃⊤,⊥⦄) ¬(P∧Q)⇔(¬P∨¬Q)"]),
        (false, &["@forall(P∈⦃⊤,⊥⦄) @forall(Q∈⦃⊤,⊥⦄) ¬(P∧Q)⇔(¬P∧¬Q)"]),
        (true, &["@exists(p) @exists(q) p⇒q"]),
    ]);
}

/// 離散フーリエ変換とたたみ込み
#[test]
fn transforms() {
    judged(&[
        (true, &["x=(0,1,0,0)", "{dft} (x)=(1,-i,-1,i)"]),
        (true, &["x=(0,1,0,0)", "{hat_x}_(k)= @sum(n,0,3) x_(n)e^(-2 pi ikn/4)", "{hat_x} =(1,-i,-1,i)"]),
        (true, &["x=(0,1,0,0)", "{hat_x}_(k)= @sum(n,0,3) x_(n)e^(-2 pi ikn/4),0<=k<=3", "{hat_x} =(1,-i,-1,i)"]),
        (false, &["x=(0,1,0,0)", "{hat_x}_(k)= @sum(n,0,3) x_(n)e^(-2 pi ikn/4),0<=k<=3", "{hat_x} =(1,i,-1,-i)"]),
        (true, &["x=(0,1,0,0)", "{hat_x}_(k)= @sum(n,0,3) x_(n) exp (-((2 pi ikn)/(4)))", "{hat_x}_3=i"]),
        (false, &["x=(0,1,0,0)", "{hat_x}_(k)= @sum(n,0,3) x_(n) exp (-((2 pi ikn)/(4)))", "{hat_x}_3=-i"]),
        (true, &["f=(1,2,0)", "F_(m)= @sum(j,0,2) f_(j)e^(-2 pi imj/3)", "F_0=3"]),
        (true, &["f=(1,2,0)", "F_(m)= @sum(j,0,2) f_(j)e^(-2 pi imj/3)", "F_1=- sqrt(3)i"]),
        (false, &["f=(1,2,0)", "F_(m)= @sum(j,0,2) f_(j)e^(-2 pi imj/3)", "F_1= sqrt(3)i"]),
        (true, &["f=(1,2,0)", "{dft} (f)=(3,- sqrt(3)i, sqrt(3)i)"]),
        (false, &["f=(1,2,0)", "{dft} (f)=(3, sqrt(3)i,- sqrt(3)i)"]),
        (true, &["a=(1,2,3)", "b=(4,5,6)", "a ⊛ b=(4,13,28,27,18)"]),
        (true, &["a=(1,2,3)", "b=(4,5,6)", "@falling(a*b,n) = @sumset(m; ⊤) a_(m)b_(n-m)", "@falling(a*b,2) =28"]),
        (false, &["a=(1,2,3)", "b=(4,5,6)", "@falling(a*b,n) = @sumset(m; ⊤) a_(m)b_(n-m)", "@falling(a*b,2) =32"]),
        (true, &["u=(1,-1)", "v=(1,1,1)", "u ⊛ v=(1,0,0,-1)"]),
        (false, &["u=(1,-1)", "v=(1,1,1)", "u ⊛ v=(1,0,0,1)"]),
        (true, &["u=(1,-1)", "v=(1,1,1)", "w_(n)= @sumset((i,j); i+j=n) u_(i)v_(j)", "w_3=-1"]),
        (false, &["u=(1,-1)", "v=(1,1,1)", "w_(n)= @sumset((i,j); i+j=n) u_(i)v_(j)", "w_3=1"]),
        (true, &["b=(1,0,2)", "B_(k)= @sum(n,0,2) b_(n)e^(-2 pi ikn/3) (k=0,1,2)", "B_0=3"]),
        (false, &["b=(1,0,2)", "B_(k)= @sum(n,0,2) b_(n)e^(-2 pi ikn/3) (k=0,1,2)", "B_0=2"]),
        (true, &["b=(1,0,2)", "B_(k)= @sum(n,0,2) b_(n)e^(-2 pi ikn/3),0<=k<3", "B= {dft} (b)"]),
        (false, &["b=(1,0,2)", "B_(k)= @sum(n,0,2) b_(n)e^(2 pi ikn/3),0<=k<3", "B= {dft} (b)"]),
        (true, &["b=(1,0,2)", "B= {dft} (b)", "b_(n)=((1)/(3)) @sum(k,0,2) B_(k)e^(2 pi ikn/3)"]),
        (true, &["y=(1,2)", "{dft} (y)=(3,-1)"]),
        (false, &["y=(1,2)", "{dft} (y)=(3,1)"]),
        (true, &["p=(2,1)", "q=(1,3)", "r_(k)= @sumset((i,j); i+j=k) p_(i)q_(j)", "r=(2,7,3)"]),
        (false, &["p=(2,1)", "q=(1,3)", "r_(k)= @sumset((i,j); i+j=k) p_(i)q_(j)", "r=(2,6,3)"]),
        (true, &["p=(2,1)", "q=(1,3)", "p ⊛ q=(2,7,3)"]),
        (false, &["p=(2,1)", "q=(1,3)", "p ⊛ q=(2,6,3)"]),
        (true, &["p=(2,1)", "q=(1,3)", "r_(k)= @sum(i,0,k) p_(i)q_(k-i)", "r_1=7"]),
        (true, &["p=(2,1)", "q=(1,3)", "(2+t)(1+3t)=2+7t+3t^(2)"]),
        (true, &["p=(2,1)", "q=(1,3)", "p @cyclic q=(5,7)"]),
        (false, &["p=(2,1)", "q=(1,3)", "p @cyclic q=(7,5)"]),
    ]);
}

/// 差分・和分・ずらす作用素
#[test]
fn differences() {
    judged(&[
        (true, &["@lap n^(@under(3))=3n^(@under(2))"]),
        (true, &["@forall(n∈ℕ) (n+1)^(@under(3))-n^(@under(3))=3n^(@under(2))"]),
        (false, &["@forall(n∈ℕ) (n+1)^(@under(3))-n^(@under(3))=3n^(2)"]),
        (true, &["(n+1)n(n-1)-n(n-1)(n-2)=3n(n-1)"]),
        (true, &["@lap m^(@under(4))=4m^(@under(3))"]),
        (false, &["@lap m^(@under(4))=3m^(@under(3))"]),
        (true, &["a_(n)=n^(2)", "@lap a_(n)=2n+1"]),
        (true, &["a_(n)=n^(2)", "@forall(n∈ℤ) a_(n+1)-a_(n)=2n+1"]),
        (false, &["a_(n)=n^(2)", "@forall(n∈ℕ) a_(n+1)-a_(n)=2n"]),
        (true, &["@backdiff(2) =(1-E^(-1))^(2)"]),
        (false, &["@backdiff(2) =(E-1)^(2)"]),
        (true, &["@grad =1-E^(-1)"]),
        (false, &["@grad =E^(-1)-1"]),
        (true, &["@backdiff(2) =1-2E^(-1)+E^(-2)"]),
        (true, &["@findiff(2) =E^(2)-2E+1"]),
        (false, &["@findiff(2) =E^(2)-1"]),
        (true, &["a=(3,1,4)", "a_1+a_2+…+a_(n)=8"]),
        (false, &["a=(3,1,4)", "a_1+a_2+…+a_(n)=9"]),
        (true, &["b=(3,1,4)", "b_1b_2…b_(n)=12"]),
        (false, &["b=(3,1,4)", "b_1b_2…b_(n)=13"]),
        (true, &["b_(n)=3^(n)", "(E-3)b_(n)=0"]),
        (false, &["b_(n)=3^(n)", "@forall(n∈ℕ) b_(n+1)-2b_(n)=0"]),
        (true, &["@lap @grad = @grad {Delta}"]),
        (true, &["@backdiff(2) =E^(-2) @findiff(2)"]),
        (false, &["@lap = @findiff(2)"]),
        (true, &["@lap f(n)=f(n+1)-f(n)"]),
        (true, &["@sum(k,0,n-1) k^(@under(2))=((n^(@under(3)))/(3))"]),
        (false, &["@sum(k,0,n-1) k^(@under(2))=((n^(@under(3)))/(2))"]),
        (true, &["@sum(k,0,n-1) k(k-1)=((n(n-1)(n-2))/(3))"]),
        (true, &["a=(2,5)", "a_1+a_2+…+a_(n)= @sum(i,1,2) a_(i)"]),
        (false, &["a=(2,5)", "a_1a_2…a_(n)= @sum(i,1,2) a_(i)"]),
    ]);
}

/// 最小の最大・取る点
#[test]
fn games() {
    judged(&[
        (true, &["@min(x,0,1) @max(y,0,1) (x-y)^(2)=((1)/(4))"]),
        (false, &["@min(x,0,1) @max(y,0,1) (x-y)^(2)=0"]),
        (true, &["@forall(x,0,1) @exists(y,0,1) (x-y)^(2)>=((1)/(4))"]),
        (false, &["@forall(x,0,1) @exists(y,0,1) (x-y)^(2)>((1)/(4))"]),
        (true, &["@exists(x,0,1) @forall(y,0,1) (x-y)^(2)<=((1)/(4))"]),
        (false, &["@exists(x,0,1) @forall(y,0,1) (x-y)^(2)<((1)/(4))"]),
        (true, &["A=(⦃1,2⦄)", "B=(⦃1,2,3⦄)", "@choicemin(s∈A) @choicemax(t∈B) (st-t^(2))=0"]),
        (false, &["A=(⦃1,2⦄)", "B=(⦃1,2,3⦄)", "@choicemin(s∈A) @choicemax(t∈B) (st-t^(2))=1"]),
        (true, &["f(x,y)=(x-y)^(2)", "@max(y,0,1) @min(x,0,1) f(x,y)< @min(x,0,1) @max(y,0,1) f(x,y)"]),
        (false, &["f(x,y)=(x-y)^(2)", "@max(y,0,1) @min(x,0,1) f(x,y)> @min(x,0,1) @max(y,0,1) f(x,y)"]),
        (true, &["{argmin}_(x∈ℝ)(x^(2)-4x)=2"]),
        (true, &["⦃x∣(x∈ℝ)∧(@forall(y) x^(2)-4x<=y^(2)-4y)⦄=⦃2⦄"]),
        (false, &["⦃x∣(x∈ℝ)∧(@forall(y) x^(2)-4x<=y^(2)-4y)⦄=⦃3⦄"]),
        (true, &["{argmin}_(u∈ℝ)(u^(2)+6u)=-3"]),
        (false, &["{argmin}_(u∈ℝ)(u^(2)+6u)=3"]),
        (true, &["@min(u,0,2) @max(v,0,1) (u-2v)^(2)=1"]),
        (false, &["@min(u,0,2) @max(v,0,1) (u-2v)^(2)=0"]),
        (true, &["@max(v,0,1) @min(u,0,2) (u-2v)^(2)=0"]),
        (true, &["{argmin}_(v∈⦃1,2,3⦄)(v-2)^(2)= @fracpart(2)"]),
        (false, &["{argmin}_(v∈⦃1,2,3⦄)(v-2)^(2)= @fracpart(1)"]),
        (true, &["⦃v∣(v∈⦃1,2,3⦄)∧(@forall(w∈⦃1,2,3⦄) (v-2)^(2)<=(w-2)^(2))⦄=⦃2⦄"]),
        (true, &["@max({lambda}∈[0,∞)) @min(x∈ℝ) (x^(2)+ {lambda} (2-x))= @min(x∈[2,∞)) x^(2)"]),
        (false, &["@max({lambda}∈[0,∞)) @min(x∈ℝ) (x^(2)+ {lambda} (2-x))= @min(x∈[1,∞)) x^(2)"]),
    ]);
}

/// 並びの項: … の並べ書き・∀i・Σ・Π
#[test]
fn items() {
    judged(&[
        (false, &["C(t)= @cases(2e^(it),0<=t<=2 pi)", "@int(t,0,2 pi)(((C'(t))/(C(t)-3))) =2 pi i"]),
        (true, &["a=(1,3,7)", "a_1<a_2<…<a_(n)"]),
        (false, &["a=(1,7,3)", "a_1<a_2<…<a_(n)"]),
        (true, &["a=(1,3,7)", "@forall(i∈⦃1,2⦄) a_(i)<a_(i+1)"]),
        (false, &["a=(1,7,3)", "@forall(i∈⦃1,2⦄) a_(i)<a_(i+1)"]),
        (true, &["a=(1,3,7)", "@forall(i∈⦃1,2,3⦄) @forall(j∈⦃1,2,3⦄) i<j⇒a_(i)<a_(j)"]),
        (false, &["a=(1,7,3)", "@forall(i∈⦃1,2,3⦄) @forall(j∈⦃1,2,3⦄) i<j⇒a_(i)<a_(j)"]),
        (true, &["a=(3,1,4)", "@sum(i,1,3) a_(i)=8"]),
        (false, &["a=(3,1,4)", "@sum(i,1,3) a_(i)=9"]),
        (true, &["b=(3,1,4)", "@prod(i,1,3) b_(i)=12"]),
        (true, &["x=(1,3,7)", "@forall(i∈⦃1,2⦄) x_(i)<x_(i+1)"]),
        (false, &["x=(1,7,3)", "@forall(i∈⦃1,2⦄) x_(i)<x_(i+1)"]),
        (true, &["a=(1,3,7)", "@forall(k∈ℤ) 1<=k<3⇒a_(k)<a_(k+1)"]),
        (false, &["a=(1,7,3)", "@forall(k∈ℤ) 1<=k<3⇒a_(k)<a_(k+1)"]),
        (true, &["a=(1,3,7)", "a_(i)<a_(i+1),1<=i<=2"]),
        (false, &["a=(1,7,3)", "a_(i)<a_(i+1),1<=i<=2"]),
        (true, &["a=(1,3,7)", "@exists(i∈⦃1,2,3⦄) a_(i)=3"]),
        (false, &["a=(1,3,7)", "@exists(i∈⦃1,2,3⦄) a_(i)=4"]),
        (true, &["a=(5,3,7)", "@forall(i∈⦃1,2,3⦄) @exists(j∈⦃1,2,3⦄) a_(i)≠a_(j)"]),
        (false, &["a=(5,3,7)", "@exists(i∈⦃1,2,3⦄) @forall(j∈⦃1,2,3⦄) a_(i)<a_(j)"]),
        (true, &["a=(5,3,7)", "@exists(i∈⦃1,2,3⦄) @forall(j∈⦃1,2,3⦄) a_(i)<=a_(j)"]),
        (true, &["v=(2,4,8)", "@forall(k∈⦃1,2⦄) v_(k+1)=2v_(k)"]),
        (false, &["v=(2,4,9)", "@forall(k∈⦃1,2⦄) v_(k+1)=2v_(k)"]),
        (true, &["D(au+bv,w)=aD(u,w)+bD(v,w)", "D(u,v)=-D(v,u)", "D(e_1,e_2)=1", "D(Au,Av)= @det (A)D(u,v)"]),
    ]);
}

/// 決められない行は、真とも偽とも言わず、何が足りないかを書く
#[test]
fn what_is_missing() {
    let says = |lines: &[&str], words: &[&str]| {
        let k = kind(lines);
        assert!(words.iter().all(|w| k.contains(w)) && !k.contains("（真）") && !k.contains("（偽）"), "{lines:?}: {k}");
    };
    // ℕ は 1 以上なので、i = 0 の行を決める式が無い
    says(&["@forall(i∈ℕ) @forall(j∈ℕ) c_(i+1,j+1)=c_(i,j)+c_(i,j+1)", "c_(i,0)=1", "c_(0,j)=0,j>=1", "c_(6,3)=20"], &["決まっていません", "ℕ は 1 以上"]);
    // どの番号でもの等式は、調べた範囲だけ
    says(&["c_(n+1,k+1)=c_(n,k)+c_(n,k+1), c_(n,0)=1, c_(0,k)=0,k>=1", "@forall(n∈ℤ∩[0,∞)) @forall(k∈ℤ∩[0,∞)) c_(n,k)= nCr(n,k)"], &["調べた"]);
    // a の条件が ≤ なら、特異点が曲線に乗る a がある
    let k = kind(&["C= ⦃(x,y,z)∣abs(z)=2⦄", "@forall(a∈ℂ) abs(a)<=2⇒ @intset(C; {d_z})(((1)/(z-a))) =2 pi i"]);
    assert!(k.starts_with("真か偽か決まりません") && k.contains("|a| = 2"), "{k}");
    // ⇒ の無い、並びの外の番号
    says(&["a=(1,3,7)", "@forall(k∈⦃1,2,3⦄) a_(k)<a_(k+1)"], &["3 個の並び", "4 番目"]);
}

/// 行を分けて打った一覧の、決める側の行の答え（問いの行だけでなく、どの行も画面に出る）
#[test]
fn rows_that_define() {
    let says = |lines: &[&str], k: usize, words: &[&str]| {
        let mut twice = lines.to_vec();
        twice.push(lines[k]);
        let got = kind(&twice);
        assert!(words.iter().all(|w| got.contains(w)), "{:?}: {got}", lines[k]);
    };
    let pascal = ["c_(i+1,j+1)=c_(i,j)+c_(i,j+1)", "c_(i,0)=1", "c_(0,j)=0,j>=1", "c_(6,3)=20"];
    says(&pascal, 0, &["c の定義", "端から埋めた表"]);
    says(&pascal, 1, &["c(i,0) の定義"]);
    says(&pascal, 2, &["c(0,j) の定義"]);
    let list = ["x=(0,1,0,0)", "{hat_x}_(k)= @sum(n,0,3) x_(n)e^(-2 pi ikn/4)", "{hat_x}_1", "{dft} (x)=(1,-i,-1,i)", "{hat_x} =(1,-i,-1,i)"];
    says(&list, 0, &["数の並び x（4 個"]);
    says(&list, 1, &["(1, −i, −1, i)"]);
    says(&list, 3, &["成り立つ（真）"]);
    says(&list, 4, &["成り立つ（真）"]);
    let ring = ["C= ⦃(x,y,z)∣abs(z)=2⦄", "abs(a)<1", "@intset(C; {d_z})(((1)/(z-a))) =2 pi i"];
    says(&ring, 1, &["a の条件"]);
    says(&ring, 2, &["成り立つ（真）"]);
    // 式で決めた C(n,k) の漸化式は、行の順によらず主張
    for lines in [["C(n,k)= nCr(n,k)", "C(n,k)=C(n-1,k-1)+C(n-1,k)"], ["C(n,k)=C(n-1,k-1)+C(n-1,k)", "C(n,k)= nCr(n,k)"]] {
        let got = kind(&lines);
        assert!(!got.contains("決まっていません"), "{got}");
    }
}

/// 名前を通して使ったスライダーも、行が使ったスライダーに数える（動かしたとき、答えが古いままにならない）
#[test]
fn sliders_behind_names() {
    for (rows, used) in [
        (&["a=(1,s,0,0)", "{dft} (a)"][..], "s"),
        (&["a=(1,3s,7)", "@forall(i∈⦃1,2⦄) a_(i)<a_(i+1)"][..], "s"),
        (&["a=(1,3s,7)", "a_1<a_2<…<a_(n)"][..], "s"),
        (&["w=(1,s)", "m_(i,j)=m_(i-1,j)+w_(1)+w_(2)j, m_(0,j)=0", "m_(2,3)=17"][..], "s"),
        (&["f(x,y)=(x-sy)^(2)", "@min(x,0,1) @max(y,0,1) f(x,y)"][..], "s"),
    ] {
        let names = Sheet::new(rows).param("s", 2.0).mesh(rows.len() - 1).used_params();
        assert!(names.split(',').any(|n| n == used), "{rows:?}: {names}");
    }
}

/// 変換の名前の等式の行があっても、ほかの行のたたみ込みは読める
#[test]
fn an_equation_is_not_a_definition() {
    let got = kind(&["{dft} (x)=(1,-i,-1,i)", "a=(1,2,3)", "b=(4,5,6)", "a ⊛ b"]);
    assert!(got.contains("(4, 13, 28, 27, 18)"), "{got}");
}

/// 式で書いたスライダー ω は、小数でなく式の値で
#[test]
fn written_roots_of_unity() {
    let rows = ["x=(0,1,0,0)", "{hat_x}_(k)= @sum(n,0,3) x_(n) {omega} ^(kn)", "{hat_x} =(1,-i,-1,i)"];
    let w = num_complex::Complex64::from_polar(1.0, -std::f64::consts::FRAC_PI_2);
    let params: graph_core::eval::Params = [("omega".to_string(), w)].into();
    let read = |written: &str| {
        graph_core::written_sliders(written);
        let mut own = [rows[2].to_string()];
        let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap();
        graph_core::views::look(&own[0], &params, &graph_core::equation::Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "").unwrap().kind
    };
    assert!(read("{omega} =e^(-2 pi i/4)").starts_with("成り立つ（真）"));
    // 動かして小数になれば、真とも偽とも言わない
    let loose = read("");
    assert!(!loose.contains("（真）") && !loose.contains("（偽）"), "{loose}");
}

/// 約束で決めた写像・関数を関数に写す行の組は、漸化式・作用素と読まない（今までの答え）
#[test]
fn other_rows_right() {
    let rules = ["D(au+bv,w)=a D(u,w)+b D(v,w)", "D(u,v)=-D(v,u)", "D(e_1,e_2)=1", "D(Au,Av)= @det (A)D(u,v)"];
    for (k, words) in [(0, "D の性質"), (1, "D の性質"), (2, "D の性質"), (3, "成り立つ（真）")] {
        let got = Sheet::new(&rules).kind(k);
        assert!(got.contains(words), "{}: {got}", rules[k]);
    }
    let maps = ["L(f)(x)= @lim(k,0) ((f(x+k)-f(x))/(k))", "J(f)(x)= @int(t,0,x)(f(t))", "p(x)= sin x", "J(L(p))(x)=p(x)-p(0)"];
    assert!(Sheet::new(&maps).kind(3).starts_with("成り立つ（真）"));
    assert!(Sheet::new(&maps).kind(0).contains("L(f)(x) の定義"));
    let calls = Sheet::new(&["g(x)=x^(2)", "T(f,x)=T(f∘f,x)+f(x)", "T(g,1)"]).error(2);
    assert!(calls.contains("呼び続けています"), "{calls}");
}
