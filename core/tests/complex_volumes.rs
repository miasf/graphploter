//! 複素数の範囲 ℂ・ℂⁿ・|z| < 1 の上の面積・体積の積分と、円の積の上の周回積分

#[path = "common/view.rs"]
mod view;
use view::Sheet;

const TRUE: &str = "成り立つ（真）";
const FALSE: &str = "成り立たない（偽）";

fn sheet(rows: &str) -> Sheet {
    let rows: Vec<&str> = rows.split(";;").collect();
    let (values, rows): (Vec<&str>, Vec<&str>) = rows.into_iter().partition(|r| r.starts_with('$'));
    values.iter().fold(Sheet::new(&rows).set("line", true), |s, v| {
        let (n, v) = v[1..].split_once('=').unwrap();
        s.param(n, v.parse().unwrap())
    })
}

fn kind(rows: &str) -> String {
    let n = rows.split(";;").filter(|r| !r.starts_with('$')).count();
    sheet(rows).kind(n - 1)
}

fn error(rows: &str) -> String {
    let n = rows.split(";;").filter(|r| !r.starts_with('$')).count();
    sheet(rows).error(n - 1)
}

/// 左辺・正しい右辺・まちがった右辺
fn pairs(list: &[(&str, &str, &str)]) {
    std::thread::scope(|s| {
        for part in list.chunks(list.len().div_ceil(4)) {
            std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, move || {
                for (left, right, wrong) in part {
                    let k = kind(&format!("{left}={right}"));
                    assert!(k.starts_with(TRUE), "{left}={right}: {k}");
                    let k = kind(&format!("{left}={wrong}"));
                    assert!(k.starts_with(FALSE), "{left}={wrong}: {k}");
                }
            }).unwrap();
        }
    });
}

#[test]
fn the_plane_and_discs() {
    pairs(&[
        ("@cvol(ℂ;)(e^(-abs(z)^(2)))", "pi", "2pi"),
        ("@cvol(ℂ;z)(z^(2)conj(z)^(2)e^(-abs(z)^(2)))", "2pi", "pi"),
        ("@cvol(ℂ;z)(z e^(-abs(z)^(2)))", "0", "1"),
        ("@cvol(ℂ;z)((1)/((1+abs(z)^(2))^(2)))", "pi", "2pi"),
        ("@cvol(ℂ;z)((z)/((1+abs(z)^(2))^(3)))", "0", "pi"),
        ("@cvol(ℂ;w)(e^(-abs(w)))", "2pi", "pi"),
        ("@cvol(abs(z)<1;)(abs(z)^(2))", "(pi)/(2)", "pi"),
        ("@cvol(abs(z)<1;)(x^(2)+y^(2))", "(pi)/(2)", "pi"),
        ("@cvol(abs(z)<1;)(z^(2)+1)", "pi", "0"),
        ("@cvol(abs(z)<1;)((1)/(z))", "0", "pi"),
        ("@cvol(1<abs(z)<2;)((1)/(abs(z)^(2)))", "2pi ln(2)", "pi ln(2)"),
        // 中心のずれた円板・半平面・正方形
        ("@cvol(abs(z-1)<1;)(z)", "pi", "0"),
        ("@cvol(abs(z-i)<2;)(z^(2))", "-4pi", "4pi"),
        ("@cvol(⦃z∣(z∈ℂ)∧(Im(z)>0)⦄;)(e^(-abs(z)^(2)))", "(pi)/(2)", "pi"),
        ("@cvol(⦃z∣(z∈ℂ)∧(0<Re(z)<1)∧(0<Im(z)<1)⦄;)(z)", "(1+i)/(2)", "(1-i)/(2)"),
        // 名前の付いた範囲・関数・微分した関数
        ("D=⦃z∣(z∈ℂ)∧(abs(z)<1)⦄;;@cvol(D;z)(1)", "pi", "2pi"),
        ("f(z)=z^(2)+3;;@cvol(abs(z)<1;z)(f(z))", "3pi", "0"),
        ("f(z)=z^(3)-z;;@cvol(abs(z)<1;)(abs(f'(z))^(2))", "4pi", "3pi"),
        ("$a=2;;@cvol(ℂ;z)(e^(-a abs(z)^(2)))", "(pi)/(a)", "pi"),
    ]);
}

#[test]
fn several_complex_variables() {
    pairs(&[
        ("@cvol(ℂ^(2);)(e^(-abs(z)^(2)))", "pi^(2)", "pi"),
        ("@cvol(ℂ^(2);)(e^(-@norm(z)^(2)))", "pi^(2)", "pi"),
        ("@cvol(ℂ^(2);)(abs(z_1)^(2)e^(-abs(z)^(2)))", "pi^(2)", "2pi^(2)"),
        ("@cvol(ℂ^(2);)(z_1 conj(z_2)e^(-abs(z)^(2)))", "0", "1"),
        ("@cvol(ℂ;w)(@cvol(ℂ;z)(e^(-abs(z)^(2)-abs(w)^(2))))", "pi^(2)", "pi"),
        ("@cvol(abs(z)<1,abs(w)<1;z,w)(abs(z+w)^(2))", "pi^(2)", "2pi^(2)"),
        ("@cvol(⦃(z,w)∣((z,w)∈ℂ^(2))∧(abs(z)^(2)+abs(w)^(2)<1)⦄;)(1)", "(pi^(2))/(2)", "pi^(2)"),
        ("@cvol(⦃z∣(z∈ℂ^(3))∧(abs(z)<1)⦄;)(1)", "(pi^(3))/(6)", "(pi^(3))/(5)"),
        ("@cvol(ℂ^(n);)(e^(-abs(z)^(2)))", "pi^(n)", "pi"),
        ("@cvol(⦃z∣(z∈ℂ^(n))∧(abs(z)<1)⦄;)(1)", "(pi^(n))/(n!)", "(pi^(n))/(n)"),
        ("$n=2;;@cvol(ℂ^(n);)(e^(-abs(z)^(2)))", "pi^(n)", "pi"),
    ]);
    assert!(kind("@cvol(ℂ^(n);)(e^(-abs(z)^(2)))=pi^(n)").contains("ほかの n は確かめていません"));
}

/// 発散・絶対収束しない積分・読めない書き方は、値を言わない
#[test]
fn integrals_without_a_value() {
    for row in ["@cvol(ℂ;z)(1)", "@cvol(ℂ;z)((1)/(1+abs(z)^(2)))", "@cvol(abs(z)<1;)((1)/(abs(z)^(2)))"] {
        assert!(kind(row).contains("+∞ に発散"), "{row}: {}", kind(row));
    }
    for (row, word) in [
        ("@cvol(ℂ;z)(z)", "絶対収束しない"),
        ("@cvol(ℂ;z)((z)/(1+abs(z)^(2)))", "絶対収束しない"),
        ("@cvol(abs(z)<1;z)((1)/(z^(2)))", "絶対収束しない"),
        ("@cvol(abs(z)<1;z)(g(z))", "'g'"),
        ("@cvol(abs(z)<1;z)(k z)", "'k'"),
        ("@cvol(abs(z)=1;z)(1)", "面積が 0"),
        ("@cvol(ℂ^(n);)(e^(-abs(z)^(2)))", "n が決まっていません"),
    ] {
        assert!(error(row).contains(word), "{row}: {}", error(row));
    }
}

fn nest(outer: &str, inner: &str, f: &str) -> String {
    format!("@intset((z),{outer}; {{d_z}})(@intset((w),{inner}; {{d_w}})({f}))")
}

#[test]
fn products_of_circles() {
    let (one, two) = ("abs(z)=1", "abs(w)=1");
    let rows = [
        (nest(one, two, "(1)/(zw)"), "-4pi^(2)", "4pi^(2)"),
        // 内側の極が外側の文字と動く
        (nest(one, "abs(w)=2", "(1)/(z(w-z))"), "-4pi^(2)", "0"),
        (nest("abs(z)=2", two, "(1)/(z(w-z))"), "0", "-4pi^(2)"),
        (nest(one, two, "(e^(zw))/(z^(2)w^(2))"), "-4pi^(2)", "0"),
        (nest(one, two, "(1)/(z)+(1)/(w)"), "0", "1"),
        (format!("@intset((u),abs(u)=1; {{d_u}})({})", nest(one, two, "(1)/(z w u)")), "-8pi^(3)i", "8pi^(3)i"),
    ];
    pairs(&rows.iter().map(|(a, b, c)| (a.as_str(), *b, *c)).collect::<Vec<_>>());
    let k = kind(&format!("{}=-4pi^(2)", nest(one, two, "(1)/(zw)")));
    assert!(!k.contains("実数として") && k.contains("留数"), "{k}");
    assert!(error(&nest(one, two, "(1)/(z(w-z))")).contains("経路の上に特異点"));
    assert!(error(&nest(one, two, "(1)/(w-z-1)")).contains("横切る"));
}
