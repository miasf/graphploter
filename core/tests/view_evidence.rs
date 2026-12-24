//! 文の証拠と反例の絵（文書 33 の TS2・文書 31 の LF5。`core/src/views/evidence.rs`）のテスト。答えは手で計算したもの。
//! 行の文は `latexToText`・`latexToSetText` の出力
#[path = "common/view.rs"]
mod view;

use graph_core::eval::Params;
use graph_core::expand::{install, Defs};
use graph_core::scene::{Layer, Role, Scene, Write};
use graph_core::views::{look, Look};
use view::points;

const VIEW: [f64; 6] = [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0];

/// 最後の行を、⚙ の値（`a=1 b=2`）とスライダー（同じ書き方）で読む。画面と同じく、名前を付けた文を先に開く
fn read(rows: &[&str], settings: &str, sliders: &str) -> Look {
    let params: Params = sliders.split_whitespace().map(|p| p.split_once('=').unwrap()).map(|(n, v)| (n.to_string(), num_complex::Complex64::new(v.parse().unwrap(), 0.0))).collect();
    let mut own = [rows.last().unwrap().to_string()];
    let all = rows.join("\n");
    let all = graph_core::generic::open(&all, &mut own, &params).unwrap().unwrap_or(all);
    let _defs = install(Defs::parse(&all, &params));
    let settings: Vec<&str> = settings.split_whitespace().collect();
    look(&own[0], &params, &graph_core::equation::Space::standard(), VIEW, true, &settings.join("\n")).unwrap_or_else(|e| panic!("{rows:?}: {e}"))
}

fn scene(rows: &[&str], settings: &str, sliders: &str) -> Scene {
    let l = read(rows, &format!("evon=true {settings}"), sliders);
    l.over.unwrap_or_else(|| panic!("{rows:?} に図が無い: {}", l.kind))
}

fn told(s: &Scene) -> String {
    s.notes.join(" ／ ")
}

#[track_caller]
fn number(s: &Scene, head: &str) -> f64 {
    let all = told(s);
    let rest = all.split(&format!("{head} = ")).nth(1).unwrap_or_else(|| panic!("「{head} = 」が無い: {all}"));
    rest.replace('−', "-").chars().take_while(|c| c.is_ascii_digit() || matches!(c, '.' | '-')).collect::<String>().parse().unwrap_or_else(|_| panic!("数でない: {all}"))
}

fn of_role(s: &Scene, role: Role) -> Vec<&Layer> {
    s.points.iter().filter(|l| l.role == role).collect()
}

fn limit(guard: &str, goal: &str) -> String {
    format!("@forall({{varepsilon}}∈(0,∞)) @exists({{delta}}∈(0,∞)) @forall(x) {guard} ⇒ {goal}")
}

const DELTA: &str = "使える最大の δ";

/// 図を入れても、答えの文は変わらない
#[test]
fn the_answer_does_not_change_with_the_switch() {
    let rows = [
        limit("0< abs(x-2)< {delta}", "abs(x^(2)-4)< {varepsilon}"),
        limit("0< abs(x-2)< {delta}", "abs(x^(2)-5)< {varepsilon}"),
        "@forall(x) x^(2)>=2x-1".into(),
        "@forall(x) x^(2)>2x-1".into(),
        "@exists(x) x^(2)=2".into(),
        "@forall(x) @forall(y) (x^(2)+y^(2)<=1⇒x+y<=1)".into(),
        "@forall(x∈[0,1]) x∈[0,1)".into(),
        "@forall({varepsilon}∈(0,∞)) @exists(N∈ℤ) @forall(n∈ℤ∩[N,∞)) abs(((n)/(n+1))-1)< {varepsilon}".into(),
    ];
    for r in &rows {
        let (off, on) = (read(&[r], "", ""), read(&[r], "evon=true", ""));
        assert!(off.over.is_none() && on.over.is_some(), "{r}");
        assert_eq!(off.kind, on.kind, "{r}");
        for set in ["evon=true eveps=0.3", "evon=true evown=true evdel=0.2", "evon=true evat=3"] {
            assert_eq!(read(&[r], set, "").kind, off.kind, "{r} {set}");
        }
    }
    // ∀・∃ の無い行には出ない
    assert!(read(&["y=x^(2)"], "evon=true", "").over.is_none());
}

#[test]
fn largest_delta_of_a_written_limit() {
    use std::f64::consts::FRAC_PI_6;
    for (place, goal, eps, want) in [
        ("x-2", "x^(2)-4", 0.5, 4.5f64.sqrt() - 2.0),
        ("x-1", "((1)/(x))-1", 0.5, 1.0 / 3.0),
        ("x", "sin x", 0.5, FRAC_PI_6),
        ("x-2", "x^(2)-4", 1.5, 5.5f64.sqrt() - 2.0),
        // sin u / u = 1/2 の u = 1.895494 で 1/u
        ("x", "x sin(((1)/(x)))", 0.5, 0.527_567),
        ("x-1", "2x-2", 0.5, 0.25),
        // 書く順番を替えても同じ
        ("2-x", "4-x^(2)", 0.5, 4.5f64.sqrt() - 2.0),
    ] {
        let s = scene(&[&limit(&format!("0< abs({place})< {{delta}}"), &format!("abs({goal})< {{varepsilon}}"))], &format!("eveps={eps}"), "");
        assert!((number(&s, DELTA) - want).abs() < 1e-4, "{goal}: {}", told(&s));
        assert!(told(&s).contains("区間演算で確かめました"), "{goal}: {}", told(&s));
        // 曲線・横の帯・縦の帯
        assert!(s.lines.iter().any(|l| l.role == Role::Main) && s.fills.iter().any(|l| l.name == "|y − L| < ε") && s.fills.iter().any(|l| l.name == DELTA), "{goal}");
    }
}

/// 定義どおりの文・名前を付けた文・極限の行の ⚙ で、同じ δ・同じ絵
#[test]
fn three_ways_to_ask_give_the_same_picture() {
    let cont = "{Cont} (f,a):⇔@forall({varepsilon}∈(0,∞)) @exists({delta}∈(0,∞)) @forall(x) abs(x-a)< {delta} ⇒ abs(f(x)-f(a))< {varepsilon}";
    let written = scene(&[&limit("0< abs(x-2)< {delta}", "abs(x^(2)-4)< {varepsilon}")], "eveps=0.5", "");
    let named = scene(&[cont, "f(x)=x^(2)", "{Cont} (f,2)"], "eveps=0.5", "");
    let row = read(&["@lim(x,2) x^(2)"], "nbhd=true nbeps=0.5", "").over.unwrap();
    let line = |s: &Scene| s.notes.iter().find(|n| n.contains(DELTA)).cloned().unwrap();
    assert_eq!(line(&written), line(&row));
    assert_eq!(line(&named), line(&row));
    let fills = |s: &Scene| s.fills.iter().map(|l| (l.name.clone(), l.points.clone())).collect::<Vec<_>>();
    assert_eq!(fills(&written), fills(&row));
    assert_eq!(fills(&named), fills(&row));
}

/// 名前は何でもよく、札と注は書いた名前で出る
#[test]
fn names_do_not_matter() {
    let s = scene(&["@forall(h∈(0,∞)) @exists(r∈(0,∞)) @forall(t) 0< abs(t-2)<r ⇒ abs(t^(2)-4)<h"], "eveps=0.5", "");
    assert!((number(&s, "使える最大の r") - 0.12132).abs() < 1e-5, "{}", told(&s));
    assert!(s.labels.iter().any(|l| l.text == "L + h"));
    // 同じ名前のスライダーがあっても、量化した文字のほう
    let r = limit("0< abs(x-2)< {delta}", "abs(x^(2)-4)< {varepsilon}");
    assert_eq!(told(&scene(&[&r], "eveps=0.5", "delta=9 x=4 varepsilon=3")), told(&scene(&[&r], "eveps=0.5", "")));
}

/// ≤ で書いた端
#[test]
fn closed_bands_and_closed_guards() {
    let s = scene(&[&limit("abs(x-1)<= {delta}", "abs(2x-2)<= {varepsilon}")], "eveps=0.5", "");
    assert!((number(&s, "使える δ の上限") - 0.25).abs() < 1e-6, "{}", told(&s));
    // sin x の山 1 は、≤ 1 なら入り、< 1 なら外れる
    let all = scene(&[&limit("abs(x)< {delta}", "abs(sin x)<= {varepsilon}")], "eveps=1", "");
    assert!(told(&all).contains("どんな δ でも使えます"), "{}", told(&all));
    let some = scene(&[&limit("abs(x)< {delta}", "abs(sin x)< {varepsilon}")], "eveps=1", "");
    assert!((number(&some, DELTA) - std::f64::consts::FRAC_PI_2).abs() < 1e-5, "{}", told(&some));
}

#[test]
fn false_limits_start_from_the_counterexample() {
    // x² → 5: 初めの ε は反例の 1。外れるのは左だけ（右は 4 < x² < 6 の間）
    let wrong = limit("0< abs(x-2)< {delta}", "abs(x^(2)-5)< {varepsilon}");
    let s = scene(&[&wrong], "", "");
    assert!(told(&s).contains("ε = 1 のとき、どんな δ でも外れます") && told(&s).contains("外れるのは左側だけ"), "{}", told(&s));
    let marks = points(of_role(&s, Role::Warn)[0]);
    assert!(marks.iter().all(|p| p[0] < 2.0 && (p[1] - 5.0).abs() >= 1.0) && marks.iter().any(|p| p[0] > 1.9), "{marks:?}");
    // ε = 2 なら使える: 3 < x² < 7、左へ 2 − √3 = 0.268。それでも文は偽
    let s = scene(&[&wrong], "eveps=2", "");
    assert!((number(&s, DELTA) - (2.0 - 3f64.sqrt())).abs() < 1e-4 && told(&s).contains("文は成り立ちません"), "{}", told(&s));
    // 段差: 左だけ外れる
    let step = ["H(x)= @cases(1, x>=0; 0)", &limit("0< abs(x)< {delta}", "abs(H(x)-1)< {varepsilon}")];
    let s = scene(&step, "", "");
    assert!(told(&s).contains("どんな δ でも外れます") && told(&s).contains("外れるのは左側だけ"), "{}", told(&s));
    // 0 < の無い文は、x = a そのもので外れる
    let s = scene(&[&limit("abs(x-2)< {delta}", "abs(((x^(2)-4)/(x-2))-4)< {varepsilon}")], "eveps=0.5", "");
    assert!(told(&s).contains("0.5"), "{}", told(&s));
    let s = scene(&["g(x)= @cases(5, x=2; x)", &limit("abs(x-2)< {delta}", "abs(g(x)-2)< {varepsilon}")], "eveps=0.5", "");
    assert!(told(&s).contains("x = 2 そのもので 5"), "{}", told(&s));
}

#[test]
fn a_delta_of_your_own() {
    let r = limit("0< abs(x-2)< {delta}", "abs(x^(2)-4)< {varepsilon}");
    let good = scene(&[&r], "eveps=0.5 evown=true evdel=0.1", "");
    assert!(told(&good).contains("ε = 0.5、δ = 0.1 のとき、全部、帯の中（区間演算で確かめました）") && (number(&good, DELTA) - 0.12132).abs() < 1e-5, "{}", told(&good));
    assert!(of_role(&good, Role::Warn).is_empty());
    let bad = scene(&[&r], "eveps=0.5 evown=true evdel=0.2", "");
    let mark = points(of_role(&bad, Role::Warn)[0])[0];
    assert!((mark[0] - 2.0).abs() < 0.2 && (mark[1] - 4.0).abs() >= 0.5 && (mark[1] - mark[0] * mark[0]).abs() < 1e-9, "{mark:?}");
    // 帯に入る所と外れる所を、分けて描く
    assert!(bad.lines.iter().any(|l| l.role == Role::Warn && l.name == "帯から外れる所"));
    // つかめる点: ε の端と δ の端
    let keys: Vec<&str> = bad.handles.iter().flat_map(|h| &h.write).filter_map(|w| if let Write::Slide { key, .. } = w { Some(key.as_str()) } else { None }).collect();
    assert_eq!(keys, ["eveps", "evdel"]);
}

#[test]
fn sliders_are_the_widths() {
    let r = "@forall(x) 0< abs(x-2)< {delta} ⇒ abs(x^(2)-4)< {varepsilon}";
    // |289/64 − 4| = 33/64
    let s = scene(&[r], "", "varepsilon=0.5 delta=0.2");
    assert!(told(&s).contains("x = 2.125") && told(&s).contains("0.51562"), "{}", told(&s));
    assert_eq!(points(of_role(&s, Role::Warn)[0]), [[2.125, 4.515625, 0.0]]);
    let s = scene(&[r], "", "varepsilon=0.5 delta=0.1");
    assert!(of_role(&s, Role::Warn).is_empty() && told(&s).contains("全部、帯の中"), "{}", told(&s));
    let knobs: Vec<(&str, f64, Option<&str>)> = s.knobs.iter().map(|k| (k.key, k.value, k.slider.as_deref())).collect();
    assert_eq!(knobs, [("eveps", 0.5, Some("varepsilon")), ("evdel", 0.1, Some("delta"))]);
    assert!(s.handles.iter().flat_map(|h| &h.write).any(|w| matches!(w, Write::Slide { key, .. } if key == "param:delta")));
}

/// ∀x∈(0,1) のように範囲のある文は、範囲の外を外れる点に数えない
#[test]
fn ranges_of_the_variable() {
    // √x < 1/2 は x < 1/4。範囲が無ければ左は定義されない
    let s = scene(&["@forall({varepsilon}∈(0,∞)) @exists({delta}∈(0,∞)) @forall(x∈(0,1)) abs(x)< {delta} ⇒ abs(sqrt(x))< {varepsilon}"], "eveps=0.5", "");
    assert!((number(&s, DELTA) - 0.25).abs() < 1e-6, "{}", told(&s));
    // (0, 1) の上の x は 1 に届かないので、ε = 1 ならどの δ でもよい。[0, 1] なら δ = 1
    let row = |r: &str| format!("@forall({{varepsilon}}∈(0,∞)) @exists({{delta}}∈(0,∞)) @forall(x∈{r}) abs(x)< {{delta}} ⇒ abs(x)< {{varepsilon}}");
    let open = scene(&[&row("(0,1)")], "eveps=1", "");
    assert!(told(&open).contains("どんな δ でも使えます"), "{}", told(&open));
    let shut = scene(&[&row("[0,1]")], "eveps=1", "");
    assert!((number(&shut, DELTA) - 1.0).abs() < 1e-6, "{}", told(&shut));
    // 曲線も範囲の中だけ
    assert!(open.lines.iter().find(|l| l.role == Role::Main).unwrap().points.chunks(3).filter(|p| p[0].is_finite()).all(|p| (0.0..=1.0).contains(&p[0])));
    // 段差の右だけを見れば、極限は 1
    let s = scene(&["H(x)= @cases(1, x>=0; 0)", &limit("0<x< {delta}", "abs(H(x)-1)< {varepsilon}")], "eveps=0.5", "");
    assert!(told(&s).contains("どんな δ でも使えます"), "{}", told(&s));
}

#[test]
fn far_away_and_infinite_values() {
    let s = scene(&["@forall({varepsilon}∈(0,∞)) @exists(M) @forall(x) x>M⇒ abs(((1)/(x)))< {varepsilon}"], "eveps=0.5", "");
    assert!(told(&s).contains("x > 2 なら全部、帯の中"), "{}", told(&s));
    let s = scene(&["@forall({varepsilon}∈(0,∞)) @exists(M) @forall(x) x>M⇒ abs(((1)/(x)))< {varepsilon}"], "eveps=0.5 evown=true evdel=1", "");
    assert!(told(&s).contains("外れる点があります") && (number(&s, "使える最小の M") - 2.0).abs() < 1e-6, "{}", told(&s));
    // 1/x² > 4 は |x| < 1/2
    let s = scene(&["@forall(K) @exists({delta}∈(0,∞)) @forall(x) 0< abs(x)< {delta} ⇒((1)/(x^(2)))>K"], "eveps=4", "");
    assert!((number(&s, DELTA) - 0.5).abs() < 1e-6, "{}", told(&s));
}

#[test]
fn sequences() {
    let r = "@forall({varepsilon}∈(0,∞)) @exists(N∈ℤ) @forall(n∈ℤ∩[N,∞)) abs(((n)/(n+1))-1)< {varepsilon}";
    let s = scene(&[r], "eveps=0.1", "");
    assert_eq!(number(&s, "使える最小の N"), 10.0, "{}", told(&s));
    // n > N と書けば 1 つ小さい
    let after = scene(&[&r.replace("[N,∞)", "(N,∞)")], "eveps=0.1", "");
    assert_eq!(number(&after, "使える最小の N"), 9.0, "{}", told(&after));
    // 1/(n+1) ≤ 1/10 は n = 9 から
    let shut = scene(&[&r.replace("< {varepsilon}", "<= {varepsilon}")], "eveps=0.1", "");
    assert_eq!(number(&shut, "使える最小の N"), 9.0, "{}", told(&shut));
    let own = scene(&[r], "eveps=0.1 evown=true evdel=6", "");
    assert!(told(&own).contains("N = 6 のとき、外れる項があります: n = 6"), "{}", told(&own));
    // (−1)ⁿ は 1 に近づかない
    let no = scene(&["@forall({varepsilon}∈(0,∞)) @exists(N∈ℕ) @forall(n∈ℕ) n>=N⇒ abs((-1)^(n)-1)< {varepsilon}"], "eveps=0.5", "");
    assert!(told(&no).contains("どんな N でも外れる項が残ります"), "{}", told(&no));
}

#[test]
fn uniform_continuity() {
    let r = "@forall({varepsilon}∈(0,∞)) @exists({delta}∈(0,∞)) @forall(x,0,1) @forall(y,0,1) abs(x-y)< {delta} ⇒ abs(x^(2)-y^(2))< {varepsilon}";
    let s = scene(&[r], "eveps=0.5", "");
    // 2δ − δ² = 1/2
    assert!((number(&s, DELTA) - (1.0 - 0.5f64.sqrt())).abs() < 1e-5, "{}", told(&s));
    let bad = scene(&[r], "eveps=0.5 evown=true evdel=0.4", "");
    let two = points(of_role(&bad, Role::Warn)[0]);
    assert!(two.len() == 2 && (two[0][0] - two[1][0]).abs() < 0.4 && (two[0][1] - two[1][1]).abs() >= 0.5 - 1e-9, "{two:?} {}", told(&bad));
    // 数直線の全部では、一様連続でない
    let no = scene(&["@forall({varepsilon}∈(0,∞)) @exists({delta}∈(0,∞)) @forall(x) @forall(y) abs(x-y)< {delta} ⇒ abs(x^(2)-y^(2))< {varepsilon}"], "", "");
    assert!(told(&no).contains("x によらない δ がありません"), "{}", told(&no));
}

/// 外側の文字: 答えの側が選んだ値か、⚙ の値で 1 つ見せる
#[test]
fn letters_outside() {
    let every = "@forall(a) @forall({varepsilon}∈(0,∞)) @exists({delta}∈(0,∞)) @forall(x) abs(x-a)< {delta} ⇒ abs(f(x)-f(a))< {varepsilon}";
    let s = scene(&["f(x)=x^(2)", every], "eveps=0.5 evat=2", "");
    assert!((number(&s, DELTA) - 0.12132).abs() < 1e-5, "{}", told(&s));
    assert!(s.handles.iter().any(|h| h.write[0] == Write::Setting("evat".into()) && h.at == [2.0, 4.0, 0.0]));
    // L = 4 を答えの側が選ぶ
    let some = scene(&["@exists(L) @forall({varepsilon}∈(0,∞)) @exists({delta}∈(0,∞)) @forall(x) 0< abs(x-2)< {delta} ⇒ abs(x^(2)-L)< {varepsilon}"], "eveps=0.5", "");
    assert!(told(&some).contains("L = 4 のとき") && (number(&some, DELTA) - 0.12132).abs() < 1e-5, "{}", told(&some));
}

/// 帯の幅が ε でない文・δ を先に選ぶ文は、違う絵を出さずに理由を言う
#[test]
fn no_picture_that_would_mislead() {
    let half = scene(&[&limit("abs(x-2)< {delta}", "abs(x^(2)-4)<(( {varepsilon} )/(2))")], "", "");
    assert!(told(&half).contains("証拠の図:") && half.fills.is_empty(), "{}", told(&half));
    let first = scene(&["@exists({delta}∈(0,∞)) @forall({varepsilon}∈(0,∞)) @forall(x) abs(x-2)< {delta} ⇒ abs(x^(2)-4)< {varepsilon}"], "", "");
    assert!(told(&first).contains("先に選ぶ") && first.fills.is_empty(), "{}", told(&first));
}

// ---- LF5 ----

#[test]
fn one_variable_inequalities() {
    // (x − 1)² ≥ 0。反例の点は無い
    let s = scene(&["@forall(x) x^(2)>=2x-1"], "", "");
    assert!(of_role(&s, Role::Warn).is_empty() && of_role(&s, Role::Result).is_empty() && told(&s).contains("反例はありません"), "{}", told(&s));
    assert_eq!(s.lines.iter().map(|l| l.name.as_str()).filter(|n| n.contains('辺')).collect::<Vec<_>>(), ["左辺", "右辺"]);
    let s = scene(&["@forall(x) x^(2)>2x-1"], "", "");
    assert_eq!(points(of_role(&s, Role::Warn)[0]), [[1.0, 1.0, 0.0], [1.0, 1.0, 0.0]]);
    assert!(told(&s).contains("x = 1: 1 > 1 は成り立たない"), "{}", told(&s));
    let s = scene(&["@forall(x,0,1) x(1-x)<((1)/(4))"], "", "");
    assert_eq!(points(of_role(&s, Role::Warn)[0])[0], [0.5, 0.25, 0.0], "{}", told(&s));
    let s = scene(&["@exists(x) x^(2)=2"], "", "");
    let p = points(of_role(&s, Role::Result)[0])[0];
    assert!((p[0].abs() - 2f64.sqrt()).abs() < 1e-5, "{p:?}");
    let s = scene(&["@exists(x) x^(2)=-1"], "", "");
    assert!(of_role(&s, Role::Result).is_empty() && told(&s).contains("例はありません"), "{}", told(&s));
    // 前提を満たさない点は、反例でない
    let s = scene(&["@forall(x) (x>0⇒x^(2)>x)"], "", "");
    let p = points(of_role(&s, Role::Warn)[0])[0];
    assert!(p[0] > 0.0 && p[0] <= 1.0, "{p:?}");
    let s = scene(&["@forall(x) (x>0⇒x^(2)>x)"], "evat=-1", "");
    assert!(of_role(&s, Role::Warn).is_empty() && told(&s).contains("前提を満たさない"), "{}", told(&s));
    // つかんで動かした所
    let s = scene(&["@forall(x) x^(2)>2x-1"], "evat=3", "");
    assert!(told(&s).contains("x = 3: 9 > 5 は成り立つ") && of_role(&s, Role::Warn).is_empty(), "{}", told(&s));
}

#[test]
fn counterexamples_with_sine() {
    let l = read(&["@forall(x) x sin x<=3"], "evon=true", "");
    assert!(l.kind.contains("反例: x = "), "{}", l.kind);
    let p = points(of_role(l.over.as_ref().unwrap(), Role::Warn)[0])[0];
    assert!((p[0] * p[0].sin() - p[1]).abs() < 1e-9 && p[1] > 3.0, "{p:?}");
}

#[test]
fn points_of_the_plane() {
    let s = scene(&["@forall(x) @forall(y) (x^(2)+y^(2)<=1⇒x+y<=1)"], "", "");
    let p = points(of_role(&s, Role::Warn)[0])[0];
    assert!(p[0] * p[0] + p[1] * p[1] <= 1.0 && p[0] + p[1] > 1.0, "{p:?}");
    // 前提の円板の面積は π（切った三角形の和）
    let disk = s.fills.iter().find(|l| l.name == "前提の成り立つ所").unwrap();
    let area: f64 = points(disk).chunks(3).map(|t| 0.5 * ((t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[2][0] - t[0][0]) * (t[1][1] - t[0][1])).abs()).sum();
    assert!((area - std::f64::consts::PI).abs() < 0.05, "{area}");
    // 点の変数でも。(3/5, 4/5) で 7/5
    let l = read(&["@forall(v∈[-∞,∞]×[-∞,∞]) @norm(v) <=1⇒v_1+v_2<=1"], "evon=true", "");
    assert!(l.kind.contains("反例: v = (3/5, 4/5)"), "{}", l.kind);
    assert_eq!(points(of_role(l.over.as_ref().unwrap(), Role::Warn)[0]), [[0.6, 0.8, 0.0]]);
    // √2 < 3/2 なので真
    let l = read(&["@forall(v∈[-∞,∞]×[-∞,∞]) @norm(v) <=1⇒v_1+v_2<=((3)/(2))"], "evon=true", "");
    assert!(l.kind.starts_with("成り立つ（真）") && told(l.over.as_ref().unwrap()).contains("反例はありません"), "{}", l.kind);
    // 7/5 < √2 なので、狭い所にしか反例が無い
    let l = read(&["@forall(v∈[-∞,∞]×[-∞,∞]) @norm(v) <=1⇒v_1+v_2<=((7)/(5))"], "evon=true", "");
    assert!(l.kind.starts_with("成り立たない（偽）。反例: v = ("), "{}", l.kind);
}

#[test]
fn sets_on_the_line() {
    let open = "{Open} (S):⇔@forall(p∈S) @exists(r∈(0,∞)) @forall(x) abs(x-p)<r⇒x∈S";
    let s = scene(&[open, "{Open} ([0,1))"], "", "");
    // p = 0 では、どの r でも左が外
    let p = points(of_role(&s, Role::Warn)[0])[0];
    assert!(p[0] < 0.0 && told(&s).contains("r をどう選んでも外れます") && s.labels.iter().any(|l| l.text == "p = 0"), "{p:?} {}", told(&s));
    // 区間に点を足した集合: その点が反例
    let l = read(&[open, "{Open} ((0,2)∪⦃c⦄)"], "evon=true", "c=2.5");
    assert!(l.kind.contains("反例: p = 5/2") || l.kind.contains("反例: p = 2.5"), "{}", l.kind);
    assert!(read(&[open, "{Open} ((0,2)∪⦃c⦄)"], "", "c=1").kind.starts_with("成り立つ（真）"));
    // r = 0.5 を選んで見せる外れる x も、その p から 0.5 より近い、S の外の点
    let s = l.over.unwrap();
    let x = points(of_role(&s, Role::Warn)[0])[0][0];
    assert!((x - 2.5).abs() < 0.5 && x != 2.5 && s.labels.iter().any(|l| l.text == "p = 5/2") && told(&s).contains("r = 0.5 なら"), "{x} {}", told(&s));
    let ok = scene(&[open, "{Open} ((0,1))"], "", "");
    assert!(of_role(&ok, Role::Warn).is_empty(), "{}", told(&ok));
    // ℤ は密でない: 1/2 から 1/2 より近い整数は無い
    let s = scene(&["{Dense} (S):⇔@forall(a) @forall(r∈(0,∞)) @exists(s∈S) abs(s-a)<r", "{Dense} (ℤ)"], "", "");
    assert!(s.labels.iter().any(|l| l.text == "a = 1/2") && s.fills.iter().any(|l| l.name == "a から 0.5 より近い所"), "{:?}", s.labels);
    // (0,1) ∪ (2,3) は凸でない: 1/2 と 5/2 の真ん中
    let s = scene(&["@forall(a∈(0,1)∪(2,3)) @forall(b∈(0,1)∪(2,3)) @forall(t,0,1) (1-t)a+t b∈(0,1)∪(2,3)"], "", "");
    assert_eq!(points(of_role(&s, Role::Warn)[0]), [[1.5, 0.0, 0.0]]);
    assert!(told(&s).contains("1.5 は S に入りません"), "{}", told(&s));
    // 保存した行の文（集合の印つき）でも同じ
    let s = scene(&["@forall(x∈⦃x∣x∈([0,1])⦄) x∈⦃x∣x∈([0,1))⦄"], "", "");
    assert_eq!(points(of_role(&s, Role::Warn)[0]), [[1.0, 0.0, 0.0]], "{}", told(&s));
}

/// 内包の左に書いた不等式の範囲（画面は `(δ>0)∧(…)` にして送る）
#[test]
fn the_largest_delta_as_a_supremum() {
    for (set, want) in [
        ("⦃{delta}∣({delta} >0)∧(@forall(x) 0< abs(x-2)< {delta} ⇒ abs(x^(2)-4)<((1)/(2)))⦄", "0.12132"),
        ("⦃d∣(0<d<=1)∧(@forall(x) abs(x-1)<d⇒ abs(2x-2)<3)⦄", "sup S = 1"),
        ("⦃n∣(n∈ℤ)∧(n>=3)∧(n^(2)<50)⦄", "sup S = 7"),
    ] {
        let k = read(&[&format!("@supof({set})")], "", "").kind;
        assert!(k.contains(want), "{set}: {k}");
    }
}
