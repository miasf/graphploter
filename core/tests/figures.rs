//! 図形の書き方（core/src/textbook/figures.rs）: 線分の長さ AB・三角形・合同・相似・垂直・平行・比
#[path = "common/view.rs"]
mod view;

use view::Sheet;

const RIGHT: [&str; 6] = ["A=(0,0)", "B=(4,0)", "C=(0,3)", "D=(6,1)", "E=(6,9)", "F=(12,1)"];

fn says(points: &[&str], row: &str) -> String {
    let mut rows = points.to_vec();
    rows.push(row);
    match Sheet::new(&rows).read(points.len()) {
        Ok(l) => l.kind.to_string(),
        Err(e) => format!("誤り: {e}"),
    }
}

fn check(points: &[&str], yes: &[&str], no: &[&str]) {
    let mut bad = Vec::new();
    for (rows, want) in [(yes, "真"), (no, "偽")] {
        for row in rows {
            let k = says(points, row);
            if !k.contains(&format!("（{want}）")) {
                bad.push(format!("{row} は{want}のはず: {k}"));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// 並べて書いた AB は、2 点の間の長さ（A·B は内積のまま）
#[test]
fn length_of_a_segment() {
    check(
        &["A=(1,2)", "B=(4,6)"],
        &["AB=5", "abs(AB)=5", "conj(AB)=5", "BA=5", "AB^(2)+3=28", "2AB=10", "((AB)/(2))=2.5", "A*B=16", "OA=sqrt(5)"],
        &["AB=16", "abs(AB)=16", "conj(AB)=4", "AB^(2)=5", "A*B=5"],
    );
    check(&["A=(1,0,0)", "B=(0,2,2)"], &["AB=3"], &["AB=0"]);
}

/// 点から作った点・三平方の定理・比
#[test]
fn lengths_together() {
    check(&RIGHT, &["AB^(2)+AC^(2)=BC^(2)", "AB:AC=4:3", "AB:AC:BC=4:3:5", "AB+AC>BC"], &["AB^(2)+BC^(2)=AC^(2)", "AB:AC=3:4", "AB:AC:BC=4:3:6"]);
    check(&["A=(0,0)", "B=(4,0)", "M=((A+B)/(2))"], &["AM=MB", "AM=2"], &["AM=AB"]);
}

/// 垂直・平行（上の線・矢印つきでも）と、矢印の内積
#[test]
fn directions() {
    check(
        &["A=(0,0)", "B=(4,0)", "C=(0,3)", "D=(1,3)"],
        &["AB⟂AC", "conj(AB)⟂conj(AC)", "{vec_AB} ⟂ {vec_AC}", "AB∥CD", "{vec_AB} ∥ {vec_CD}", "{vec_AB}*{vec_AC}=0", "{vec_BC}=(-4,3)", "{vec_OC}=(0,3)"],
        &["AB⟂BC", "{vec_AB} ⟂ {vec_BC}", "AB∥AC", "{vec_AB} ∥ {vec_AC}", "{vec_AB}*{vec_BC}=0", "{vec_BC}=(4,-3)"],
    );
}

/// 三角形は、対応する順に書いた辺で比べる。式の中では面積
#[test]
fn triangles() {
    // △DEF は 8・6・10 の直角三角形（直角は D）
    check(
        &RIGHT,
        &["△ABC∼△DEF", "△ABC=6", "△DEF=4△ABC", "△ABC≅△ABC"],
        &["△ABC∼△DFE", "△ABC≅△DEF", "△ABC=12", "△ABC∼△BAC"],
    );
    check(&["A=(1,0,0)", "B=(0,1,0)", "C=(0,0,1)"], &["△ABC=((sqrt(3))/(2))"], &["△ABC=1"]);
}

/// 点でない名前の積は、今までどおり
#[test]
fn products_stay() {
    let k = Sheet::new(&["AB=15"]).param("A", 5.0).param("B", 3.0).read(0).unwrap().kind.to_string();
    assert!(k.contains("（真）"), "{k}");
    let k = says(&["A=⟦1,2;3,4⟧", "B=⟦0,1;1,0⟧"], "AB=BA");
    assert!(!k.contains("（真）"), "{k}");
}

/// 1 行だけの三角形・線分は、図
#[test]
fn drawn() {
    let mut rows = RIGHT.to_vec();
    rows.extend(["△ABC", "conj(AB)"]);
    let s = Sheet::new(&rows);
    for k in [6, 7] {
        let l = s.read(k).unwrap_or_else(|e| panic!("{}: {e}", rows[k]));
        assert!(!l.kind.is_empty(), "{}", rows[k]);
    }
}

/// 短い書き方と、定義のままの書き方で、同じ答え
#[test]
fn same_as_the_definitions() {
    check(
        &RIGHT,
        &[
            "BC=@norm(C-B)",
            "BC=sqrt((C-B)*(C-B))",
            "BC=sqrt((4-0)^(2)+(0-3)^(2))",
            "(B-A)*(C-A)=0",
            "((DE)/(AB))=((EF)/(BC))",
            "((EF)/(BC))=((FD)/(CA))",
            "△ABC=((1)/(2))*AB*AC",
            "@exists(k∈(0,∞)) DE=kAB∧EF=kBC∧FD=kCA",
            "AB⟂AC⇔(B-A)*(C-A)=0",
            "conj(AB)=⦃(1-t)A+tB∣0<=t<=1⦄",
            "(1,1)∈△ABC",
        ],
        &["BC=@norm(B-A)", "(B-A)*(C-B)=0", "((DE)/(AB))=((EF)/(CA))", "△ABC=AB*AC", "@exists(k∈(0,∞)) DE=kAB∧EF=kBC∧FD=kAB", "AB⟂BC⇔(B-A)*(C-A)=0", "conj(AB)=⦃(1-t)A+tC∣0<=t<=1⦄", "(3,3)∈△ABC"],
    );
}

/// 角の大きさ。度（90°）でも弧度でも
#[test]
fn angles_in_degrees() {
    check(
        &["A=(0,0)", "B=(4,0)", "C=(0,3)", "D=(2,2)"],
        &["@angle(B,A,C) =90^(°)", "@angle(B,A,C) =((pi)/(2))", "@angle(B,A,D) =45^(°)"],
        &["@angle(B,A,C) =60^(°)", "@angle(B,A,D) =((pi)/(3))"],
    );
}

/// 頂点だけの角 ∠A は、決めた点が 3 つのときの三角形の内角。4 つ以上なら、どの角か分からないと言う
#[test]
fn angles_named_by_a_corner() {
    check(
        &["A=(0,0)", "B=(4,0)", "C=(0,3)"],
        &["@angle A=90^(°)", "@angle (A)=((pi)/(2))", "@angle A+ @angle B+ @angle C= pi", "cos @angle B=((4)/(5))"],
        &["@angle A=60^(°)", "@angle B= @angle C", "cos @angle C=((4)/(5))"],
    );
    let four = ["A=(0,0)", "B=(4,0)", "C=(0,3)", "D=(1,1)"];
    assert!(says(&four, "@angle A=90^(°)").contains("3 つの点で書いてください"));
}
