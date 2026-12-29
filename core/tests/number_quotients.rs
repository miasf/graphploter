//! 数の集合の商の、式の一覧を見て読む行（`views/quotient/sheet.rs`。担当 nq1）: 商の間の写像・位数・番号で並べた類の集合・$\mathbb C$ の商・射影直線・
//! 組から作る数・数で生成する群。答えは手計算。真と偽を対で。式は画面から届く文（`web/src/lib/numberQuotients.test.ts` と同じ形）

#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use graph_core::scene::Scene;
use sets::Sets;

fn list(rows: &[&str]) -> Sets {
    rows.iter().fold(Sets::new(), |s, r| s.def(r))
}

#[track_caller]
fn read(s: &Sets, row: &str) -> String {
    s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"))
}

#[track_caller]
fn truths(s: &Sets, rows: &[(&str, bool)]) {
    for (row, v) in rows {
        let got = read(s, row);
        let (yes, no) = (got.contains("（真）"), got.contains("（偽）"));
        assert!(yes != no && yes == *v, "{row}: {got}");
    }
}

#[track_caller]
fn says(s: &Sets, row: &str, words: &[&str]) {
    // 種類の文と、式の下の注
    let mut got = read(s, row);
    if let Ok(Plot::Scene(p)) = s.plot(row) {
        got.push_str(&p.notes.join(" / "));
    }
    for w in words {
        assert!(got.contains(w), "{row}: {got} に「{w}」が無い");
    }
}

#[track_caller]
fn refuses(s: &Sets, row: &str, word: &str) {
    let e = s.error(row);
    assert!(e.contains(word), "{row}: {e}");
}

#[track_caller]
fn scene(s: &Sets, row: &str) -> Scene {
    match s.plot(row) {
        Ok(Plot::Scene(p)) => *p,
        other => panic!("{row}: 絵が無い {:?}", other.err()),
    }
}

// ---------------------------------------------------------------------------
// 商の間の写像
// ---------------------------------------------------------------------------

/// 代表の取り方によらないか
#[test]
fn maps_are_well_defined_or_not() {
    truths(&Sets::new(), &[
        ("@quotmap(f;ℤ/7ℤ;ℤ/7ℤ;[a];[5a])", true),
        ("@quotmap(f;ℝ/ℤ;ℝ/ℤ;[a];[5a])", true),
        ("@quotmap(f;ℝ/ℤ;ℝ/ℤ;[x];[((x)/(2))])", false),
        // 6 は 4 の倍数でない・6 は 3 の倍数
        ("@quotmap(f;ℤ/6ℤ;ℤ/4ℤ;[a];[a])", false),
        ("@quotmap(f;ℤ/6ℤ;ℤ/3ℤ;[a];[a])", true),
        ("@quotmap(g;ℤ/12ℤ;ℤ/8ℤ;[n];[6n])", true),
        ("@quotmap(g;ℤ/12ℤ;ℤ/8ℤ;[n];[3n])", false),
        // (x+4)² − x² = 8(x+2)
        ("@quotmap(f;ℤ/4ℤ;ℤ/8ℤ;[x];[x^(2)])", true),
        ("@quotmap(f;ℤ/4ℤ;ℤ/16ℤ;[x];[x^(2)])", false),
        // x(x+1)/2: x を 6 進めると 6x + 21 だけ増える
        ("@quotmap(f;ℤ/6ℤ;ℤ/6ℤ;[x];[((x(x+1))/(2))])", false),
        ("@quotmap(f;ℤ/6ℤ;ℤ/3ℤ;[x];[((x(x+1))/(2))])", true),
        ("@quotmap(F;ℝ^(2)/ℤ^(2);ℝ;[x,y];sin 2 pi x+ cos 2 pi y)", true),
        ("@quotmap(F;ℝ^(2)/ℤ^(2);ℝ;[x,y];x)", false),
        ("@quotmap(F;ℝ/ℤ;ℂ;[x];e^(2 pi ix))", true),
        ("@quotmap(F;ℝ/ℤ;ℝ;[x];sin x)", false),
        ("@quotmap(F;ℝ/ℤ;ℝ;[x];abs(sin pi x))", true),
        ("@quotmap(F;ℝ/ℤ;ℝ;[x];sin pi x)", false),
        ("@quotmap(F;ℝ/ℤ;ℝ;[x];x- floor(x))", true),
        ("@quotmap(f;ℝ^(2)/ℤ^(2);ℝ/ℤ;[(x,y)];[x-y])", true),
        ("@quotmap(f;ℝ^(2)/ℤ^(2);ℝ/ℤ;[(x,y)];[xy])", false),
        // 格子 ℤ+iℤ は i 倍・(1+i) 倍で自分に入り、1/2 倍では入らない
        ("@quotmap(f;ℂ/(ℤ+iℤ);ℂ/(ℤ+iℤ);[z];[(1+i)z])", true),
        ("@quotmap(f;ℂ/(ℤ+iℤ);ℂ/(ℤ+iℤ);[z];[((z)/(2))])", false),
        ("@quotmap(f;ℂ/(z∼-z);ℂ;[z];z^(2))", true),
        ("@quotmap(f;ℂ/(z∼-z);ℂ;[z];z^(3))", false),
        ("@quotmap(f;ℂ^(×)/(z∼3z);ℂ;[z];((z)/(abs(z))))", true),
        ("@quotmap(f;ℂ^(×)/(z∼3z);ℂ;[z];abs(z))", false),
        // 斉次座標の 0 次の式だけが、射影直線の関数
        ("@quotmap(f;ℂP^(1);ℂ;[z:w];((z conj(w))/(abs(z)^(2)+abs(w)^(2))))", true),
        ("@quotmap(f;ℂP^(1);ℂ;[z:w];z+w)", false),
        ("@quotmap(f;ℂ/(z∼conj(z));ℝ;[z]; Re(z))", true),
        ("@quotmap(f;ℂ/(z∼conj(z));ℝ;[z]; Im(z))", false),
        ("@quotmap(f;ℤ/2ℤ×ℤ/3ℤ;ℤ/6ℤ;[(a,b)];[3a+2b])", true),
        ("@quotmap(f;ℤ/2ℤ×ℤ/3ℤ;ℤ/6ℤ;[(a,b)];[a+b])", false),
        ("@quotmap(f;ℤ/4ℤ;ℂ;[k];i^(k))", true),
        ("@quotmap(f;ℤ/3ℤ;ℂ;[k];i^(k))", false),
        ("@quotmap(f;ℝ/ℤ;ℂ^(×);[x];e^(2 pi ix))", true),
        ("@quotmap(f;ℝ/ℤ;ℂ^(×);[x]; sin 2 pi x)", false),
        ("@quotmap(f;ℝ/ℤ;S^(1);[x];e^(2 pi ix))", true),
        ("@quotmap(f;ℝ/ℤ;S^(1);[x];e^(ix))", false),
        // 値の決まらない点がある: w = 0・x = 1/2
        ("@quotmap(f;ℂP^(1);ℂ;[z:w];((z)/(w)))", false),
        ("@quotmap(f;ℝ/ℤ;ℝ;[x]; tan pi x)", false),
    ]);
    says(&Sets::new(), "@quotmap(f;ℝ/ℤ;ℝ/ℤ;[x];[((x)/(2))])", &["なのに", "[0]", "[1/2]"]);
}

/// 単射・全射・何回で元に戻るか
#[test]
fn injective_surjective_and_order() {
    let s = Sets::new();
    // 5 の mod 7 の位数は 6。3 の mod 8 の位数は 2。x+3 の mod 8 は 8 回
    says(&s, "@quotmap(f;ℤ/7ℤ;ℤ/7ℤ;[a];[5a])", &["全単射", "準同型", "位数 6"]);
    says(&s, "@quotmap(h;ℤ/8ℤ;ℤ/8ℤ;[k];[3k])", &["全単射", "位数 2"]);
    says(&s, "@quotmap(h;ℤ/8ℤ;ℤ/8ℤ;[k];[k+3])", &["全単射", "準同型でない", "位数 8"]);
    says(&s, "@quotmap(h;ℤ/8ℤ;ℤ/8ℤ;[k];[2k])", &["単射でない", "[0] と [4]", "全射でない", "[1]"]);
    // x³ は mod 3 で x と同じ（準同型）。x² は mod 5 で準同型でない
    says(&s, "@quotmap(f;ℤ/3ℤ;ℤ/3ℤ;[x];[x^(3)])", &["全単射", "足し算を保つ"]);
    says(&s, "@quotmap(f;ℤ/5ℤ;ℤ/5ℤ;[x];[x^(2)])", &["単射でない", "準同型でない"]);
    // 大きい法でも、1 次式なら式で決まる
    says(&s, "@quotmap(f;ℤ/1000003ℤ;ℤ/1000003ℤ;[a];[5a])", &["全単射"]);
    says(&s, "@quotmap(f;ℝ/ℤ;ℝ/ℤ;[a];[5a])", &["単射でない", "[1/5]", "全射", "5 回巻き付き"]);
    says(&s, "@quotmap(f;ℝ/ℤ;ℝ/ℤ;[x];[-x])", &["全単射", "位数 2"]);
    says(&s, "@quotmap(f;ℝ/ℤ;ℝ/ℤ;[x];[x+((1)/(3))])", &["全単射", "準同型でない"]);
    // 1 次式でない写像: 写像度 2
    says(&s, "@quotmap(f;ℝ/ℤ;ℝ/ℤ;[x];[2x+ sin 2 pi x])", &["単射でない", "全射", "写像度 2"]);
    // 行列 (2 1; 1 1) の行列式は 1、(2 0; 0 1) は 2
    says(&s, "@quotmap(f;ℝ^(2)/ℤ^(2);ℝ^(2)/ℤ^(2);[(x,y)];[(2x+y,x+y)])", &["全単射", "行列式は 1"]);
    says(&s, "@quotmap(f;ℝ^(2)/ℤ^(2);ℝ^(2)/ℤ^(2);[(x,y)];[(2x,y)])", &["2 個ずつ", "全射", "行列式は 2"]);
    // (2t, 3t): 2 と 3 の公約数は 1
    says(&s, "@quotmap(f;ℝ/ℤ;ℝ^(2)/ℤ^(2);[t];[(2t,3t)])", &["単射", "全射でない"]);
    says(&s, "@quotmap(f;ℂ/(z∼-z);ℂ;[z];z^(2))", &["全単射", "平面 ℂ と同じ形"]);
    says(&s, "@quotmap(f;ℂ/(z∼-z);ℂ;[z];z^(4))", &["単射でない", "2 個ずつ", "全射"]);
    // 行き先も商なら、値の等しさは類で見る: [z] ↦ [z²] は、ℂ/± の中では [1] と [i] の値が同じ。単射とは言わない
    let got = read(&s, "@quotmap(f;ℂ/(z∼-z);ℂ/(z∼-z);[z];[z^(2)])");
    assert!(got.contains("（真）") && !got.contains("単射") && !got.contains("平面 ℂ"), "{got}");
    // ℤ から: 5 で割った余り・無理数の回転
    says(&s, "@quotmap(f;ℤ;ℤ/5ℤ;n;[2n])", &["単射でない", "全射"]);
    says(&s, "@quotmap(f;ℤ;ℝ/ℤ;n;[n sqrt(2)])", &["単射・", "全射でない"]);
    // ℤ[1/2]/ℤ では 3 倍は全単射、2 倍は 1/2 ↦ 0
    says(&s, "@quotmap(f;ℤ[1/2]/ℤ;ℤ[1/2]/ℤ;[x];[3x])", &["全単射"]);
    says(&s, "@quotmap(f;ℤ[1/2]/ℤ;ℤ[1/2]/ℤ;[x];[2x])", &["単射でない", "[1/2]", "全射"]);
}

/// 宣言と規則を別の行に書いても・商の行と規則だけでも・名前を変えても同じ
#[test]
fn rules_on_other_rows() {
    for (rows, line) in [
        (&["@spacemap(f;ℝ/ℤ;ℝ/ℤ;;)"][..], "f( @gauss(x) )= @gauss(3x)"),
        (&["ℝ/ℤ"], "f( @gauss(x) )= @gauss(3x)"),
        (&["f( @gauss(x) )= @gauss(3x)"], "@spacemap(f;ℝ/ℤ;ℝ/ℤ;;)"),
        (&[], "@quotmap(phi;ℝ/ℤ;ℝ/ℤ;[t];[3t])"),
    ] {
        says(&list(rows), line, &["（真）", "3 回巻き付き"]);
    }
    let s = list(&["@groupmap(f;ℤ/6ℤ;ℤ/4ℤ)"]);
    truths(&s, &[("f( @gauss(a) )= @gauss(2a)", true), ("f( @gauss(a) )= @gauss(a)", false)]);
    // 値を使う行
    let s = list(&["@quotmap(f;ℤ/7ℤ;ℤ/7ℤ;[a];[5a])"]);
    truths(&s, &[("f([3])=[1]", true), ("f([3])=[2]", false), ("f([3])+f([4])=[0]", true), ("f([3])+f([4])=[1]", false), ("f(f([3]))=[5]", true), ("f(f([3]))=[1]", false), ("@forall(a∈ℤ) f( @gauss(a) )= @gauss(5a)", true), ("@forall(a∈ℤ) f( @gauss(a) )= @gauss(a)", false)]);
    let s = list(&["@quotmap(F;ℝ^(2)/ℤ^(2);ℝ;[x,y];sin 2 pi x+ cos 2 pi y)"]);
    truths(&s, &[("F([((1)/(4)),((1)/(2))])=0", true), ("F([((1)/(4)),1])=0", false)]);
    refuses(&list(&["@quotmap(f;ℝ/ℤ;ℝ/ℤ;[x];[((x)/(2))])"]), "f([1])", "代表の取り方で値が変わる");
    // スライダーの係数
    let s = Sets::new().slider("k", 4.0);
    says(&s, "@quotmap(f;ℝ/ℤ;ℝ/ℤ;[x];[kx])", &["4 回巻き付き"]);
    assert!(s.used_sliders("@quotmap(f;ℝ/ℤ;ℝ/ℤ;[x];[kx])").unwrap().contains(&"k".to_string()));
    truths(&s.slider("k", 1.5), &[("@quotmap(f;ℝ/ℤ;ℝ/ℤ;[x];[kx])", false)]);
}

// ---------------------------------------------------------------------------
// 位数・属するか・足し算
// ---------------------------------------------------------------------------

#[test]
fn orders_of_classes() {
    let s = Sets::new();
    truths(&s, &[
        ("{ord} ( [((3)/(8))]_(ℚ/ℤ) )=8", true),
        ("{ord} ( [((3)/(8))]_(ℚ/ℤ) )=4", false),
        ("{ord} ( [((5)/(12))]_(ℚ/ℤ) )=12", true),
        ("{ord} ( [(((1)/(2)),((1)/(3)))]_(ℝ^(2)/ℤ^(2)) )=6", true),
        ("{ord} ( [ sqrt(2)]_(ℝ/ℤ) )=5", false),
        ("8 [((3)/(8))]_(ℚ/ℤ)=[0]_(ℚ/ℤ)", true),
        ("4 [((3)/(8))]_(ℚ/ℤ)=[0]_(ℚ/ℤ)", false),
        ("[((3)/(8))]_(ℚ/ℤ) + [((3)/(4))]_(ℚ/ℤ)=[((1)/(8))]_(ℚ/ℤ)", true),
        ("[((3)/(8))]_(ℚ/ℤ) + [((3)/(4))]_(ℚ/ℤ)=[((1)/(4))]_(ℚ/ℤ)", false),
        ("[3]_(12) + [10]_(12)=[1]_(12)", true),
        ("[3]_(12)=[15]_(12)", true),
        ("[3]_(12)=[14]_(12)", false),
        // 2·4 = 8 = 1
        ("[2]_(7) ^(-1)=[4]_(7)", true),
        ("[2]_(7) ^(-1)=[3]_(7)", false),
    ]);
    says(&s, "{ord} ( [ sqrt(2)]_(ℝ/ℤ) )", &["位数は無限"]);
    // 商の行が 1 つなら、下付きは要らない
    truths(&list(&["ℚ/ℤ"]), &[
        ("{ord} ( @gauss(((3)/(8))) )=8", true),
        ("{ord} ( @gauss(((3)/(8))) )=16", false),
        ("@gauss(((1)/(3))) + @gauss(((2)/(3))) = @gauss(0)", true),
        ("@gauss(((1)/(3))) = @gauss(((4)/(3)))", true),
        ("@gauss(((1)/(3))) = @gauss(((2)/(3)))", false),
    ]);
    // 関係も商も無ければ、床関数のまま
    truths(&s, &[("@gauss(((1)/(3))) = @gauss(((2)/(3)))", true)]);
    refuses(&s, "[2]_(6) ^(-1)=[4]_(6)", "逆元がありません");
    refuses(&s, "[((1)/(2))]_(ℝ/ℤ)* [((1)/(2))]_(ℝ/ℤ)=[0]_(ℝ/ℤ)", "代表の取り方で変わります");
}

#[test]
fn members_of_quotients() {
    truths(&Sets::new(), &[
        ("@gauss(((3)/(8))) ∈ℚ/ℤ", true),
        ("@gauss( sqrt(2)) ∈ℚ/ℤ", false),
        ("@gauss(((3)/(8))) ∈ℤ @gauss(((1)/(2))) /ℤ", true),
        ("@gauss(((1)/(3))) ∈ℤ @gauss(((1)/(2))) /ℤ", false),
        ("@gauss(((1)/(3))) ∉ℤ @gauss(((1)/(2))) /ℤ", true),
        ("@gauss(((5)/(12))) ∈ℤ @gauss(((1)/(6))) /ℤ", true),
        ("@gauss(((5)/(14))) ∈ℤ @gauss(((1)/(6))) /ℤ", false),
        ("@gauss(0) ∈ℂ^(×)/(z∼3z)", false),
        ("[1:2]∈ℂP^(1)", true),
        ("[1:2:3]∈ℂP^(1)", false),
        ("[0:0]∈ℂP^(1)", false),
    ]);
    says(&Sets::new(), "ℤ @gauss(((1)/(2))) /ℤ", &["分母が 2 のべき", "位数も 2 のべき"]);
    says(&Sets::new(), "ℤ @gauss(((1)/(6))) /ℤ", &["2, 3"]);
}

/// 番号で並べた類の集合
#[test]
fn indexed_sets_of_classes() {
    let s = Sets::new();
    says(&s, "⦃[((3n)/(7))]∣n∈ℕ⦄ ⊂ℝ/ℤ", &["（真）", "7 個の類", "[3/7]"]);
    says(&s, "⦃ [n sqrt(2)]_(ℝ/ℤ) ∣n∈ℕ⦄", &["無限個", "稠密"]);
    truths(&s, &[
        ("⦃[((5n)/(12))]∣n∈ℤ⦄ ⊂ℝ/ℤ", true),
        ("⦃[((5n)/(12))]∣n∈ℤ⦄ ⊂ℤ[1/2]/ℤ", false),
        ("⦃[((5n)/(8))]∣n∈ℤ⦄ ⊂ℤ[1/2]/ℤ", true),
        ("abs( ⦃ [((3n)/(7))]_(ℝ/ℤ) ∣n∈ℕ⦄ )=7", true),
        ("abs( ⦃ [((3n)/(7))]_(ℝ/ℤ) ∣n∈ℕ⦄ )=3", false),
        // 平方の余り 0, 1, 2, 4
        ("abs( ⦃ [((n^(2))/(7))]_(ℝ/ℤ) ∣n∈ℕ⦄ )=4", true),
        ("abs( ⦃ [((n^(2))/(7))]_(ℝ/ℤ) ∣n∈ℕ⦄ )=7", false),
        ("abs( ⦃ [(((n)/(2)),((n)/(3)))]_(ℝ^(2)/ℤ^(2)) ∣n∈ℤ⦄ )=6", true),
        // 1/6 と 1/10 は 1/30 を生成する
        ("abs( ⦃ [((m)/(6))+((n)/(10))]_(ℝ/ℤ) ∣m,n∈ℤ⦄ )=30", true),
        ("abs( ⦃ [n sqrt(2)]_(ℝ/ℤ) ∣n∈ℕ⦄ )=7", false),
        ("⦃ [((n)/(3))]_(ℝ/ℤ) ∣n∈ℕ⦄=⦃ [0]_(ℝ/ℤ), [((1)/(3))]_(ℝ/ℤ), [((2)/(3))]_(ℝ/ℤ)⦄", true),
        ("⦃ [((n)/(3))]_(ℝ/ℤ) ∣n∈ℕ⦄=⦃ [0]_(ℝ/ℤ), [((1)/(3))]_(ℝ/ℤ)⦄", false),
    ]);
    // 番号が有限個
    truths(&s, &[("abs( ⦃ [((n)/(7))]_(ℝ/ℤ) ∣1<=n<=3⦄ )=3", true), ("abs( ⦃ [((n)/(2))]_(ℝ/ℤ) ∣n∈⦃1,2,3⦄⦄ )=2", true), ("abs( ⦃ [((n)/(2))]_(ℝ/ℤ) ∣n∈⦃1,2,3⦄⦄ )=3", false)]);
    // 関係の行から
    says(&list(&["x∼y⇔x-y∈ℤ"]), "⦃[((3n)/(7))]∣n∈ℕ⦄", &["7 個の類"]);
}

// ---------------------------------------------------------------------------
// 平面の商・射影直線・同じ形か
// ---------------------------------------------------------------------------

#[test]
fn planes_divided_by_one_motion() {
    let s = Sets::new();
    says(&s, "ℂ^(×)/(z∼3z)", &["トーラス", "1 ≤ |z| < 3"]);
    says(&s, "(ℂ∖⦃0⦄)/(z∼3z)", &["トーラス"]);
    // |2i| = 2
    says(&s, "ℂ^(×)/(w∼2iw)", &["トーラス", "1 ≤ |z| < 2"]);
    says(&s, "ℂ/(z∼-z)", &["円すい", "角 π", "上半平面", "z ↦ z^2"]);
    says(&s, "ℂ/⦃±1⦄", &["円すい", "角 π"]);
    says(&s, "ℂ/(z∼iz)", &["2π/4"]);
    says(&s, "ℂ/(z∼e^(2 pi i/5)z)", &["2π/5"]);
    says(&s, "ℂ/(z∼e^(i)z)", &["ハウスドルフでない"]);
    says(&s, "ℂ/(z∼conj(z))", &["閉じた半平面"]);
    says(&s, "ℂ/(z∼z+1,z∼z+i)", &["トーラス", "面積 1"]);
    says(&s, "ℂ/(z∼z+1)", &["円柱"]);
    says(&s, "ℝ^(2)/(p∼-p)", &["円すい"]);
    says(&s, "ℂ/⦃1,i,-1,-i⦄", &["2π/4"]);
    refuses(&s, "ℂ/⦃1,i⦄", "1 のべき根の全体ではない");
    refuses(&s, "ℂ/(z∼0z)", "0 を掛ける");
    // 関係の行で割った商
    says(&list(&["z∼w⇔w=±z"]), "ℂ/∼", &["円すい"]);
    says(&list(&["z∼w⇔ @exists(n∈ℤ) w=3^(n)z"]), "ℂ^(×)/∼", &["トーラス"]);
    says(&list(&["z∼w⇔z-w∈ℤ+iℤ"]), "ℂ/∼", &["トーラス"]);
    let q = "ℂ^(×)/(z∼3z)";
    truths(&s, &[
        (&format!("[2]_({q})=[6]_({q})"), true),
        (&format!("[2]_({q})=[7]_({q})"), false),
        (&format!("[2]_({q})≠[7]_({q})"), true),
        (&format!("[2]_({q})=[-6]_({q})"), false),
        ("[1+i]_(ℂ/(z∼iz))=[-1+i]_(ℂ/(z∼iz))", true),
        ("[1+i]_(ℂ/(z∼iz))=[2+i]_(ℂ/(z∼iz))", false),
    ]);
    // 6 の代表は 2
    says(&s, &format!("[6]_({q})"), &["代表 2"]);
    truths(&list(&[q]), &[("@gauss(2) = @gauss(18)", true), ("@gauss(2) = @gauss(4)", false)]);
}

#[test]
fn the_projective_line() {
    let s = Sets::new();
    says(&s, "ℂP^(1)", &["球面"]);
    says(&s, "ℂP^(1)=(ℂ^(2)∖⦃0⦄)/ℂ^(×)", &["（真）", "球面"]);
    says(&s, "ℂP^(2)", &["実 4 次元", "標数 3"]);
    // z/w = 1/i = −i → (0, −1, 0)
    says(&s, "[1:i]", &["(0, −1, 0)"]);
    says(&s, "[1:0]", &["(0, 0, 1)"]);
    truths(&s, &[
        ("[1:i]=[i:-1]", true),
        ("[1:i]=[i:1]", false),
        ("ℂP^(1)≅S^(2)", true),
        ("ℂP^(1)≅S^(1)×S^(1)", false),
        ("ℂ^(×)/(z∼3z)≅S^(1)×S^(1)", true),
        ("ℂ/(z∼-z)≅ℂ", true),
        ("ℂ/(z∼-z)≅S^(2)", false),
        ("ℝ/ℤ≅ℝ/3ℤ", true),
    ]);
}

/// 関係の行だけで決まる ℂ の類
#[test]
fn complex_classes_from_a_relation() {
    truths(&list(&["z∼w⇔ @exists(n∈ℤ) w=3^(n)z"]), &[("@gauss(2) = @gauss(6)", true), ("@gauss(2) = @gauss(5)", false)]);
    truths(&list(&["z∼w⇔z-w∈ℤ+iℤ"]), &[("@gauss(((1)/(2))) = @gauss(((1)/(2))+i)", true), ("@gauss(((1)/(2))) = @gauss(((1)/(2))i)", false)]);
}

/// 商の行があっても、床関数のグラフ・区間・数との計算は今までどおり
#[test]
fn floors_and_intervals_stay() {
    let s = list(&["ℝ/ℤ"]);
    for row in ["y= @gauss(x)", "[0,1]", "[0,1]∪[2,3]", "@gauss(2.5) +1=3"] {
        assert_eq!(s.read(row), Sets::new().read(row), "{row}");
    }
}

/// 括弧の無い引数 $\sin2\pi x$ の x に、値を入れる（前は sin(2π)·(1/4) と読んで 0 になっていた）
#[test]
fn values_go_inside_bare_arguments() {
    let s = list(&["x∼y⇔x-y∈ℤ", "f( @gauss(x) )= sin 2 pi x"]);
    truths(&s, &[("f( @gauss(((1)/(4))) )=1", true), ("f( @gauss(((1)/(4))) )=0", false)]);
    let s = list(&["x∼y⇔x-y∈ℤ", "f( @gauss(x) )= cos 2 pi x+ sin 2 pi x"]);
    truths(&s, &[("f( @gauss(((1)/(2))) )=-1", true), ("f( @gauss(((1)/(2))) )=1", false)]);
}

/// 宣言した写像の値 φ(1/3)。前は、名前をスライダーのように読んで f(0) = 1 を「偽」と答えていた
#[test]
fn values_of_declared_maps() {
    for (decl, rows) in [
        ("@spacemap(f;ℝ;ℂ;t;e^(2 pi it))", &[("f(0)=1", true), ("f(0)=2", false), ("f(((1)/(2)))=-1", true), ("f(((1)/(2)))=1", false)][..]),
        ("@spacemap(g;ℂ;ℂ;z;z^(2))", &[("g(i)=-1", true), ("g(i)=1", false), ("g(1+i)=2i", true)]),
        ("@arrow {phi}=⦃(x,y)∣((x,y)∈ℝ×(-1,1))∧(y= tanh x)⦄", &[("phi (0)=0", true), ("phi (0)=1", false), ("phi (((1)/(3)))= tanh ((1)/(3))", true)]),
        ("@arrow {psi}=⦃(n,y)∣((n,y)∈ℕ×ℕ)∧(y=2n)⦄", &[("psi (3)=6", true), ("psi (3)=7", false)]),
        ("@arrow {rho}=⦃(x,y)∣((x,y)∈ℝ×ℝ)∧(y=x^(2)-1)⦄", &[("rho (2)=3", true), ("rho (2)=4", false)]),
        ("@quotmap(phi;ℝ;S^(1);t;e^(2 pi it))", &[("phi (((1)/(4)))=i", true), ("phi (((1)/(4)))=-i", false)]),
        // 組を取る写像と、英字 1 字のグラフは、今までどおり
        ("@spacemap(h;ℝ^(2);ℝ;x,y;xy)", &[("h(2,3)=6", true), ("h(2,3)=5", false)]),
        ("@arrow f=⦃(x,y)∣((x,y)∈ℝ×ℝ)∧(y=x^(2))⦄", &[("f(2)=4", true), ("f(2)=5", false)]),
    ] {
        truths(&list(&[decl]), rows);
    }
    for (row, name) in [("@arrow {phi}=⦃(x,y)∣((x,y)∈ℝ×(-1,1))∧(y= tanh x)⦄", "φ"), ("@arrow {rho}=⦃(x,y)∣((x,y)∈ℝ×ℝ)∧(y=x^(2)-1)⦄", "ρ")] {
        says(&Sets::new(), row, &[name, "定義"]);
    }
}

/// ほかの機能の行を取らない: 群の指数 [G : H]・平らな距離・折り返した直線の類
#[test]
fn other_rows_stay() {
    says(&list(&["G=ℤ/12ℤ", "H= @gen(4)"]), "[G:H]", &["z = "]);
    says(&Sets::new(), "d([(0,0)]_(ℝ^(2)/ℤ^(2)),[(1/2,0)]_(ℝ^(2)/⟨(1,0),(7,1)⟩))", &["= 1/2", "平らな距離"]);
    refuses(&Sets::new(), "d([1/4]_(ℝ/ℤ),[7/8]_(ℝ/2ℤ))", "距離はありません");
    says(&Sets::new(), "[2]_(ℝ/(x∼-x))", &["2 と同じ類の点は −2"]);
    refuses(&Sets::new(), "@gen(4)=⦃4k∣k∈G⦄", "どの群の中");
    says(&list(&["G=ℤ/12ℤ"]), "H= @dot(4,6)", &["部分群 {0, 2, 4, 6, 8, 10}"]);
}

/// 倍率のスライダーを動かしても、説明の行の数は変わらない
#[test]
fn notes_do_not_jump() {
    for row in ["ℂ/(z∼az)", "ℂ^(×)/(z∼az)"] {
        let counts: Vec<usize> = [-1.0, 0.5, 1.0, 2.0, 3.0].iter().map(|a| scene(&Sets::new().slider("a", *a), row).notes.len()).collect();
        assert!(counts.windows(2).all(|w| w[0] == w[1]), "{row}: {counts:?}");
    }
}

/// 図が出て、3D では貼るコマがある
#[test]
fn pictures() {
    for row in ["ℂ^(×)/(z∼3z)", "ℂ/(z∼-z)", "ℂP^(1)", "[1:i]", "ℤ @gauss(((1)/(2))) /ℤ", "⦃[((3n)/(7))]∣n∈ℕ⦄ ⊂ℝ/ℤ", "@quotmap(f;ℤ/7ℤ;ℤ/7ℤ;[a];[5a])", "@quotmap(f;ℝ/ℤ;ℝ/ℤ;[a];[5a])", "@quotmap(F;ℝ^(2)/ℤ^(2);ℝ;[x,y];sin 2 pi x+ cos 2 pi y)"] {
        for solid in [false, true] {
            let s = if solid { Sets::new().solid() } else { Sets::new() };
            let p = scene(&s, row);
            assert!(p.points.iter().chain(&p.lines).chain(&p.fills).any(|l| !l.is_empty()), "{row}（3D: {solid}）");
        }
    }
    for row in ["ℂ^(×)/(z∼3z)", "ℂ/(z∼-z)"] {
        assert!(scene(&Sets::new().solid(), row).frames.is_some(), "{row}");
    }
}

// ---------------------------------------------------------------------------
// 組から作る数・生成
// ---------------------------------------------------------------------------

const DIFFERENCE: &str = "(a,b)∼(c,d)⇔a+d=b+c";
const RATIO: &str = "(p,q)∼(r,s)⇔ps=qr";

#[test]
fn integers_from_pairs() {
    let s = list(&[DIFFERENCE]);
    // [(1,3)] = −2、[(5,2)] = 3
    says(&s, "[(1,3)]", &["同値類", "−2"]);
    truths(&s, &[
        ("@gauss((1,3)) =-2", true),
        ("@gauss((1,3)) =2", false),
        ("@gauss((1,3)) + @gauss((5,2)) = @gauss((4,3))", true),
        ("@gauss((1,3)) + @gauss((5,2)) = @gauss((3,2))", true),
        ("@gauss((1,3)) + @gauss((5,2)) = @gauss((3,1))", false),
        ("@gauss((1,3)) * @gauss((5,2)) = @gauss((1,7))", true),
        ("@gauss((1,3)) * @gauss((5,2)) = @gauss((5,6))", false),
        ("- @gauss((1,3)) = @gauss((3,1))", true),
        ("- @gauss((1,3)) = @gauss((1,3))", false),
        ("@gauss((1,3)) < @gauss((5,2))", true),
        ("@gauss((1,3)) > @gauss((5,2))", false),
        // 類どうしの等しさは、今までどおり
        ("@gauss((1,3)) = @gauss((4,6))", true),
        ("@gauss((1,3)) = @gauss((4,7))", false),
        ("@gauss((1,3)) @gauss((5,2)) = @gauss((1,7))", true),
        ("@gauss((1,3)) @gauss((5,2)) = @gauss((1,6))", false),
        // 前は内積と読んで「偽」と答えていた
        ("@gauss((1,3)) * @gauss((5,2)) =-6", true),
        ("@gauss((1,3)) * @gauss((5,2)) =11", false),
        ("@gauss((a,b)) =a-b", true),
        ("@gauss((a,b)) =a+b", false),
        // 演算の決まり
        ("@gauss((a,b)) + @gauss((c,d)) = @gauss((a+c,b+d))", true),
        ("@gauss((a,b)) * @gauss((c,d)) = @gauss((ac+bd,ad+bc))", true),
        ("@gauss((a,b)) * @gauss((c,d)) = @gauss((ac,bd))", false),
        ("- @gauss((a,b)) = @gauss((b,a))", true),
    ]);
    says(&s, "@gauss((a,b)) * @gauss((c,d)) = @gauss((ac,bd))", &["なのに", "違う類"]);
    // 商の行
    says(&s, "(ℕ×ℕ)/∼", &["整数の全部"]);
    truths(&s, &[("ℤ=(ℕ×ℕ)/∼", true), ("ℕ=(ℕ×ℕ)/∼", false), ("@gauss((1,3)) ∈(ℕ×ℕ)/∼", true), ("@gauss((1,-3)) ∈(ℕ×ℕ)/∼", false)]);
    truths(&s, &[("@forall(a∈ℕ) @forall(b∈ℕ) @gauss((a,b)) + @gauss((b,a)) =0", true), ("@forall(a∈ℕ) @forall(b∈ℕ) @gauss((a,b)) + @gauss((a,b)) =0", false)]);
    // 文字を変えて
    truths(&list(&["(m,n)∼(k,l)⇔m+l=n+k"]), &[("@gauss((m,n)) * @gauss((k,l)) = @gauss((mk+nl,ml+nk))", true), ("@gauss((m,n)) - @gauss((k,l)) = @gauss((m+l,n+k))", true)]);
    // 代表によらないが、整数の足し算（m − n + k − l）ではない決まり
    says(&list(&["(m,n)∼(k,l)⇔m+l=n+k"]), "@gauss((m,n)) + @gauss((k,l)) = @gauss((m+l,n+k))", &["代表の取り方で変わりません", "足し算とは違う値"]);
}

#[test]
fn rationals_from_pairs() {
    let s = list(&[RATIO]);
    truths(&s, &[
        ("@gauss((1,2)) =((1)/(2))", true),
        ("@gauss((1,2)) =((1)/(3))", false),
        // 前は成分ごとに足して「偽」と答えていた
        ("@gauss((1,2)) + @gauss((1,3)) = @gauss((5,6))", true),
        ("@gauss((1,2)) + @gauss((1,3)) = @gauss((2,5))", false),
        ("@gauss((1,2)) * @gauss((2,3)) = @gauss((1,3))", true),
        ("@gauss((1,2)) < @gauss((2,3))", true),
        ("@gauss((p,q)) + @gauss((r,s)) = @gauss((ps+qr,qs))", true),
        ("@gauss((p,q)) + @gauss((r,s)) = @gauss((p+r,q+s))", false),
        ("@gauss((p,q)) * @gauss((r,s)) = @gauss((pr,qs))", true),
        ("@gauss((1,2)) = @gauss((2,4))", true),
    ]);
    // 比の類の上の写像
    truths(&s, &[("f( @gauss((p,q)) )=((p)/(q))", true), ("f( @gauss((p,q)) )=p+q", false), ("f( @gauss((p,q)) )=((p^(2)+q^(2))/(pq+q^(2)))", true)]);
    let t = list(&[RATIO, "f( @gauss((p,q)) )=((p^(2))/(q^(2)))"]);
    truths(&t, &[("f( @gauss((2,3)) )=((4)/(9))", true), ("f( @gauss((2,3)) )=((2)/(3))", false)]);
    refuses(&list(&[RATIO, "f( @gauss((p,q)) )=p+q"]), "f( @gauss((2,3)) )=5", "代表の取り方で値が変わる");
    truths(&s, &[("@gauss((p,q)) ^(-1)= @gauss((q,p))", true), ("@gauss((1,2)) / @gauss((1,3)) = @gauss((3,2))", true)]);
    truths(&s, &[("ℚ=(ℤ×(ℤ∖⦃0⦄))/∼", true), ("ℤ=(ℤ×(ℤ∖⦃0⦄))/∼", false)]);
    refuses(&s, "(ℤ×ℤ)/∼", "0 がある");
    for rel in ["(a,b)∼(c,d)⇔((a)/(b))=((c)/(d))", "(p,q)∼(r,s)⇔ps=qr, q≠0, s≠0"] {
        truths(&list(&[rel]), &[("@gauss((1,2)) + @gauss((1,3)) = @gauss((5,6))", true), ("@gauss((1,2)) + @gauss((1,3)) = @gauss((2,5))", false)]);
    }
    refuses(&s, "@gauss((1,2)) + @gauss((1,0)) = @gauss((1,1))", "2 つ目の成分が 0");
    // 一覧の決まりが代表によるなら、計算しない
    refuses(&list(&[RATIO, "@gauss((p,q)) + @gauss((r,s)) = @gauss((p+r,q+s))"]), "@gauss((1,2)) + @gauss((1,3)) = @gauss((2,5))", "代表の取り方で結果が変わる");
}

#[test]
fn groups_spanned_by_numbers() {
    truths(&Sets::new(), &[
        ("@zspan(6,10,15)=ℤ", true),
        ("@zspan(6,10,15)=2ℤ", false),
        ("@dot(6,10,15)=ℤ", true),
        ("@dot(4,6)=2ℤ", true),
        ("@dot(4,6)=ℤ", false),
        ("@zspan(9,12)=3ℤ", true),
        ("@dot(4,6) ⊂2ℤ", true),
        ("10∈ @dot(4,6)", true),
        ("9∈ @zspan(4,6)", false),
        ("(3,3)∈ @zspan((2,0),(1,3))", true),
        ("(2,3)∈ @zspan((2,0),(1,3))", false),
        ("@gen(6)∩ @gen(4)= @gen(12)", true),
        ("@gen(6)∩ @gen(4)= @gen(24)", false),
    ]);
    // 定義のまま書いた行と同じ
    truths(&Sets::new(), &[("⦃6a+10b+15c∣a,b,c∈ℤ⦄=ℤ", true), ("⦃4a+6b∣a,b∈ℤ⦄=ℤ", false)]);
    // 内積・群の行は、今までどおり（2·1 + 0·3 = 2）
    truths(&Sets::new(), &[("@dot((2,0),(1,3))=2", true), ("@dot((2,0),(1,3))=6", false)]);
    says(&list(&["G=ℤ/12ℤ"]), "@gen(4)", &["{0, 4, 8}"]);
    refuses(&Sets::new(), "@zspan(1, sqrt(2))=ℤ", "無理数");
}
