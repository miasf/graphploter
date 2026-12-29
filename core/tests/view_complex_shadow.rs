//! 複素数の関係式の実の切り口・実部への射影・虚部への射影・点の上の解（`core/src/complex_shadow.rs`）。答えは手計算。
//! $x=p+iq$ と置くと、実数の係数の 2 次式 $Q(Z)=c$ は $Q(p)-Q(q)=c$ と $B(p,q)=0$（B は対応する双線形形式）。

use graph_core::{definitions, view_answer, view_settings};

fn sheet(rows: &[&str], sliders: &[(&str, f64)], args: &str) -> Result<graph_core::views::Answer, String> {
    let rows: Vec<String> = rows.iter().map(|r| r.replace('{', "⦃").replace('}', "⦄")).collect();
    definitions(&rows.join("\n"));
    view_settings("");
    let names: Vec<&str> = sliders.iter().map(|s| s.0).collect();
    let values: Vec<f64> = sliders.iter().flat_map(|s| [s.1, 0.0]).collect();
    view_answer("complexshadow", args, &rows[0], &names.join(","), &values)
}

fn ask(row: &str, args: &str) -> String {
    sheet(&[row], &[], args).unwrap_or_else(|e| panic!("{row} / {args}: {e}")).head
}

fn error(row: &str, args: &str) -> String {
    sheet(&[row], &[], args).err().unwrap_or_else(|| panic!("{row}: 断るはず"))
}

/// `summary` の、鍵 `key` の JSON
fn section(head: &str, key: &str) -> String {
    let at = head.find(&format!("\"{key}\":{{")).unwrap_or_else(|| panic!("{key} が無い: {head}")) + key.len() + 3;
    let mut depth = 0;
    for (k, c) in head[at..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return head[at..at + k + 1].to_string();
        }
    }
    panic!("{head}")
}

/// 行の切り口・実部への射影・虚部への射影が、それぞれの文を含むか
fn says(row: &str, vars: &str, slice: &[&str], re: &[&str], im: &[&str]) {
    let head = ask(row, &format!("summary;{vars}"));
    for (key, all) in [("slice", slice), ("re", re), ("im", im)] {
        let own = section(&head, key);
        for t in all {
            assert!(own.contains(t), "{row} の {key} に「{t}」が無い: {own}");
        }
    }
}

fn over(row: &str, vars: &str, p: &str, all: &[&str]) {
    let own = ask(row, &format!("over;{vars};{p}"));
    for t in all {
        assert!(own.contains(t), "{row} の {p} の上に「{t}」が無い: {own}");
    }
}

fn under(row: &str, vars: &str, q: &str, all: &[&str]) {
    let own = ask(row, &format!("under;{vars};{q}"));
    for t in all {
        assert!(own.contains(t), "{row} の虚部 {q} の上に「{t}」が無い: {own}");
    }
}

const EMPTY: &str = "\"state\":\"empty\",\"exact\":true";
const UNKNOWN: &str = "\"state\":\"undecided\"";

/// 円 $x^2+y^2=4$: 切り口は円、影はその外側。中の点の上には解が無い
#[test]
fn a_complex_circle() {
    let r = "x^(2)+y^(2)=4";
    says(r, "", &["\"kind\":\"circle\"", "\"radius\":2", "\"center\":[0,0]"], &["\"state\":\"formula\"", "x^(2)+y^(2)>=4", "\"kind\":\"outside\"", "縁を含む", "半径 2"], &["\"kind\":\"whole\""]);
    // q = ±√(|p|²−4)/|p|·(−p₂, p₁)
    over(r, "", "3,0", &["\"count\":2", "\"dim\":0", "2 点: (0, −√5)、(0, √5)", "\"exact\":true"]);
    over(r, "", "2,0", &["\"count\":1", "1 点: (0, 0)"]);
    over(r, "", "1.2,1.6", &["\"count\":1"]);
    over(r, "", "sqrt(2),sqrt(2)", &["\"count\":1", "\"exact\":true"]);
    over(r, "", "1,1", &[EMPTY]);
    over(r, "", "1.999999,0", &[EMPTY]);
    over(r, "", "2.000001,0", &["\"count\":2"]);
    under(r, "", "0,0", &["\"kind\":\"circle\"", "\"radius\":2"]);
    // p ⊥ (0, √5)、|p|² = 9
    under(r, "", "0,sqrt(5)", &["2 点: (−3, 0)、(3, 0)"]);
}

/// 集合の書き方・名前を付けた集合・ほかの文字・倍した式・左右を入れ替えた式でも同じ
#[test]
fn the_same_circle_in_other_words() {
    for r in ["{(x,y)∣((x,y)∈ℂ^(2))∧(x^(2)+y^(2)=4)}", "A={(x,y)∣((x,y)∈ℂ^(2))∧(x^(2)+y^(2)=4)}", "3x^(2)+3y^(2)=12", "4-x^(2)=y^(2)", "i x^(2)+i y^(2)=4i", "x^(2)=(2-y)(2+y)", "conj(x)^(2)+conj(y)^(2)=4", "(x+i y)(x-i y)=4"] {
        says(r, "", &["\"kind\":\"circle\"", "\"radius\":2"], &["x^(2)+y^(2)>=4", "\"kind\":\"outside\""], &["\"kind\":\"whole\""]);
        over(r, "", "3,0", &["2 点: (0, −√5)、(0, √5)"]);
        over(r, "", "1,1", &[EMPTY]);
    }
    let r = "{(u,v)∣(u∈ℂ)∧(v∈ℂ)∧(u^(2)+v^(2)=4)}";
    says(r, "", &["\"kind\":\"circle\""], &["u^(2)+v^(2)>=4"], &[]);
    // 名前で使った集合・関数で書いた式・スライダーの半径
    let rows = ["(x,y)∈A", "A={(x,y)∣((x,y)∈ℂ^(2))∧(x^(2)+y^(2)=4)}"];
    assert!(sheet(&rows, &[], "summary;x,y").unwrap().head.contains("x^(2)+y^(2)>=4"));
    let rows = ["a^(2)=f(x,y)", "f(x,y)=x^(2)+y^(2)"];
    let head = sheet(&rows, &[("a", 1.5)], "summary;x,y").unwrap().head;
    assert!(section(&head, "slice").contains("\"radius\":1.5") && section(&head, "re").contains("4x^(2)+4y^(2)>=9"), "{head}");
}

/// 実部と虚部の 2 本の等式で書いた定義も、同じ答え
#[test]
fn written_out_real_and_imaginary_parts() {
    let r = "Re(x^(2)+y^(2))=4∧Im(x^(2)+y^(2))=0";
    says(r, "", &["\"kind\":\"circle\""], &["x^(2)+y^(2)>=4"], &["\"kind\":\"whole\""]);
    let r = "Re(x)^(2)-Im(x)^(2)+Re(y)^(2)-Im(y)^(2)=4, Re(x) Im(x)+Re(y) Im(y)=0";
    says(r, "", &["\"kind\":\"circle\""], &["x^(2)+y^(2)>=4"], &["\"kind\":\"whole\""]);
    over(r, "", "3,0", &["2 点: (0, −√5)、(0, √5)"]);
}

/// $2x^2+2y^2+2z^2=1$: 影は球の外側、外の点の上の解は p に垂直な円
#[test]
fn a_complex_sphere() {
    let r = "2x^(2)+2y^(2)+2z^(2)=1";
    says(r, "", &["\"kind\":\"sphere\"", "半径 √2/2"], &["2x^(2)+2y^(2)+2z^(2)>=1", "球の外側", "縁を含む"], &["\"kind\":\"whole\""]);
    // |p|² − 1/2 = 7/2
    over(r, "", "2,0,0", &["\"kind\":\"circle\"", "\"dim\":1", "\"center\":[0,0,0]", "\"radius2\":\"7/2\"", "半径 √14/2"]);
    over(r, "", "1,1,1", &["\"kind\":\"circle\"", "\"radius2\":\"5/2\""]);
    over(r, "", "1/2,1/2,0", &["1 点: (0, 0, 0)"]);
    over(r, "", "0.5,0.4,0", &[EMPTY]);
    over(r, "", "0,0,0", &[EMPTY]);
    // 円の面は p に垂直
    let own = ask(r, "over;;1,2,3");
    let axes: Vec<Vec<f64>> = own.split("\"direction\":[").skip(1).map(|t| t[..t.find(']').unwrap()].split(',').map(|v| v.parse().unwrap()).collect()).collect();
    assert_eq!(axes.len(), 2, "{own}");
    for a in &axes {
        assert!((a[0] + 2.0 * a[1] + 3.0 * a[2]).abs() < 1e-12 && (a.iter().map(|v| v * v).sum::<f64>() - 1.0).abs() < 1e-12, "{own}");
    }
}

/// ℂ³ の中で読んだ $x^2+y^2=4$ は円柱。z は自由なので、点の上の解は 2 本の直線
#[test]
fn a_cylinder_when_a_letter_is_free() {
    let r = "x^(2)+y^(2)=4";
    says(r, "x,y,z", &["\"kind\":\"cylinder\"", "半径 2"], &["x^(2)+y^(2)>=4", "円柱面の外側"], &["\"kind\":\"whole\""]);
    over(r, "x,y,z", "3,0,7", &["\"kind\":\"line\"", "\"count\":2", "平行な 2 本の直線", "\"directions\":[[0,0,1]]"]);
    over(r, "x,y,z", "0,0,7", &[EMPTY]);
    // p = 0 が影に入る x²+y²=−1 では、p = 0 の上は円柱
    over("x^(2)+y^(2)=-1", "x,y,z", "0,0,5", &["\"kind\":\"cylinder\"", "\"radius\":1"]);
}

/// $|x|^2+|y|^2=4$ は、切り口が同じでも、影は円板
#[test]
fn absolute_values_give_a_disk() {
    for r in ["abs(x)^(2)+abs(y)^(2)=4", "x conj(x)+y conj(y)=4", "@norm((x,y))=2", "sqrt(abs(x)^(2)+abs(y)^(2))=2", "Re(x)^(2)+Im(x)^(2)+Re(y)^(2)+Im(y)^(2)=4"] {
        says(r, "x,y", &["\"kind\":\"circle\"", "\"radius\":2"], &["x^(2)+y^(2)<=4", "\"kind\":\"disk\"", "縁を含む"], &["x^(2)+y^(2)<=4", "\"kind\":\"disk\""]);
        over(r, "x,y", "1,0", &["\"kind\":\"circle\"", "半径 √3"]);
        over(r, "x,y", "0,2", &["1 点: (0, 0)"]);
        over(r, "x,y", "3,0", &[EMPTY]);
    }
    let r = "x conj(x)+y conj(y)=2";
    says(r, "", &["半径 √2"], &["x^(2)+y^(2)<=2"], &["x^(2)+y^(2)<=2"]);
    // 内側・縁を含まない
    let r = "abs(x)^(2)+abs(y)^(2)<4";
    says(r, "", &["\"kind\":\"disk\"", "縁を含まない"], &["x^(2)+y^(2)<4", "縁を含まない"], &["x^(2)+y^(2)<4"]);
    over(r, "", "2,0", &[EMPTY]);
    over(r, "", "0,0", &["\"kind\":\"disk\"", "\"open\":true", "半径 2"]);
}

/// $x^2+y^2=-1$: 切り口は空、影は全体。虚部の長さは、どこでも 1 以上
#[test]
fn an_empty_slice_with_a_full_shadow() {
    says("x^(2)+y^(2)=-1", "", &[EMPTY], &["\"kind\":\"whole\""], &["x^(2)+y^(2)>=1", "\"kind\":\"outside\""]);
    over("x^(2)+y^(2)=-1", "", "0,0", &["\"kind\":\"circle\"", "\"radius\":1"]);
    // q = ±√(|p|²+1)·(単位ベクトル)
    over("x^(2)+y^(2)=-1", "", "sqrt(3),0", &["2 点: (0, −2)、(0, 2)"]);
    // 複素数でも空のもの・|x|² の和が負
    says("abs(x)^(2)+abs(y)^(2)=-1", "", &[EMPTY], &[EMPTY], &[EMPTY]);
    says("x^(2)+y^(2)=x^(2)+y^(2)+1", "x,y", &[EMPTY], &[EMPTY], &[EMPTY]);
}

/// 虚部の長さの条件 $\lVert q\rVert\le L$ で、影は円環・殻に。成分ごとの $|q_j|\le L$ とは別の形
#[test]
fn a_bound_on_the_imaginary_part() {
    let bound = |e: &str| format!("x^(2)+y^(2)=4, {e}");
    let l = [("L", 1.0)];
    for e in ["@norm((Im x, Im y))<=L", "@norm(Im(x,y))<=L", "sqrt(Im(x)^(2)+Im(y)^(2))<=L", "Im(x)^(2)+Im(y)^(2)<=L^(2)"] {
        let head = sheet(&[&bound(e)], &l, "summary;x,y").unwrap().head;
        let re = section(&head, "re");
        assert!(re.contains("\"kind\":\"annulus\"") && re.contains("内の半径 2（縁を含む）、外の半径 √5（縁を含む）"), "{e}: {re}");
        // 虚部への射影は円板 |q| ≤ 1
        assert!(section(&head, "im").contains("x^(2)+y^(2)<=1"), "{head}");
        assert!(section(&head, "slice").contains("\"radius\":2"), "{head}");
    }
    let rows = [bound("@norm(Im(x,y))<L")];
    assert!(section(&sheet(&[&rows[0]], &l, "summary").unwrap().head, "re").contains("外の半径 √5（縁を含まない）"));
    // L = 0 は円だけ、L < 0 は空
    assert!(section(&sheet(&[&bound("@norm(Im(x,y))<=L")], &[("L", 0.0)], "summary").unwrap().head, "re").contains("\"kind\":\"circle\""));
    assert!(section(&sheet(&[&bound("@norm(Im(x,y))<=L")], &[("L", -1.0)], "summary").unwrap().head, "re").contains("\"state\":\"empty\""));
    // 殻
    let r = "2x^(2)+2y^(2)+2z^(2)=1, @norm(Im(x,y,z))<=2";
    says(r, "", &["\"kind\":\"sphere\""], &["\"kind\":\"shell\"", "内の半径 √2/2", "外の半径 3√2/2"], &["x^(2)+y^(2)+z^(2)<=4"]);
    // 全体の長さ ‖(x,y)‖² = |p|²+|q|² ≤ 9 なら、|q|² = |p|²−4 なので 4 ≤ |p|² ≤ 13/2。虚部は |q|² ≤ 5/2
    says("x^(2)+y^(2)=4, @norm((x,y))<=3", "", &["\"kind\":\"circle\""], &["\"kind\":\"annulus\"", "内の半径 2", "外の半径 √26/2"], &["\"kind\":\"disk\"", "√10/2"]);
    // 虚部の長さが 1 以上: |p|² ≥ 5
    says("x^(2)+y^(2)=4, @norm(Im(x,y))>=1", "", &[EMPTY], &["x^(2)+y^(2)>=5"], &["x^(2)+y^(2)>=1"]);
    // 箱: p = (t, t) では q = ±√((2t²−4)/2)(−1, 1) なので、|q_j| ≤ 1 は t² ≤ 3（長さなら |p|² ≤ 5 で t² ≤ 5/2）
    let (ball, cube) = (bound("@norm(Im(x,y))<=1"), bound("abs(Im x)<=1, abs(Im y)<=1"));
    for (p, in_ball, in_cube) in [("1.6,1.6", false, true), ("1.5,1.5", true, true), ("1.74,1.74", false, false), ("2.2,0", true, true), ("2.3,0", false, false)] {
        for (r, inside) in [(&ball, in_ball), (&cube, in_cube)] {
            assert_eq!(sheet(&[r], &[], &format!("inside re;;{p}")).unwrap().data, [f32::from(u8::from(inside))], "{r} {p}");
            over(r, "", p, &[if inside { "\"count\":2" } else { EMPTY }]);
        }
    }
}

/// $\mathbb C^1$ の方程式の影は、点だけ
#[test]
fn one_letter_gives_only_points() {
    says("x^(2)=3", "", &["2 点: −√3、√3"], &["\"state\":\"points only\"", "2 点: −√3、√3"], &["\"state\":\"points only\"", "1 点: 0"]);
    says("x^(2)=-3", "", &[EMPTY], &["1 点: 0", "だけ"], &["2 点: −√3、√3"]);
    // x²+2x+5 = 0 は −1±2i
    says("{x∣(x∈ℂ)∧(x^(2)+2x+5=0)}", "", &[EMPTY], &["1 点: −1"], &["2 点: −2、2"]);
    // x³ = 1 は 1 と −1/2 ± (√3/2)i
    says("x^(3)=1", "", &["1 点: 1"], &["2 点: −1/2、1"], &["3 点: −√3/2、0、√3/2"]);
    // x⁴ = −4 は ±1±i
    says("x^(4)=-4", "", &[EMPTY], &["2 点: −1、1"], &["2 点: −1、1"]);
    over("x^(4)=-4", "", "1", &["2 点: −1、1"]);
    over("x^(4)=-4", "", "0", &[EMPTY]);
    // x³ = 2 の実部は 2^{1/3} と −2^{1/3}/2
    says("x^(3)=2", "", &["\"count\":1", "1.259921"], &["\"count\":2", "−0.629961", "1.259921"], &["\"count\":3", "1.091124"]);
    // 1 次の複素数の係数: x = 1+2i
    says("(1+i)x=-1+3i", "", &[EMPTY], &["1 点: 1"], &["1 点: 2"]);
    // 不等式は面
    says("abs(x-1)<=2", "", &["区間 [−1, 3]"], &["\"kind\":\"interval\"", "区間 [−1, 3]"], &["区間 [−2, 2]"]);
    says("abs(x-1)<2", "", &["区間 (−1, 3)"], &["区間 (−1, 3)"], &["区間 (−2, 2)"]);
    says("abs(x-1)>=2", "", &["区間 (−1, 3) の外側"], &["\"kind\":\"whole\""], &["\"kind\":\"whole\""]);
    // x⁵−x+1 = 0 は、実数の解が 1 つと、共役な 2 組
    says("x^(5)-x+1=0", "", &["\"count\":1", "−1.167304"], &["\"count\":3", "−0.181232", "0.764884"], &["\"count\":5", "1.083954", "0.352472"]);
}

/// $xy=1$: 実部の積は 0 < p₁p₂ ≤ 1 か、原点（x = i, y = −i）。軸の上のほかの点には無い
#[test]
fn a_product_is_one() {
    for r in ["x y=1", "y=1/x", "x=1/y"] {
        says(r, "x,y", &["\"kind\":\"hyperbola\""], &["\"state\":\"formula\""], &[]);
        over(r, "x,y", "0,0", &["\"kind\":\"hyperbola\""]);
        // q = t(p₁, −p₂)、t² = (1−p₁p₂)/(p₁p₂)
        over(r, "x,y", "1/2,1", &["2 点: (−1/2, 1)、(1/2, −1)"]);
        over(r, "x,y", "1,1", &["1 点: (0, 0)"]);
        for p in ["2,1", "1,0", "0,3", "-1,1"] {
            over(r, "x,y", p, &[EMPTY]);
        }
        let data = sheet(&[r], &[], "inside re;x,y;0,0,0.5,1,1,1,2,1,1,0,0,3,-1,1,-1,-1").unwrap().data;
        assert_eq!(data, [1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0], "{r}");
        assert!(ask(r, "summary;x,y").contains("x y>=-1"));
        // 虚部: q₁q₂ < 0 なら p₁p₂ = 1 + q₁q₂ … −1 ≤ q₁q₂ < 0 か原点
        let data = sheet(&[r], &[], "inside im;x,y;0,0,1,-1,1,-2,1,1,1,0").unwrap().data;
        assert_eq!(data, [1.0, 1.0, 0.0, 0.0, 0.0], "{r}");
    }
    // 分母が消える形: y(x−1) = x−1 と y = (x−1)/(x−1) は、x = 1 の所が違う
    over("y=(x-1)/(x-1)", "x,y", "1,1", &["\"kind\":\"line\"", "一部"]);
    over("y(x-1)=x-1", "x,y", "1,5", &["\"kind\":\"line\""]);
    over("y=(x-1)/(x-1)", "x,y", "1,5", &[EMPTY]);
}

/// $y=x^2$: p₂ = p₁²−q₁²、q₂ = 2p₁q₁。影は放物線の下側
#[test]
fn a_parabola() {
    let r = "y=x^(2)";
    says(r, "", &["\"kind\":\"parabola\""], &["x^(2)-y>=0", "放物線"], &["\"state\":\"formula\""]);
    over(r, "", "1,0", &["2 点: (−1, −2)、(1, 2)"]);
    over(r, "", "0,-1", &["2 点: (−1, 0)、(1, 0)"]);
    over(r, "", "1,1", &["1 点: (0, 0)"]);
    over(r, "", "1,2", &[EMPTY]);
    // 虚部: q₁ ≠ 0 なら p₁ = q₂/2q₁。q₁ = 0 なら q₂ = 0
    let data = sheet(&[r], &[], "inside im;;1,5,0,0,0,1").unwrap().data;
    assert_eq!(data, [1.0, 1.0, 0.0]);
    under(r, "", "1,2", &["1 点: (1, 0)"]);
    under(r, "", "0,0", &["\"kind\":\"parabola\""]);
}

/// $z^3=x+y$: 決めた p の上は $3p_3q_3^2=p_3^3-p_1-p_2$、$q_1+q_2=3p_3^2q_3-q_3^3$ の直線
#[test]
fn a_cubic_surface() {
    let r = "z^(3)=x+y";
    says(r, "", &["\"dim\":2"], &["\"state\":\"formula\""], &["\"state\":\"formula\""]);
    // p = (1, 0, 1): q₃ = 0、q₁+q₂ = 0
    over(r, "", "1,0,1", &["\"kind\":\"line\"", "\"count\":1"]);
    // p = (−1, −1, 1): 3q₃² = 3 → q₃ = ±1、q₁+q₂ = ±2
    over(r, "", "-1,-1,1", &["\"kind\":\"line\"", "\"count\":2", "平行な 2 本の直線", "[-1,-1,-1]", "[1,1,1]"]);
    over(r, "", "2,0,1", &[EMPTY]);
    over(r, "", "2,0,-1", &["\"count\":2"]);
    over(r, "", "1,0,0", &[EMPTY]);
    // p₃ = 0, p₁+p₂ = 0: q₃ は自由
    over(r, "", "1,-1,0", &["\"kind\":\"surface\"", "\"dim\":2"]);
    let data = sheet(&[r], &[], "inside re;;1,0,1,-1,-1,1,2,0,1,2,0,-1,1,0,0,1,-1,0").unwrap().data;
    assert_eq!(data, [1.0, 1.0, 0.0, 1.0, 0.0, 1.0]);
}

/// 自分の例: 符号の混ざった 2 次式・ずれた中心・文字の積・放物面・1 次式
#[test]
fn other_quadrics() {
    // x²−y² = 1（xy = 1 を 45° 回したもの）: 0 < p₁²−p₂² ≤ 1 か原点
    let r = "x^(2)-y^(2)=1";
    let data = sheet(&[r], &[], "inside re;;0,0,1,0,2,0,0.5,0,1,1,0,1").unwrap().data;
    assert_eq!(data, [1.0, 1.0, 0.0, 1.0, 0.0, 0.0]);
    // 一葉双曲面 x²+y²−z² = 1: 影は p₁²+p₂² > p₃² か原点
    let r = "x^(2)+y^(2)-z^(2)=1";
    says(r, "", &["one-sheeted"], &["x^(2)+y^(2)-z^(2)>0"], &[]);
    over(r, "", "0,0,0", &["two-sheeted"]);
    over(r, "", "0,0,1", &[EMPTY]);
    over(r, "", "1,0,1", &[EMPTY]);
    over(r, "", "2,0,1", &["\"found\""]);
    // 中心 (1, −2)、半径 3
    says("(x-1)^(2)+(y+2)^(2)=9", "", &["\"center\":[1,-2]", "\"radius\":3"], &["中心 (1, −2)", "半径 3", "円の外側"], &["\"kind\":\"whole\""]);
    // 楕円 x²+4y² = 4: q = ±√(f/h)(−4p₂, p₁)
    says("x^(2)+4y^(2)=4", "", &["\"kind\":\"ellipse\"", "半軸"], &["x^(2)+4y^(2)>=4", "楕円の外側"], &["\"kind\":\"whole\""]);
    over("x^(2)+4y^(2)=4", "", "0,2", &["2 点: (−2√3, 0)、(2√3, 0)"]);
    // 複素数の直線 y = ix: p₂ = −q₁、q₂ = p₁。影は両方とも全体、点の上の解は 1 点
    says("y=i x", "", &["1 点: (0, 0)"], &["\"kind\":\"whole\""], &["\"kind\":\"whole\""]);
    over("y=i x", "", "2,3", &["1 点: (−3, 2)"]);
    // 実数の係数の直線は、影も直線
    says("x+2y=3", "", &["\"kind\":\"line\""], &["x+2y=3", "\"kind\":\"line\""], &["x+2y=0", "\"kind\":\"line\""]);
    // x²+y² = 0 は 2 本の複素数の直線。影は全体で、原点の上は 1 点だけ
    says("x^(2)+y^(2)=0", "", &["1 点: (0, 0)"], &["\"kind\":\"whole\""], &["\"kind\":\"whole\""]);
    over("x^(2)+y^(2)=0", "", "1,2", &["2 点: (−2, 1)、(2, −1)"]);
    over("x^(2)+y^(2)=0", "", "0,0", &["1 点: (0, 0)"]);
    // ℂ⁴ の球
    says("x^(2)+y^(2)+z^(2)+w^(2)=1", "", &["3 次元の球面"], &["x^(2)+y^(2)+z^(2)+w^(2)>=1"], &["\"kind\":\"whole\""]);
    over("x^(2)+y^(2)+z^(2)+w^(2)=1", "", "2,0,0,0", &["\"kind\":\"sphere\"", "\"dim\":2", "半径 √3"]);
}

/// 自分の例: 絶対値・共役・領域・条件の組
#[test]
fn other_relations() {
    // |x| = 1, |y| = 2（トーラス）: 影は長方形、点の上は 4 点
    let r = "abs(x)=1, abs(y)=2";
    says(r, "", &["4 点"], &["x^(2)<=1", "y^(2)<=4"], &["x^(2)<=1"]);
    over(r, "", "0,0", &["4 点: (−1, −2)、(−1, 2)、(1, −2)、(1, 2)"]);
    over(r, "", "1,0", &["2 点: (0, −2)、(0, 2)"]);
    over(r, "", "2,0", &[EMPTY]);
    // y = |x|: y は 0 以上の実数、p₂ ≥ |p₁|
    let r = "y=abs(x)";
    let data = sheet(&[r], &[], "inside re;;1,2,1,1,1,0,1,-2,-3,3").unwrap().data;
    assert_eq!(data, [1.0, 1.0, 0.0, 0.0, 1.0]);
    // x x̄ + y = 3: q₂ = 0、p₂ = 3−p₁²−q₁²
    says("x conj(x)+y=3", "", &["\"kind\":\"parabola\""], &["放物線の内側"], &["y=0", "\"kind\":\"line\""]);
    // 実数に限った文字: y ∈ ℝ なら p₂² = 4 − p₁² + q₁²、p₁q₁ = 0
    let r = "{(x,y)∣(x∈ℂ)∧(y∈ℝ)∧(x^(2)+y^(2)=4)}";
    over(r, "", "0,3", &["2 点: (−√5, 0)、(√5, 0)"]);
    over(r, "", "1,3", &[EMPTY]);
    // 上半平面
    says("Im x>0", "", &[EMPTY], &["\"kind\":\"whole\""], &["\"half-"]);
    // または: 2 本の直線
    let r = "x=1∨y=1";
    let data = sheet(&[r], &[], "inside re;;1,5,7,1,0,0").unwrap().data;
    assert_eq!(data, [1.0, 1.0, 0.0]);
    // 2 本の連立 x+y = 3, xy = 1+… : x = 1+i, y = 2−i なら xy = 3+i
    let r = "x+y=3, x y=3+i";
    over(r, "", "1,2", &["1 点: (1, −1)"]);
    over(r, "", "2,1", &["1 点: (−1, 1)"]);
    over(r, "", "0,3", &[EMPTY]);
    says(r, "", &[EMPTY], &["2 点: (1, 2)、(2, 1)"], &["2 点: (−1, 1)、(1, −1)"]);
}

/// 影が帯のもの・いくつもの図形・積 = 0
#[test]
fn strips_and_unions() {
    // |x+y| = 1: 影は帯 |p₁+p₂| ≤ 1（全体ではない）
    let r = "abs(x+y)=1";
    says(r, "", &["平行な 2 本の直線"], &["\"kind\":\"strip\"", "帯"], &["\"kind\":\"strip\""]);
    assert_eq!(sheet(&[r], &[], "inside re;;0,0,0.5,0.5,1,1,5,-5").unwrap().data, [1.0, 1.0, 0.0, 1.0]);
    says("abs(x+y)=1", "x,y,z", &[], &["\"kind\":\"slab\""], &[]);
    // 球面と 3 つの座標平面: 切り口は 3 つの円
    let r = "x^(2)+y^(2)+z^(2)=1, x y z=0";
    let slice = section(&ask(r, "summary"), "slice");
    assert_eq!(slice.matches("\"kind\":\"circle\"").count(), 3, "{slice}");
    // x = 0 の分の影は p₁ = 0 と p₂²+p₃² ≥ 1
    assert_eq!(sheet(&[r], &[], "inside re;;0,1,0,0,2,3,0,0.5,0.5,1,1,1").unwrap().data, [1.0, 1.0, 0.0, 0.0]);
    // (x−1)y = 0 は、x = 1 か y = 0
    for r in ["(x-1)y=0", "0=y(x-1)", "x y=y", "-(x-1)^(2) y^(3)=0"] {
        assert_eq!(sheet(&[r], &[], "inside re;x,y;1,5,7,0,3,3").unwrap().data[..2], [1.0, 1.0], "{r}");
        over(r, "x,y", "1,5", &["\"kind\":\"line\"", "\"count\":1"]);
        over(r, "x,y", "3,3", &[EMPTY]);
    }
    // 分母のある積は、値の無い所を解にしない: x/y = 0 は x = 0 かつ y ≠ 0
    over("x(1/y)=0", "", "0,0", &["一部"]);
    over("x(1/y)=0", "", "0,2", &["\"kind\":\"line\""]);
    over("x(1/y)=0", "", "1,2", &[EMPTY]);
}

/// 式にした影と、点ごとの厳密な解の有無が、格子のどの点でも合う（影の道と解の道は別の計算）
#[test]
fn shadows_agree_with_the_points() {
    let rows = [
        ("x^(2)+y^(2)=4", 2),
        ("x^(2)+y^(2)=-1", 2),
        ("x y=1", 2),
        ("x y=-2", 2),
        ("x^(2)+3x y+y^(2)=1", 2),
        ("x^(2)-2x y+y^(2)+x=1", 2),
        ("y=x^(2)", 2),
        ("x^(2)+4y^(2)=4, @norm(Im(x,y))<=1", 2),
        ("x y=1, @norm(Im(x,y))<=1", 2),
        ("x y=1, @norm(Im(x,y))<1", 2),
        ("y=x^(2), @norm(Im(x,y))<=1", 2),
        ("x^(2)-y^(2)=1, abs(Im x)<=1, abs(Im y)<=1/2", 2),
        ("x conj(x)+y=3", 2),
        ("abs(x)^(2)=abs(y)^(2)+1", 2),
        ("abs(x)=abs(y-1)", 2),
        ("abs(x)^(2)+y^(2)=1", 2),
        ("abs(x)=1, abs(y)=2", 2),
        ("y=abs(x)", 2),
        ("x^(2)+y^(2)=4∨x y=1", 2),
        ("x^(3)=y", 2),
        ("x^(2)+y^(2)-z^(2)=1", 3),
        ("x^(2)+y^(2)-z^(2)=-1", 3),
        ("x y=z", 3),
        ("x^(2)+y^(2)+4z^(2)=4, @norm(Im(x,y,z))<=1", 3),
        ("x^(2)+y^(2)-z^(2)=1, @norm(Im(x,y,z))<=1", 3),
        ("x^(2)-y=1, @norm(Im(x,y,z))<=1", 3),
        ("z^(3)=x+y", 3),
        ("x+y+z=1, x^(2)+y^(2)+z^(2)=1", 3),
    ];
    let grid2 = ["-2", "-1", "-0.5", "0", "0.6", "1", "2.1"];
    let grid3 = ["-1", "0", "0.5", "2"];
    for (r, n) in rows {
        let names = ["x", "y", "z"][..n].join(",");
        let grid: &[&str] = if n == 2 { &grid2 } else { &grid3 };
        let mut points: Vec<Vec<&str>> = vec![vec![]];
        for _ in 0..n {
            points = points.iter().flat_map(|p| grid.iter().map(move |v| p.iter().copied().chain([*v]).collect())).collect();
        }
        for (side, job) in [("re", "over"), ("im", "under")] {
            let all: Vec<String> = points.iter().map(|p| p.join(",")).collect();
            let a = sheet(&[r], &[], &format!("inside {side};{names};{}", all.join(","))).unwrap();
            let formula = a.head.contains("\"formula\":true");
            assert!(formula || side == "im", "{r}: 実部への射影が式になりません");
            if !formula {
                continue;
            }
            for (p, inside) in all.iter().zip(&a.data) {
                let own = ask(r, &format!("{job};{names};{p}"));
                assert!(!own.contains(UNKNOWN), "{r} {job} {p}: {own}");
                assert_eq!(*inside == 1.0, own.contains("\"state\":\"found\""), "{r} {job} {p}: {own}");
            }
        }
    }
}

/// 式にできない影は、点ごとに決める。4 次の曲線でも、空と決まるのは厳密に決めたときだけ
#[test]
fn quartics_point_by_point() {
    // x⁴+y⁴ = 1: 実の切り口の点 (1, 0) と、(0,0) の上: q₁⁴+q₂⁴ = 1 の曲線
    let r = "x^(4)+y^(4)=1";
    let own = ask(r, "over;;0,0");
    assert!(own.contains("\"state\":\"found\"") && own.contains("\"dim\":1"), "{own}");
    over(r, "", "1,0", &["\"found\""]);
    // y = 0 の上: p₂ = q₂ = 0 なら x⁴ = 1、x = ±1・±i だが、q₂ ≠ 0 でも y⁴ = q₂⁴ は実数。p = (2, 0): x⁴ の虚部 4·2·q(4−q²) = 0、
    // q₁ = 0 なら q₂⁴ = −15 で無し、q₁ = ±2 なら x⁴ = −64、q₂⁴ = 65 で 4 点
    over(r, "", "2,0", &["\"count\":4", "\"exact\":true"]);
    // 3 文字の 3 次・4 次: x³+y³+z³ = 1 の (2,1,1) の上は 6q₁²+3q₂²+3q₃² = 9 と 3 次の曲面の交わる曲線（q → −q で値の符号が変わるので、必ずある）
    over("x^(3)+y^(3)+z^(3)=1", "", "2,1,1", &["\"found\"", "\"exact\":true", "\"dim\":1"]);
    over("x^(4)+y^(4)+z^(4)=1", "", "0,0,0", &["\"found\"", "\"exact\":true", "\"dim\":2"]);
    // Σp³ < 1 なら Σ3pq² = Σp³−1 < 0 で、p > 0 では無い
    over("x^(3)+y^(3)+z^(3)=1", "", "0.3,0.4,0.2", &[EMPTY]);
    // 影の答えは、式か「点ごと」。空・全体と言い切らない
    let re = section(&ask(r, "summary"), "re");
    assert!(re.contains("\"pointwise\"") || re.contains("\"formula\""), "{re}");
    // 係数が平方根で書けない式は、近似と書く
    over("x^(2)+y^(2)=pi", "", "1,0", &["\"exact\":false", "近似"]);
    over("x^(2)+y^(2)=sqrt(2)", "", "2^(1/4),0", &["\"exact\":false"]);
}

/// 読めない形・足りない引数は、理由を書いて断る（空と言わない）
#[test]
fn refusals_say_why() {
    assert!(error("sin(x)+y=1", "summary").contains("多項式"));
    assert!(error("abs(x)+abs(y)=1", "summary").contains("2 乗"));
    assert!(error("x<y", "summary").contains("実数の式だけ"));
    assert!(error("x^(2)+y^(2)=4", "over;;1").contains("2 個"));
    assert!(error("x^(2)+y^(2)=4", "over;;1,x").contains("数"));
    assert!(error("{(x,y)∣(x∈ℤ)∧(y∈ℂ)∧(x=y)}", "summary").contains("集合"));
    assert!(error("x^(n)=1", "summary;x").contains("指数") || error("x^(n)=1", "summary;x").contains("n"));
    // 宣言で実の座標に書き直された行は、元の文をもらう
    let rows = ["x^(2)+y^(2)=4", "(x,y)∈ℂ^(2)"];
    assert!(sheet(&rows, &[], "summary").unwrap_err().contains("宣言"));
    let head = sheet(&rows, &[], "summary;x,y;;x^(2)+y^(2)=4").unwrap().head;
    assert!(section(&head, "re").contains("x^(2)+y^(2)>=4"), "{head}");
}
