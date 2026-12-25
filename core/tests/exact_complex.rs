//! 複素数の厳密値・留数・留数による実積分（文書 8 の CF0。`core/src/exact/complex.rs`・`residue.rs`）

use graph_core::eval::Params;
use graph_core::exact::{evaluate, Outcome, Report};

fn run(src: &str) -> Report {
    let params = Params::new();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &params));
    evaluate(src, &params)
}

fn found(src: &str) -> String {
    let r = run(src);
    match r.outcome {
        Outcome::Found(_) => r.latex,
        other => panic!("{src}: {other:?}"),
    }
}

fn nothing(src: &str) {
    let r = run(src);
    assert!(!matches!(r.outcome, Outcome::Found(_) | Outcome::Guess(_)), "{src}: 出してはいけない {}", r.latex);
}

/// 計画の終わりの条件の例
#[test]
fn plan_examples() {
    assert_eq!(found("(1+i)^10"), "32i");
    assert_eq!(found("e^(i π/3)"), r"\frac{1}{2}+\frac{\sqrt{3}}{2}i");
    assert_eq!(found("ln(-1)"), r"\pi i");
    assert_eq!(found("z^3=1"), r"z=1,\ -\frac{1}{2}\pm \frac{\sqrt{3}}{2}i");
    assert_eq!(found("@res(z,i) 1/(z^2+1)"), r"-\frac{1}{2}i");
    assert_eq!(found("@res(z,0) e^z/z^3"), r"\frac{1}{2}");
    assert_eq!(found("@int(x,-∞,∞) cos(x)/(x^2+1)"), r"\frac{\pi}{e}");
    assert_eq!(found("@int(x,-∞,∞) 1/(x^2+2x+5)"), r"\frac{\pi}{2}");
}

/// 複素数の値: 四則・主値のべき・指数と対数・三角関数・Re・Im・共役
#[test]
fn values() {
    assert_eq!(found("1/(1+i)"), r"\frac{1}{2}-\frac{1}{2}i");
    assert_eq!(found("(3+4i)^(1/2)"), "2+i");
    assert_eq!(found("i^i"), r"e^{-\frac{\pi}{2}}");
    assert_eq!(found("abs(3+4i)"), "5");
    assert_eq!(found("arg(1+i)"), r"\frac{\pi}{4}");
    assert_eq!(found("conj(2-3i)"), "2+3i");
    assert_eq!(found("ln(3+4i)"), r"\ln 5+\arctan\left(\frac{4}{3}\right)i");
    // e^{a+bi} はそのまま。Re・Im の中だけ開く
    assert_eq!(found("e^(1+i)"), "e^{1+i}");
    assert_eq!(found("Re(e^(1+i))"), r"e\cos 1");
    assert_eq!(found("Im(e^(1+i))"), r"e\sin 1");
    // 主値の対数: ln(e^{4i}) の虚部は (−π, π] に戻す
    assert_eq!(found("ln(e^(i*4))"), r"\left(4-2\pi\right)i");
    assert_eq!(found("sin(i)"), r"i\sinh 1");
    assert_eq!(found("cos(1+i)"), r"\cos 1\cosh 1-i\sin 1\sinh 1");
}

/// 虚部の書き方: 数を引数にした関数で終わるなら i を前に、和なら括弧に入れる（2+\sqrt{3}i と読めないように）
#[test]
fn imaginary_part_latex() {
    assert_eq!(found("sinh(1)·i"), r"i\sinh 1");
    assert_eq!(found("(2+sqrt(3))*i"), r"\left(2+\sqrt{3}\right)i");
    assert_eq!(found("1+(2+sqrt(3))*i"), r"1+\left(2+\sqrt{3}\right)i");
    assert_eq!(found("-(2+sqrt(3))*i"), r"-\left(2+\sqrt{3}\right)i");
    // 1 つの分数なら括弧は要らない
    assert_eq!(found("(1+i)/(1-sqrt(3)i)"), r"\frac{1-\sqrt{3}}{4}+\frac{1+\sqrt{3}}{4}i");
}

/// 文字が z の方程式は、複素数の解を全部出す
#[test]
fn z_equations() {
    assert_eq!(found("z^4=-1"), r"z=\frac{\sqrt{2}}{2}\pm \frac{\sqrt{2}}{2}i,\ -\frac{\sqrt{2}}{2}\pm \frac{\sqrt{2}}{2}i");
    assert_eq!(found("z^2=i"), r"z=\pm\left(\frac{\sqrt{2}}{2}+\frac{\sqrt{2}}{2}i\right)");
    assert_eq!(found("z^2+z+1=0"), r"z=-\frac{1}{2}\pm \frac{\sqrt{3}}{2}i");
    // 4 次の既約な多項式の根（二重根号 √(7 − 4√3) = 2 − √3 を 1 回だけ外す）
    assert_eq!(found("z^4+14z^2+1=0"), r"z=\pm \left(2+\sqrt{3}\right)i,\ \pm \left(2-\sqrt{3}\right)i");
}

/// 留数: 極・ローラン展開・真性特異点
#[test]
fn residues() {
    assert_eq!(found("@res(z,0) cot(z)"), "1");
    assert_eq!(found("@res(z,π) 1/sin(z)"), "-1");
    assert_eq!(found("@res(z,0) e^(1/z)"), "1");
}

/// 円の上の複素積分は、円の中の留数の和の 2πi 倍
#[test]
fn circle_contours() {
    assert_eq!(found("@intset((z),abs(z)=2; {d_z})(1/(z^2+1))"), "0");
    assert_eq!(found("@intset((z),abs(z)=4; {d_z})(1/sin(z))"), r"-2\pi i");
    assert_eq!(found("@intset((z),abs(z)=1; {d_z})(e^z/z^2)"), r"2\pi i");
}

/// 留数による実積分: ジョルダンの補題・主値の半分の留数・偶関数の半分・z = e^{iθ} の置き換え
#[test]
fn real_integrals() {
    assert_eq!(found("@int(x,-∞,∞) sin(x)/x"), r"\pi");
    assert_eq!(found("@int(x,0,∞) cos(x)/(x^2+1)"), r"\frac{\pi}{2e}");
    assert_eq!(found("@int(θ,0,2π) 1/(2+sin(θ))"), r"\frac{2\sqrt{3}\pi}{3}");
    // 4 次の既約な分母の根で、二重根号を 2 回外して 0 になっていた
    assert_eq!(found("@int(θ,0,2π) 1/(2+sin(θ))^2"), r"\frac{4\sqrt{3}\pi}{9}");
    assert_eq!(found("@int(θ,0,2π) 1/(5+4cos(θ))"), r"\frac{2\pi}{3}");
    assert_eq!(found("@int(x,-∞,∞) x^2/(x^4+1)"), r"\frac{\sqrt{2}\pi}{2}");
    assert_eq!(found("@int(x,-∞,∞) cos(2x)/(x^2+1)^2"), r"\frac{3\pi}{2e^{2}}");
}

/// 実数の 4 次方程式の二重根号（文書 8 の CF0 で直した solve の √ の外し方）
#[test]
fn real_quartic_denest() {
    assert_eq!(found("x^4-14x^2+1=0"), r"x=-2\pm \sqrt{3},\ 2\pm \sqrt{3}");
}

/// 経路の上に極があれば出さない
#[test]
fn traced_contours() {
    // 円でない閉じた経路: 楕円・レムニスケート・角のある輪・鎖の 1 つ
    assert_eq!(found("@intset((z),abs(z-1)+abs(z+1)=4; {d_z})(1/z)"), r"2\pi i");
    assert_eq!(found("@intset((z),abs(z-1)+abs(z+1)=4; {d_z})(e^z/(z-1))"), r"2\pi ei");
    assert_eq!(found("@intset((z),abs(z^2-1)=2; {d_z})(1/(z-2))"), "0");
    assert_eq!(found("@intset((z),abs(z^2-1)=1/2; {d_z})(1/(z^2-1))"), "0");
    assert_eq!(found("@intset((z),abs(z^2-1)=1/2; {d_z})(2z/(z^2-1))"), r"4\pi i");
    assert_eq!(found("@intset((z),abs(sin(z))=1,abs(Re(z))<=pi/2; {d_z})(1/(z-1))"), r"2\pi i");
    // 輪の間（内の輪は時計回り）
    assert_eq!(found("@intset((z),abs(abs(z)-2)=1; {d_z})(1/z)"), "0");
    // 端のある弧・経路の上の極・正則でない中身・輪の決まらない経路は、厳密な値を出さない
    nothing("@intset((z),abs(z)=1,Im(z)>=0; {d_z})(1/z)");
    nothing("@intset((z),abs(z-1)+abs(z+1)=4; {d_z})(1/(z-2))");
    nothing("@intset((z),abs(z-1)+abs(z+1)=4; {d_z})(conj(z))");
    nothing("@intset((z),abs(sin(z))=1; {d_z})(1/(z-1))");
}

#[test]
fn pole_on_contour() {
    nothing("@intset((z),abs(z)=1; {d_z})(1/(z-1))");
}

/// 画面へ渡す極形式（文書 8 の区切りで利用者が決めた 8）と示した理由（決めたこと 12）。`exact_eval` は厳密値の Worker が呼ぶ口
#[test]
fn polar_and_notes_reach_the_screen() {
    let polar = |src: &str| graph_core::exact_eval(src, "", "", &[], "", 0.0).polar();
    assert_eq!(polar("1+i"), r"\sqrt{2}e^{\frac{\pi}{4}i}");
    assert_eq!(polar("(1-sqrt(3)i)^5"), r"32e^{\frac{\pi}{3}i}");
    // 実数・偏角が π の有理数倍でない値には出さない
    assert_eq!(polar("-1"), "");
    assert_eq!(polar("3+4i"), "");
    let notes = graph_core::exact_eval("@lim(x,0) x^2 sin(1/x)", "", "", &[], "", 0.0).notes();
    assert_eq!(notes, r"$\lvert \sin\left(\frac{1}{x}\right)\rvert \le 1$ と $x^{2} \to 0$ から（はさみうち）");
    assert_eq!(graph_core::exact_eval("@lim(x,0) sin(x)/x", "", "", &[], "", 0.0).notes(), "");
}
