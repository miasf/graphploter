//! 確率積分（文書 41 の CG5）のテスト。中身は `core/src/views/stochastic.rs`
//!
//! 等式は、真の行と、符号・係数・向きを 1 つ変えた偽の行を対にする。平均・分散の値は手計算（等長性と、正規分布の平均）
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Act, Part, Target};
use view::{points, Sheet};

/// 1 行だけの図（前に置く行は `;;` で区切り、`$T=2` はスライダー）
fn sheet(text: &str) -> (Sheet, usize) {
    let rows: Vec<&str> = text.split(";;").map(str::trim).collect();
    let plain: Vec<&str> = rows.iter().copied().filter(|r| !r.starts_with('$')).collect();
    let s = rows.iter().filter_map(|r| r.strip_prefix('$')?.split_once('=')).fold(Sheet::new(&plain), |s, (n, v)| s.param(n, v.parse().unwrap()));
    (s, plain.len() - 1)
}

fn kind(text: &str) -> String {
    let (s, k) = sheet(text);
    s.kind(k)
}

fn error(text: &str) -> String {
    let (s, k) = sheet(text);
    s.error(k)
}

fn pairs(rows: &[(&str, &str)]) {
    for (yes, no) in rows {
        let k = kind(yes);
        assert!(k.starts_with("成り立つ（真）"), "真のはず: {yes}\n  {k}");
        let k = kind(no);
        assert!(k.starts_with("成り立たない（偽）"), "偽のはず: {no}\n  {k}");
    }
}

/// 「値 …」「… の値 …」の数
fn number(text: &str) -> f64 {
    let k = kind(text);
    let rest = k.rsplit_once("値 ").unwrap_or_else(|| panic!("値が無い: {text}\n  {k}")).1.replace('−', "-");
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit() || matches!(c, '.' | '-')).collect();
    digits.parse().unwrap_or_else(|_| panic!("数でない: {text}\n  {k}"))
}

/// 伊藤の公式で決まる等式
#[test]
fn identities_along_every_path() {
    pairs(&[
        // 時刻の無い W は、宣言が無ければブラウン運動
        ("@int(W,0,T)(2W) = {W_T} ^(2)-T", "@int(W,0,T)(2W) = {W_T} ^(2)"),
        ("@int(W,0,T)(2W∘) = {W_T} ^(2)", "@int(W,0,T)(2W∘) = {W_T} ^(2)-T"),
        ("@ito(t,W,0,T)(2W_(t))=W_(T)^(2)-T", "@ito(t,W,0,T)(2W_(t))=W_(T)^(2)+T"),
        ("@ito(t,W,0,T)(3W_(t)^(2))=W_(T)^(3)-3@int(t,0,T)(W_(t))", "@ito(t,W,0,T)(3W_(t)^(2))=W_(T)^(3)-2@int(t,0,T)(W_(t))"),
        // 部分積分 ∫t dW = T W_T − ∫W dt
        ("@ito(t,W,0,T)(t)=T W_(T)-@int(t,0,T)(W_(t))", "@ito(t,W,0,T)(t)=T W_(T)+@int(t,0,T)(W_(t))"),
        ("@ito(t,W,0,T)(e^(W_(t)))=e^(W_(T))-1-(1/2)@int(t,0,T)(e^(W_(t)))", "@ito(t,W,0,T)(e^(W_(t)))=e^(W_(T))-1"),
        ("@strat(t,W,0,T)(e^(W_(t)))=e^(W_(T))-1", "@strat(t,W,0,T)(e^(W_(t)))=e^(W_(T))"),
        ("@ito(t,W,0,T)(cos(W_(t)))=sin(W_(T))+(1/2)@int(t,0,T)(sin(W_(t)))", "@ito(t,W,0,T)(cos(W_(t)))=sin(W_(T))-(1/2)@int(t,0,T)(sin(W_(t)))"),
        // 指数マルチンゲール
        ("@ito(t,W,0,T)(e^(W_(t)-t/2))=e^(W_(T)-T/2)-1", "@ito(t,W,0,T)(e^(W_(t)-t))=e^(W_(T)-T)-1"),
        // 換え方 ∫f∘dW = ∫f dW + ½∫f′dt
        ("@strat(t,W,0,T)(W_(t)^(2))=@ito(t,W,0,T)(W_(t)^(2))+@int(t,0,T)(W_(t))", "@strat(t,W,0,T)(W_(t)^(2))=@ito(t,W,0,T)(W_(t)^(2))+2@int(t,0,T)(W_(t))"),
        ("@strat(t,W,0,T)(t)=@ito(t,W,0,T)(t)", "@strat(t,W,0,T)(W_(t))=@ito(t,W,0,T)(W_(t))"),
        // 端が 2 つ・区間の足し算
        ("@ito(t,W,1,3)(2W_(t))=W_3^(2)-W_1^(2)-2", "@ito(t,W,1,3)(2W_(t))=W_3^(2)-W_1^(2)-3"),
        ("@ito(t,W,0,1)(sin(W_(t)))+@ito(t,W,1,2)(sin(W_(t)))=@ito(t,W,0,2)(sin(W_(t)))", "@ito(t,W,0,1)(sin(W_(t)))+@ito(t,W,1,2)(sin(W_(t)))=@ito(t,W,0,3)(sin(W_(t)))"),
        // 時刻 t までの積分
        ("@ito(s,W,0,t)(W_(s))=(W_(t)^(2)-t)/2", "@ito(s,W,0,t)(W_(s))=(W_(t)^(2)-t)/3"),
        // 積（1 次式でない）
        ("(@ito(t,W,0,T)(2W_(t)))^(2)=(W_(T)^(2)-T)^(2)", "(@ito(t,W,0,T)(2W_(t)))^(2)=W_(T)^(4)-T^(2)"),
        // 入れ子: ∫∫dW dW dW = (W³ − 3TW)/6
        ("@ito(t,W,0,T)(@ito(s,W,0,t)(W_(s)))=W_(T)^(3)/6-T W_(T)/2", "@ito(t,W,0,T)(@ito(s,W,0,t)(W_(s)))=W_(T)^(3)/6"),
        // 別の名前
        ("B_(t)∼{Brown};;@int(B,0,T)(B)=(B_(T)^(2)-T)/2", "B_(t)∼{Brown};;@int(B,0,T)(B)=B_(T)^(2)/2"),
        ("f(x)=x^(2);;@ito(t,W,0,T)(f(W_(t)))=W_(T)^(3)/3-@int(t,0,T)(W_(t))", "f(x)=x^(2);;@ito(t,W,0,T)(f(W_(t)))=W_(T)^(3)/3"),
    ]);
}

/// 原始関数の書けない中身も、係数を比べて決める
#[test]
fn integrands_without_a_closed_primitive() {
    pairs(&[
        ("@ito(t,W,0,T)(1/(1+W_(t)^(2)))=arctan(W_(T))+@int(t,0,T)(W_(t)/(1+W_(t)^(2))^(2))", "@ito(t,W,0,T)(1/(1+W_(t)^(2)))=arctan(W_(T))-@int(t,0,T)(W_(t)/(1+W_(t)^(2))^(2))"),
        ("@strat(t,W,0,T)(1/(1+W_(t)^(2)))=arctan(W_(T))", "@ito(t,W,0,T)(1/(1+W_(t)^(2)))=arctan(W_(T))"),
    ]);
}

/// スライダーの値だけで成り立つ等式は、そう言う
#[test]
fn sliders_are_kept_as_letters() {
    let always = kind("$T=2;;@ito(t,W,0,T)(2W_(t))=W_(T)^(2)-T");
    assert!(always.contains("真") && !always.contains("今の値"), "{always}");
    let now = kind("$T=2;;@ito(t,W,0,T)(2W_(t))=W_(T)^(2)-2");
    assert!(now.contains("真") && now.contains("今の値"), "{now}");
    assert!(kind("$T=2;;@ito(t,W,0,T)(2W_(t))=W_(T)^(2)-3").contains("偽"));
    assert!(kind("$a=2;;@ito(t,W,0,T)(a W_(t))=W_(T)^(2)-T").contains("今の値"));
    assert!(kind("$a=3;;@ito(t,W,0,T)(a W_(t))=W_(T)^(2)-T").contains("偽"));
}

/// $d(\dots)$ の行と、掛け算の表
#[test]
fn differentials() {
    pairs(&[
        ("d(W_(t)^(3))=3W_(t)^(2) dW_(t)+3W_(t) dt", "d(W_(t)^(3))=3W_(t)^(2) dW_(t)"),
        ("d(W_(t)^(3))=3W_(t)^(2)∘dW_(t)", "d(W_(t)^(3))=2W_(t)^(2)∘dW_(t)"),
        ("d(t W_(t))=t dW_(t)+W_(t) dt", "d(t W_(t))=t dW_(t)-W_(t) dt"),
        ("d(e^(W_(t)-t/2))=e^(W_(t)-t/2) dW_(t)", "d(e^(W_(t)))=e^(W_(t)) dW_(t)"),
        ("dW_(t) dW_(t)=dt", "dW_(t) dW_(t)=2dt"),
        ("dW dW=dt", "dW dW=0"),
        ("(dW_(t))^(2)=dt", "(dW_(t))^(3)=dt"),
        ("dW_(t)^(2)=dt", "dW_(t)^(2)=0"),
        ("dW_(t) dt=0", "dW_(t) dt=dt"),
        ("W_(t),B_(t)∼{Brown};;dW_(t) dB_(t)=0", "W_(t),B_(t)∼{Brown};;dW_(t) dB_(t)=dt"),
        ("W_(t),B_(t)∼{Brown};;d(W_(t)B_(t))=W_(t) dB_(t)+B_(t) dW_(t)", "W_(t),B_(t)∼{Brown};;d(W_(t)B_(t))=W_(t) dB_(t)-B_(t) dW_(t)"),
        // 方程式で決めた過程: dX = X dW なら d(X²) = 2X²dW + X²dt
        ("$X0=1;;dX_(t)=X_(t) dW_(t);;d(X_(t)^(2))=2X_(t)^(2) dW_(t)+X_(t)^(2) dt", "$X0=1;;dX_(t)=X_(t) dW_(t);;d(X_(t)^(2))=2X_(t)^(2) dW_(t)"),
        ("$X0=1;;dX_(t)=X_(t) dW_(t);;d(X_(t)^(2))=2X_(t) dX_(t)+dX_(t) dX_(t)", "$X0=1;;dX_(t)=X_(t) dW_(t);;d(X_(t)^(2))=2X_(t) dX_(t)"),
    ]);
    // 自分で決めた関数。決めていない f は、掛け算と読まない
    assert!(kind("W_(t)∼{Brown};;f(x)=x^(2);;df(W_(t))=2W_(t) dW_(t)+dt").contains("真"));
    let (s, k) = sheet("W_(t)∼{Brown};;df(W_(t))=dt");
    assert!(!format!("{:?}", s.read(k).map(|l| l.kind)).contains("係数"));
    assert!(kind("d(W_(t)^(2))").contains("2W_t dW_t + dt"), "{}", kind("d(W_(t)^(2))"));
}

/// 平均と分散の等式（等長性）
#[test]
fn means_and_the_isometry() {
    pairs(&[
        ("E[@ito(t,W,0,T)(W_(t))]=0", "E[@ito(t,W,0,T)(W_(t))]=T/2"),
        ("E[@strat(t,W,0,T)(W_(t))]=T/2", "E[@strat(t,W,0,T)(W_(t))]=0"),
        ("E[(@ito(t,W,0,1)(t))^(2)]=((1)/(3))", "E[(@ito(t,W,0,1)(t))^(2)]=((1)/(2))"),
        ("E[(@ito(t,W,0,T)(W_(t)))^(2)]=T^(2)/2", "E[(@ito(t,W,0,T)(W_(t)))^(2)]=T^(2)"),
        ("E[(@ito(t,W,0,T)(W_(t)))^(2)]=@int(t,0,T)(t)", "E[(@ito(t,W,0,T)(W_(t)))^(2)]=@int(t,0,T)(t^(2))"),
        // V∫W²dW = ∫3t²dt = T³
        ("V[@ito(t,W,0,T)(W_(t)^(2))]=T^(3)", "V[@ito(t,W,0,T)(W_(t)^(2))]=3T^(3)"),
        // V∫e^W dW = ∫e^{2t}dt
        ("V[@ito(t,W,0,T)(e^(W_(t)))]=(e^(2T)-1)/2", "V[@ito(t,W,0,T)(e^(W_(t)))]=(e^(T)-1)/2"),
        ("E[W_(T)^(4)]=3T^(2)", "E[W_(T)^(4)]=2T^(2)"),
        // E[W_T ∫t dW] = T²/2、Cov(∫t dW, ∫t²dW) = 1/4
        ("E[W_(T)@ito(t,W,0,T)(t)]=T^(2)/2", "E[W_(T)@ito(t,W,0,T)(t)]=T^(2)/3"),
        ("{Cov}(@ito(t,W,0,1)(t),@ito(t,W,0,1)(t^(2)))=1/4", "{Cov}(@ito(t,W,0,1)(t),@ito(t,W,0,1)(t^(2)))=1/5"),
        // E[∫W dt ∫W dt] = T³/3
        ("E[(@int(t,0,T)(W_(t)))^(2)]=T^(3)/3", "E[(@int(t,0,T)(W_(t)))^(2)]=T^(3)/2"),
        ("E[W_1 W_3]=1", "E[W_1 W_3]=3"),
    ].map(|(a, b)| if a.contains("{Cov}") || a.contains("@ito") || a.contains("@strat") { (a, b) } else { (Box::leak(format!("W_(t)∼{{Brown}};;{a}").into_boxed_str()) as &str, Box::leak(format!("W_(t)∼{{Brown}};;{b}").into_boxed_str()) as &str) }));
}

/// 平均・分散の値。`正確` か、数値の積分か
#[test]
fn values_of_means() {
    for (row, want, exact) in [
        ("E[@ito(t,W,0,1)(W_(t))]", 0.0, true),
        ("V[@ito(t,W,0,1)(W_(t))]", 0.5, true),
        ("{Var} (@ito(t,W,0,2)(3W_(t)))", 18.0, true),
        ("E[(@ito(t,W,1,2)(W_(t)))^(2)]", 1.5, true),
        // 4 次の平均: E[((W² − 1)/2)⁴] = (105 − 60 + 18 − 4 + 1)/16
        ("E[(@ito(t,W,0,1)(W_(t)))^(4)]", 60.0 / 16.0, true),
        // t^{−1/4}: ∫t^{−1/2}dt = 2
        ("V[@ito(t,W,0,1)(t^(-1/4))]", 2.0, true),
        // ∫₀¹e^{−2t²}dt = √(π/8) erf(√2)
        ("V[@ito(t,W,0,1)(e^(-t^(2)))]", 0.598_144_003, true),
        ("V[@ito(t,W,0,1)(cos(W_(t)))]", 0.5 + (1.0 - (-2f64).exp()) / 4.0, true),
        ("E[@ito(t,W,0,1)(1/(1+W_(t)^(2)))]", 0.0, true),
        // ∫₀¹e^{W²/8}dW: 2 乗の平均 (1 − t/2)^{−1/2} の積分 = 4(1 − √½)
        ("V[@ito(t,W,0,1)(e^(W_(t)^(2)/8))]", 4.0 * (1.0 - 0.5f64.sqrt()), false),
        ("$a=2;;V[@ito(t,W,0,1)(a t)]", 4.0 / 3.0, true),
        ("I=@ito(t,W,0,1)(W_(t));;V[2I+1]", 2.0, true),
    ] {
        let v = number(row);
        assert!((v - want).abs() < 2e-5 * want.abs().max(1.0), "{row}: {v} と {want}");
        let k = kind(row);
        assert_eq!(k.contains("正確"), exact, "{row}: {k}");
    }
}

/// 2 乗が積分できない・示せないものは断る
#[test]
fn means_that_do_not_exist() {
    for row in ["E[@ito(t,W,0,1)(e^(W_(t)^(2)))]", "E[@ito(t,W,0,1)(1/t)]", "V[@ito(t,W,0,1)(t^(-1/2))]", "E[@ito(t,W,0,1)(1/W_(t))]"] {
        let e = error(row);
        assert!(e.contains("2 乗の平均"), "{row}: {e}");
    }
    // e^{W²/8} は 0〜1 では有限、0〜3 では無限
    assert!(error("E[@ito(t,W,0,3)(e^(W_(t)^(2)/8))]").contains("∞"));
}

/// 1 本の道の値は、同じ道の端の値の式と合う
#[test]
fn one_path_agrees_with_its_ends() {
    let v = |r: &str| {
        let (s, k) = sheet(&format!("W_(t)∼{{Brown}};;{r}"));
        s.set("sample", 3).graph(k, &[0.0])[0]
    };
    let (w1, w2) = (v("y=W_1"), v("y=W_2"));
    assert!((v("y=@ito(t,W,0,1)(2W_(t))") - (w1 * w1 - 1.0)).abs() < 1e-5);
    assert!((v("y=@strat(t,W,0,1)(2W_(t))") - w1 * w1).abs() < 1e-5);
    assert!((v("y=@ito(t,W,1,2)(2W_(t))") - (w2 * w2 - w1 * w1 - 1.0)).abs() < 1e-5);
    // 刻み 1/128 の誤差
    assert!((v("y=@strat(t,W,0,1)(cos(W_(t)))") - w1.sin()).abs() < 2e-3);
    assert!((v("y=@ito(t,W,0,1)(t)") - (w1 - v("y=@int(t,0,1)(W_(t))"))).abs() < 1e-5);
    // 端で変わる曲線 y = ∫₀ˣ
    let (s, k) = sheet("W_(t)∼{Brown};;y=@ito(t,W,0,x)(2W_(t))");
    let ys = s.set("sample", 3).graph(k, &[1.0, 2.0]);
    assert!((ys[0] - (w1 * w1 - 1.0)).abs() < 1e-5 && (ys[1] - (w2 * w2 - 2.0)).abs() < 1e-5);
}

/// 値の行: 標本の番号を言い、番号で値が変わる
#[test]
fn the_value_row_names_its_path() {
    let (s, k) = sheet("W_(t)∼{Brown};;@ito(t,W,0,1)(2W_(t))");
    let (a, b) = (s.kind(k), s.clone().set("sample", 2).kind(k));
    assert!(a.contains("伊藤積分の値") && a.contains("標本 1 本目") && b.contains("標本 2 本目") && a != b, "{a} {b}");
    let scene = s.scene(k);
    let notes = scene.notes.join("\n");
    assert!(notes.contains("W_1²−1") && notes.contains("平均 0、分散 2"), "{notes}");
    assert!(notes.contains("ストラトノビッチ"), "{notes}");
    // 中身が時刻だけなら正規分布。分散 ∫₀²t²dt = 8/3
    let t = sheet("@ito(t,W,0,2)(t)").0.scene(0).notes.join("\n");
    assert!(t.contains("正規分布") && t.contains("8/3"), "{t}");
    // 種を替えると別の道
    assert_ne!(s.clone().set("@W seed", 5).kind(k), a);
}

/// 図: 左の端の柱と平均の柱。▶ で間を半分ずつにすると、和の差が T に近づく
#[test]
fn bars_get_finer() {
    let (s, k) = sheet("W_(t)∼{Brown};;@ito(t,W,0,2)(2W_(t))");
    let scene = s.scene(k);
    let f = scene.frames.as_ref().expect("▶ が無い");
    assert_eq!(&f.times[..4], &[1.0, 2.0, 4.0, 8.0]);
    let gaps = &scene.graphs[0].series[2].ys;
    // 差は 2 次変分 Σ(ΔW)²。平均 T = 2、標準偏差 T√(2/n)
    let n = f.times[f.times.len() - 1];
    assert!(n >= 128.0 && (gaps[gaps.len() - 1] - 2.0).abs() < 4.0 * 2.0 * (2.0 / n).sqrt(), "{gaps:?}");
    // コマごとに、柱 n 本（三角形 2 つずつ）を見せる
    let t = f.tracks.iter().find(|t| matches!(t.target, Target::Fills(_))).unwrap();
    assert_eq!(t.part, Part::Shown);
    t.data.chunks(2).zip(&f.times).for_each(|(r, n)| assert_eq!(r[1], 6.0 * n));
    assert_eq!(points(&scene.fills[0]).len() as f64, 6.0 * f.times.iter().sum::<f64>());
    // 点は、間が 32 個までの段だけ
    let t = f.tracks.iter().find(|t| matches!(t.target, Target::Points(_))).unwrap();
    t.data.chunks(2).zip(&f.times).for_each(|(r, n)| assert_eq!(r[1], if *n <= 32.0 { *n } else { 0.0 }));
}

/// 2 次変分
#[test]
fn quadratic_variation() {
    let brown = |r: &str| format!("W_(t),B_(t)∼{{Brown}};;{r}");
    for (yes, no) in [("@class(W,T) =T", "@class(W,T) =2T"), ("{gen_T}(W) =T", "{gen_T}(W) =0"), ("@class(W,W,T)=T", "@class(W,B,T)=T"), ("@class(W,B,T)=0", "@class(W,3)=2"), ("{repr} (W,1) =1", "{repr} (W,1) =2")] {
        pairs(&[(&brown(yes), &brown(no))]);
    }
    // dX = 3 dt + 2 dW なら [X]_T = 4T
    pairs(&[("$X0=0;;dX_(t)=3dt+2dW_(t);;@class(X,T)=4T", "$X0=0;;dX_(t)=3dt+2dW_(t);;@class(X,T)=2T")]);
}

/// 定義の行（分割の和の極限）と、短い書き方が同じ答え
#[test]
fn limits_of_sums() {
    let sum = |t: &str| format!("W_(t)∼{{Brown}};;@lim(n,∞) @sum(i,0,n-1) {t}");
    let step = "(W_((i+1)T/n)-W_(iT/n))";
    let named = "(W_(t_(i+1))-W_(t_(i)))";
    for (yes, no) in [
        (sum(&format!("W_(iT/n){step}=@ito(t,W,0,T)(W_(t))")), sum(&format!("W_(iT/n){step}=@strat(t,W,0,T)(W_(t))"))),
        (sum(&format!("((W_(iT/n)+W_((i+1)T/n))/2){step}=@strat(t,W,0,T)(W_(t))")), sum(&format!("((W_(iT/n)+W_((i+1)T/n))/2){step}=@ito(t,W,0,T)(W_(t))"))),
        // 間の真ん中の値も、ストラトノビッチ
        (sum(&format!("W_((i+1/2)T/n){step}=@strat(t,W,0,T)(W_(t))")), sum(&format!("W_((i+1/2)T/n){step}=@ito(t,W,0,T)(W_(t))"))),
        // 右の端: ∫W dW + T
        (sum(&format!("W_((i+1)T/n){step}=@ito(t,W,0,T)(W_(t))+T")), sum(&format!("W_((i+1)T/n){step}=@ito(t,W,0,T)(W_(t))"))),
        (sum(&format!("{step}^(2)=T")), sum(&format!("{step}^(2)=0"))),
        (sum(&format!("{step}^(3)=0")), sum(&format!("{step}^(3)=T"))),
        (sum(&format!("(iT/n){step}=@ito(t,W,0,T)(t)")), sum(&format!("(iT/n){step}=@ito(t,W,0,T)(2t)"))),
        (sum(&format!("e^(W_(t_(i))){named}=@ito(t,W,0,T)(e^(W_(t)))")), sum(&format!("e^(W_(t_(i))){named}=@strat(t,W,0,T)(e^(W_(t)))"))),
        (sum(&format!("W_(t_(i))(t_(i+1)-t_(i))=@int(t,0,T)(W_(t))")), sum(&format!("W_(t_(i))(t_(i+1)-t_(i))=2@int(t,0,T)(W_(t))"))),
    ] {
        pairs(&[(&yes, &no)]);
    }
    for (row, why) in [(sum("W_(iT/n)"), "収束しません"), (sum(&format!("abs{step}")), "なめらかでない"), (sum("W_(iT/n)(W_((i+2)T/n)-W_(iT/n))"), "またがって")] {
        let e = error(&row);
        assert!(e.contains(why), "{row}: {e}");
    }
}

/// $W$ をほかの行で決めていれば、そちら
#[test]
fn own_names_win() {
    let plain = |t: &str| {
        let (s, k) = sheet(t);
        s.read(k).map(|l| l.kind)
    };
    // スライダー・関数の W は、確率積分にしない
    for t in ["$W=3;;@int(W,0,1)(2W)", "W(x)=x^(2);;@int(W,0,1)(2W)"] {
        assert!(!format!("{:?}", plain(t)).contains("伊藤"), "{t}: {:?}", plain(t));
    }
    // 方程式に dW_t があっても、W のスライダー・行があれば、∫2W dW はふつうの積分
    for t in ["$W=3;;$X0=1;;dX_(t)=X_(t) dW_(t);;y=@int(W,0,1)(2W)", "$X0=1;;dX_(t)=X_(t) dW_(t);;W=3;;y=@int(W,0,1)(2W)"] {
        let (s, k) = sheet(t);
        assert!((s.graph(k, &[0.0])[0] - 1.0).abs() < 1e-9, "{t}");
    }
    // ほかの文字の積分・合成 ∘ は、今までどおり
    assert!((sheet("y=@int(x,0,1)(2x)").0.graph(0, &[0.0])[0] - 1.0).abs() < 1e-9);
    let (s, k) = sheet("f(x)=x+1;;g(x)=2x;;y=(f∘g)(x)");
    assert_eq!(s.graph(k, &[3.0])[0], 7.0);
    // 決まっていない過程は、行の足し方を言う
    assert!(error("@ito(t,Z,0,1)(t)").contains("Z_t ∼ Brown"));
    // 決めていない T は、スライダーの文字として知らせる
    assert!(error("@ito(t,W,0,T)(W_(t))").contains("'T'"));
    // 先の時刻の値は、伊藤の積分にならない
    assert!(error("@ito(t,W,0,1)(W_1)").contains("先の時刻"));
    assert!(error("@ito(t,W,2,1)(t)").contains("下の端以上"));
}

/// 宣言の行と、方程式の過程での積分
#[test]
fn declared_and_solved_processes() {
    let s = Sheet::new(&["W_(t)∼{Brown}", "W_(t)^(2)-t"]);
    let scene = s.scene(0);
    assert!(scene.kind.contains("ブラウン運動") && scene.actions.iter().any(|a| matches!(&a.what, Act::Set(k, _) if k == "seed")));
    assert!(s.kind(1).contains("道"));
    // dX = X dW なら ∫₀¹X dW = X_1 − 1、∫₀¹dX も
    let x = |r: &str| {
        let (s, k) = sheet(&format!("$X0=1;;dX_(t)=X_(t) dW_(t);;{r}"));
        // 刻み 1/4096（ミルシテインの誤差は、刻みに比例）
        s.set("@X fine", 12).graph(k, &[0.0])[0]
    };
    let end = x("y=X_1");
    assert!((x("y=@ito(t,W,0,1)(X_(t))") - (end - 1.0)).abs() < 1e-3);
    assert!((x("y=@ito(t,X,0,1)(1)") - (end - 1.0)).abs() < 1e-5);
    // ∫X∘dX = (X_1² − 1)/2
    assert!((x("y=@strat(t,X,0,1)(X_(t))") - 0.5 * (end * end - 1.0)).abs() < 1e-3);
}

// ---------------------------------------------------------------- 方程式の過程・2 つのブラウン運動・分布（文書 41 の CG9）

/// 方程式で決めた過程の等式。偽は、係数か初めの値を 1 つ変えたもの
#[test]
fn equalities_with_a_process_given_by_an_equation() {
    let growing = "$X0=1;;dX_(t)=X_(t) dW_(t);;";
    let pulled = "$X0=1;;dX_(t)=-X_(t) dt+2dW_(t);;";
    let both: Vec<(String, String)> = [
        (growing, "@ito(t,W,0,T)(X_(t))=X_(T)-1", "@ito(t,W,0,T)(X_(t))=X_(T)"),
        (growing, "@ito(t,W,0,1)(X_(t))=X_1-1", "@ito(t,W,0,1)(X_(t))=2X_1-2"),
        // 解の式: 右辺が同じ方程式を満たすか
        (growing, "X_(T)=e^(W_(T)-T/2)", "X_(T)=e^(W_(T))"),
        (growing, "X_(t)=e^(W_(t)-t/2)", "X_(t)=2e^(W_(t)-t/2)"),
        (pulled, "X_(T)=1-@int(t,0,T)(X_(t))+2W_(T)", "X_(T)=1+2W_(T)"),
        // 伊藤: d(X²) = 2X dX + 4dt
        (pulled, "@ito(t,X,0,T)(X_(t))=(X_(T)^(2)-1-4T)/2", "@ito(t,X,0,T)(X_(t))=(X_(T)^(2)-1)/2"),
        ("$X0=2;;$m=0.3;;$s=0.5;;dX_(t)=m X_(t) dt+s X_(t) dW_(t);;", "X_(T)=X_0 e^((m-s^(2)/2)T+s W_(T))", "X_(T)=X_0 e^(m T+s W_(T))"),
    ]
    .iter()
    .map(|(d, a, b)| (format!("{d}{a}"), format!("{d}{b}")))
    .collect();
    pairs(&both.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect::<Vec<_>>());
}

/// 独立な 2 つと、相関のある 2 つ。短い宣言 `Brown(r)` と、$B=\rho W+\sqrt{1-\rho^2}Z$ を自分で書いた行が同じ答え
#[test]
fn two_brownian_motions() {
    pairs(&[
        ("W_(t),B_(t)∼{Brown};;@ito(t,W,0,T)(B_(t))+@ito(t,B,0,T)(W_(t))=W_(T)B_(T)", "W_(t),B_(t)∼{Brown};;@ito(t,W,0,T)(B_(t))+@ito(t,B,0,T)(W_(t))=W_(T)B_(T)-T"),
        ("W_(t),B_(t)∼{Brown};;@ito(t,W,0,1)(B_(t))+@ito(t,B,0,1)(W_(t))=W_1B_1", "W_(t),B_(t)∼{Brown};;@ito(t,W,0,1)(B_(t))=@ito(t,B,0,1)(W_(t))"),
    ]);
    let short = "$r=0.5;;(W_(t),B_(t))∼{Brown}(r);;";
    // `\\mathrm{Brown}` と打った行
    let plain = "$r=0.5;;(W_(t),B_(t))∼ Brown (r);;";
    let long = "$r=0.5;;W_(t),Z_(t)∼{Brown};;dB_(t)=r dW_(t)+sqrt(1-r^(2)) dZ_(t),B_0=0;;";
    for d in [short, plain, long] {
        for (a, b) in [
            ("@ito(t,W,0,T)(B_(t))+@ito(t,B,0,T)(W_(t))=W_(T)B_(T)-r T", "@ito(t,W,0,T)(B_(t))+@ito(t,B,0,T)(W_(t))=W_(T)B_(T)"),
            ("d(W_(t)B_(t))=W_(t) dB_(t)+B_(t) dW_(t)+r dt", "d(W_(t)B_(t))=W_(t) dB_(t)+B_(t) dW_(t)"),
            ("dW_(t) dB_(t)=r dt", "dW_(t) dB_(t)=0"),
            ("dB_(t) dB_(t)=dt", "dB_(t) dB_(t)=r dt"),
        ] {
            pairs(&[(&format!("{d}{a}"), &format!("{d}{b}"))]);
        }
        assert_eq!(number(&format!("{d}E[W_2 B_2]").replace("$r=0.5", "$r=0.25")), 0.5);
        assert_eq!(number(&format!("{d}V[B_3]")), 3.0);
    }
}

/// 確率積分の分布。平均・分散・正規分布でないことのどれかが違えば偽
#[test]
fn the_law_of_an_integral() {
    pairs(&[
        ("@ito(t,W,0,∞)(e^(-t))∼N(0,1/2)", "@ito(t,W,0,∞)(e^(-t))∼N(0,1)"),
        ("@ito(t,W,0,∞)(e^(-t))∼N(0,((1)/(2)))", "@ito(t,W,0,∞)(e^(-t))∼N(1,((1)/(2)))"),
        ("@ito(t,W,0,T)(t)∼N(0,T^(3)/3)", "@ito(t,W,0,T)(t)∼N(0,T^(2)/2)"),
        ("2@ito(t,W,0,1)(t)+1∼N(1,4/3)", "2@ito(t,W,0,1)(t)+1∼N(1,2/3)"),
        ("$a=2;;@ito(t,W,0,∞)(e^(-a t))∼N(0,1/(2a))", "$a=2;;@ito(t,W,0,∞)(e^(-a t))∼N(0,1/a)"),
        // ∫₀¹W dW: 分散は 1/2 でも、正規分布でない（E = 15/4 ≠ 3/4）
        ("V[@ito(t,W,0,1)(W_(t))]=1/2", "@ito(t,W,0,1)(W_(t))∼N(0,1/2)"),
        ("V[@ito(t,W,0,∞)(e^(-t))]=1/2", "V[@ito(t,W,0,∞)(e^(-t))]=1"),
    ]);
    assert!(kind("@ito(t,W,0,∞)(e^(-t))").starts_with("正規分布 N(0, 1/2)"));
    assert!(kind("@ito(t,W,0,∞)(e^(-t)W_(t))").contains("分散 1/4"));
    // 2 乗が積分できない
    for row in ["@ito(t,W,0,∞)(1)", "@ito(t,W,0,∞)(W_(t))"] {
        assert!(error(row).contains("∞"), "{}", error(row));
    }
    // 絵は、密度の曲線
    let (s, k) = sheet("@ito(t,W,0,∞)(e^(-t))");
    assert!(!s.scene(k).lines.is_empty());
}
