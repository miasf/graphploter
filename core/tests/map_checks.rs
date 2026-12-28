//! 写像の像の図の検査（重なりの枚数・像の縁・等角の破れ・3 つの面積・戻る点の数え方）。答えは手計算

use graph_core::{definitions, view_answer, view_settings};

const BOX: &str = "-3,3,-3,3";
const PI: f64 = std::f64::consts::PI;

fn ask(rows: &[&str], sliders: &[(&str, f64)], args: &str) -> Result<graph_core::views::Answer, String> {
    definitions(&rows.join("\n"));
    view_settings("");
    let names: Vec<&str> = sliders.iter().map(|s| s.0).collect();
    let values: Vec<f64> = sliders.iter().flat_map(|s| [s.1, 0.0]).collect();
    view_answer("imagepane", args, rows[0], &names.join(","), &values)
}

struct Seen {
    notes: Vec<String>,
}

/// 写像の行 `rows[0]` を、領域 `on`（空なら本体の範囲）と点 p で調べる
fn look_with(rows: &[&str], sliders: &[(&str, f64)], on: &str, p: (f64, f64)) -> Seen {
    let args = format!("checks;{BOX};{BOX};{},{};0\nt=0,2pi\n{on}", p.0, p.1);
    let a = ask(rows, sliders, &args).unwrap_or_else(|e| panic!("{} / {on}: {e}", rows[0]));
    let from = a.head.find("\"notes\":[").expect("notes") + 9;
    let body = &a.head[from..];
    // 文に引用符は無い
    let end = body.find(']').expect("notes の終わり");
    let notes: Vec<String> = body[..end].split("\",\"").map(|s| s.trim_matches('"').to_string()).collect();
    assert_eq!(notes.len(), 5, "説明の行の数が変わった: {notes:?}");
    Seen { notes }
}

fn look(row: &str, on: &str, p: (f64, f64)) -> Seen {
    look_with(&[row], &[], on, p)
}

/// 文の中の `after` の後ろの数
fn number(text: &str, after: &str) -> f64 {
    let at = text.find(after).unwrap_or_else(|| panic!("「{after}」が無い: {text}")) + after.len();
    let digits: String = text[at..].chars().take_while(|c| c.is_ascii_digit() || matches!(c, '.' | '−' | 'e')).collect();
    digits.replace('−', "-").parse().unwrap_or_else(|_| panic!("数が無い（{after}）: {text}"))
}

impl Seen {
    /// (∬|det DF|, ∬det DF, 像そのものの面積)
    fn areas(&self) -> [f64; 3] {
        ["∬|det DF| ≈ ", "∬det DF ≈ ", "像そのものの面積 ≈ "].map(|w| number(&self.notes[2], w))
    }

    fn areas_are(&self, want: [f64; 3]) {
        let got = self.areas();
        for k in 0..3 {
            assert!((got[k] - want[k]).abs() <= 2e-3 * want[0].max(1e-9), "{got:?}（{want:?} のはず）: {}", self.notes[2]);
        }
    }

    fn has(&self, k: usize, word: &str) {
        assert!(self.notes[k].contains(word), "「{word}」が無い: {}", self.notes[k]);
    }

    fn lacks(&self, k: usize, word: &str) {
        assert!(!self.notes[k].contains(word), "「{word}」があってはいけない: {}", self.notes[k]);
    }
}

const DISC: &str = "x^(2)+y^(2)<=1";

#[test]
fn the_cube_covers_the_disc_three_times() {
    let s = look("f(z)=z^(3)", DISC, (0.3, 0.2));
    s.has(0, "3 枚が 100%");
    s.lacks(0, "2 枚");
    // ∬|3z²|² = 9·2π/6 = 3π
    s.areas_are([3.0 * PI, 3.0 * PI, PI]);
    s.has(2, "裏返る所は無く");
    s.has(3, "異なる点 3 個・重複度を足して 3・向きを付けて 3");
    s.has(1, "全部が領域の縁の像");
    s.has(4, "|F_z̄/F_z| = 0");
    s.has(4, "0/0");
    // 臨界点の値では、異なる点は 1 個、重複度は 3
    let s = look("f(z)=z^(3)", DISC, (0.0, 0.0));
    s.has(3, "異なる点 1 個（うち臨界点 1 個）・重複度を足して 3・向きを付けて 3");
    // 像の外
    look("f(z)=z^(3)", DISC, (1.2, 0.0)).has(3, "見つかりません");
}

#[test]
fn a_fold_has_two_sheets_or_none() {
    let on = "-1<=x<=1,0<=y<=1";
    let s = look("F(u,v)=(u^(2),v)", on, (0.25, 0.5));
    s.has(0, "2 枚が 100%");
    s.areas_are([2.0, 0.0, 1.0]);
    s.has(3, "異なる点 2 個・重複度を足して 2・向きを付けて 0");
    // 境の線の上では 1 個（重複度 2）
    look("F(u,v)=(u^(2),v)", on, (0.0, 0.5)).has(3, "異なる点 1 個（うち臨界点 1 個）・重複度を足して 2・向きを付けて 0");
    look("F(u,v)=(u^(2),v)", on, (-0.25, 0.5)).has(3, "見つかりません");
    // 像の縁 4 辺のうち、左の辺（長さ 1）は折り目、ほかの 3 辺（長さ 3）は領域の縁
    s.has(1, "領域の縁の像 75% + 折り目（det DF = 0）の像 25%");
    s.lacks(1, "像の中を通り");
}

#[test]
fn unequal_halves_leave_a_line_inside() {
    // [−1, 2] × [0, 1]: 0〜1 は 2 枚、1〜4 は 1 枚。u = −1 の像 x = 1 は像の中を通る
    let s = look("F(u,v)=(u^(2),v)", "-1<=x<=2,0<=y<=1", (0.5, 0.5));
    s.has(0, "1 枚が 75%");
    s.has(0, "2 枚が 25%");
    s.areas_are([5.0, 3.0, 4.0]);
    s.has(1, "像の中を通り、縁ではありません");
}

#[test]
fn the_two_quadratics() {
    // F(u, v) = (u² − v, v² − u): det = 4uv − 1。F = 0 の解は (0, 0) と (1, 1)。[0, 2]² では det の積分が 16·… = 4·(2)(2) − 4 = 12
    let on = "0<=x<=2,0<=y<=2";
    let s = look("F(u,v)=(u^(2)-v,v^(2)-u)", on, (0.1, 0.1));
    assert!((s.areas()[1] - 12.0).abs() < 0.03, "{}", s.notes[2]);
    // |det| の積分: 12 + 2∬_{4uv<1}(1 − 4uv)。∬ = ∫₀² ∫₀^{min(2, 1/(4u))}(1 − 4uv)dv du = [0, 1/8] で 2 − 8u → 1/4 − 1/16、[1/8, 2] で 1/(8u) → ln 16 / 8
    let lost = 0.25 - 0.0625 + 16f64.ln() / 8.0;
    assert!((s.areas()[0] - 12.0 - 2.0 * lost).abs() < 0.03, "{}", s.notes[2]);
    s.has(1, "折り目");
    s.has(2, "3 つ目が小さく");
    let s = look("F(u,v)=(u^(2)-v,v^(2)-u)", "x^(2)+y^(2)<=9", (0.0, 0.0));
    s.has(3, "異なる点 2 個・重複度を足して 2・向きを付けて 0");
    s.lacks(3, "臨界点");
}

#[test]
fn names_letters_and_forms_do_not_matter() {
    // 同じ写像を、4 通りの書き方で
    for row in ["F(u,v)=(u^(2)-v^(2),2u v)", "g(w)=w^(2)", "{mapping}((p,q),(p^(2)-q^(2),2p q))", "G(s,r)=(s+i r)^(2)"] {
        let s = look(row, DISC, (0.0, 0.0));
        s.has(0, "2 枚が 100%");
        s.areas_are([2.0 * PI, 2.0 * PI, PI]);
        s.has(3, "異なる点 1 個（うち臨界点 1 個）・重複度を足して 2・向きを付けて 2");
    }
}

#[test]
fn a_cusp_counts_three() {
    // (x, y³ − xy): 折り目 x = 3y²。角の内側は 3 枚、外は 1 枚
    let row = "F(x,y)=(x,y^(3)-x y)";
    look(row, "", (0.0, 0.0)).has(3, "異なる点 1 個（うち臨界点 1 個）・重複度を足して 3・向きを付けて 1");
    look(row, "", (1.0, 0.0)).has(3, "異なる点 3 個・重複度を足して 3・向きを付けて 1");
    look(row, "", (-1.0, 0.0)).has(3, "異なる点 1 個・重複度を足して 1・向きを付けて 1");
    // 折り目の上: x = 3, y = 1 は値 (3, −2)。もう 1 つは y = −2（y³ − 3y + 2 = (y − 1)²(y + 2)）
    look(row, "", (3.0, -2.0)).has(3, "縁の上");
    look(row, "-4<=x<=4,-3<=y<=3", (0.75, -0.25)).has(3, "異なる点 2 個（うち臨界点 1 個）・重複度を足して 3・向きを付けて 1");
    look(row, "", (0.0, 0.0)).has(0, "本体に見えている範囲の中");
}

#[test]
fn a_touching_zero_is_not_a_fold() {
    // (u³, v): det = 3u² ≥ 0 は 0 になっても符号が変わらず、折り返さない
    let s = look("F(u,v)=(u^(3),v)", "-1<=x<=1,-1<=y<=1", (0.0, 0.0));
    s.has(0, "1 枚が 100%");
    s.areas_are([4.0, 4.0, 4.0]);
    s.has(1, "全部が領域の縁の像");
    s.has(3, "異なる点 1 個（うち臨界点 1 個）・重複度を足して 3・向きを付けて 1");
    // −u² だけの側でも同じ
    look("F(u,v)=(-u^(3),v)", "-1<=x<=1,-1<=y<=1", (0.0, 0.0)).has(1, "全部が領域の縁の像");
}

#[test]
fn both_ways_folded() {
    // (u², v²): 4 枚。角 (0, 0) は重複度 4、向きを付けて 0
    let on = "-1<=x<=1,-1<=y<=1";
    let s = look("F(u,v)=(u^(2),v^(2))", on, (0.0, 0.0));
    s.has(0, "4 枚が 100%");
    s.areas_are([4.0, 0.0, 1.0]);
    s.has(3, "異なる点 1 個（うち臨界点 1 個）・重複度を足して 4・向きを付けて 0");
    s.has(1, "領域の縁の像 50% + 折り目（det DF = 0）の像 50%");
}

#[test]
fn reversed_but_not_folded() {
    let s = look("f(z)=conj(z)", DISC, (0.5, 0.0));
    s.has(4, "|F_z̄/F_z| = ∞");
    s.areas_are([PI, -PI, PI]);
    s.has(3, "向きを付けて −1");
    s.has(2, "折り返しも重なりも無く");
}

#[test]
fn how_far_from_conformal() {
    look("f(z)=z+(conj(z))/(3)", DISC, (0.0, 0.0)).has(4, "≈ 0.3333（どこでも同じ）");
    // (x + y, y): F_z = 1 − i/2, F_z̄ = i/2 → 比 1/√5
    look("F(x,y)=(x+y,y)", DISC, (0.0, 0.0)).has(4, "≈ 0.4472（どこでも同じ）");
    // z² + z̄: F_z = 2z, F_z̄ = 1 → 比 1/(2|z|)。半径 1 の円板で ½〜∞
    let s = look("f(z)=z^(2)+conj(z)", DISC, (0.0, 0.0));
    s.has(4, "≈ 0.5〜");
    s.has(1, "折り目");
    look("F(x,y)=(3,1)", DISC, (0.0, 0.0)).has(4, "どこでも決まりません（0/0）");
}

#[test]
fn a_point_tells_infinity_from_undecided() {
    let text = |row: &str, p: &str| ask(&[row], &[], &format!("points;{p};1")).unwrap().head;
    assert!(text("f(z)=z^(2)+conj(z)", "0,0").contains("∞（分母だけが 0）"));
    assert!(text("f(z)=z^(2)", "0,0").contains("決まらない（0/0）"));
    assert!(text("f(z)=z^(2)", "1,1").contains("F_z = 2 + 2i・F_z̄ = 0・|F_z̄/F_z| = 0"));
    assert!(text("f(z)=z^(2)+conj(z)", "1,0").contains("F_z = 2・F_z̄ = 1・|F_z̄/F_z| = 0.5"));
    // 定義の式 ½(F_x + iF_y): (x + y, y) は F_x = 1, F_y = 1 + i → F_z̄ = i/2, F_z = 1 − i/2
    assert!(text("F(x,y)=(x+y,y)", "2,5").contains("F_z = 1 − 0.5i・F_z̄ = 0.5i"), "{}", text("F(x,y)=(x+y,y)", "2,5"));
    // 頼まなければ、今までの形のまま
    assert_eq!(ask(&["f(z)=z^(2)"], &[], "points;1,2").unwrap().head, "{\"ok\":[[-3,4,20,4.47213595499958,4.47213595499958]]}");
}

#[test]
fn collapsing_maps_are_not_counted() {
    let s = look("F(u,v)=(u,2u)", DISC, (0.0, 0.0));
    s.has(0, "線か点につぶれて");
    s.has(3, "数えられません");
    s.areas_are([0.0, 0.0, 0.0]);
    // (u, uv): 線 u = 0 が 1 点につぶれる。ほかの所は 1 枚
    let s = look("F(u,v)=(u,u v)", "-1<=x<=1,-1<=y<=1", (0.0, 0.0));
    s.has(3, "線か面になって並ぶ");
    s.has(0, "1 枚が 100%");
    s.areas_are([2.0, 0.0, 2.0]);
    s.has(2, "裏返る所はありますが、重なりません");
}

#[test]
fn poles_are_said_not_guessed() {
    let s = look("f(z)=(1)/(z)", DISC, (2.0, 0.0));
    s.has(0, "数えません");
    s.has(2, "数えません");
    s.lacks(2, "≈");
    s.has(3, "異なる点 1 個");
    // 極の無い所なら数える: 1 ≤ |z| ≤ 2 は ½ ≤ |w| ≤ 1
    look("f(z)=(1)/(z)", "1<=x^(2)+y^(2)<=4", (0.7, 0.0)).areas_are([0.75 * PI, 0.75 * PI, 0.75 * PI]);
}

#[test]
fn regions_of_every_shape_and_sliders() {
    // 三角形: ∬|2u| = 2∫u(1 − u) = 1/3
    let tri = "x>=0,y>=0,x+y<=1";
    look("F(u,v)=(u^(2),v)", tri, (0.1, 0.1)).areas_are([1.0 / 3.0; 3]);
    // 集合の行・名前の行
    look("F(u,v)=(u^(2),v)", "⦃(u,v)∣u>=0,v>=0,u+v<=1⦄", (0.1, 0.1)).areas_are([1.0 / 3.0; 3]);
    look_with(&["F(u,v)=(2u,v)", "D=⦃(x,y)∣x^(2)+y^(2)<=1⦄"], &[], "D", (0.1, 0.1)).areas_are([2.0 * PI; 3]);
    // 極座標を 2 周: 全部が 2 枚
    let s = look("F(r,q)=(r cos(q),r sin(q))", "0<=x<=1,0<=y<=2.9", (0.5, 0.1));
    s.areas_are([1.45; 3]);
    // スライダーで領域と写像が変わる。行の数は同じ（look_with が見る）
    for a in [0.25, 0.5, 1.0, 1.5] {
        let s = look_with(&["F(u,v)=(u^(2),a v)"], &[("a", a), ("b", 2.0 * a)], "-a<=x<=b,0<=y<=1", (0.0, 0.0));
        // ∬|2u a| = a(a² + b²)、∬2u a = a(b² − a²)、像は [0, b²] × [0, a]
        s.areas_are([a * 5.0 * a * a, a * 3.0 * a * a, a * 4.0 * a * a]);
        s.has(0, "2 枚が 25%");
    }
    assert!(ask(&["F(u,v)=(u,v)"], &[], &format!("checks;{BOX};{BOX};0,0;0\nt=0,2pi\ny=x^(2)")).is_err());
}

#[test]
fn boundary_points_are_marked() {
    look("F(u,v)=(u^(2),v)", "-1<=x<=1,0<=y<=1", (1.0, 0.5)).has(3, "異なる点 2 個・重複度を足して 2。2 個は領域の縁の上");
}

#[test]
fn undecided_multiplicity_is_said() {
    // (u² + v³, u²): 初めの項が u² だけで共通の零点を持つ。積 4 は間違い（本当は 6）なので、言わない
    look("F(u,v)=(u^(2)+v^(3),u^(2))", DISC, (0.0, 0.0)).has(3, "重複度は決められません");
}

#[test]
fn the_picture_on_the_main_plane() {
    let args = format!("checksfrom;{BOX};{BOX};0.25,0.5;0\nt=0,2pi\n-1<=x<=1,0<=y<=1");
    let a = ask(&["F(u,v)=(u^(2),v)"], &[], &args).unwrap();
    assert!(a.head.contains("det DF = 0") && a.head.contains("戻る点"), "{}", a.head);
    // 小窓の絵: 枚数の色と、縁の線の名前
    let a = ask(&["F(u,v)=(u^(2),v)"], &[], &format!("checks;{BOX};{BOX};0.25,0.5;0\nt=0,2pi\n-1<=x<=2,0<=y<=1")).unwrap();
    for w in ["1 枚", "2 枚", "領域の縁の像（本当の縁）", "領域の縁の像（像の中）", "折り目の像（本当の縁）"] {
        assert!(a.head.contains(w), "{w}: {}", a.head);
    }
    let a = ask(&["f(z)=z^(2)+conj(z)"], &[], &format!("checks;{BOX};{BOX};0,0;1\nt=0,2pi\n{DISC}")).unwrap();
    assert!(a.head.contains("等角の破れ（紫が 0"), "{}", a.head);
}
