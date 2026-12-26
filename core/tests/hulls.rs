//! 点の族を結ぶ折れ線 $\bigcup_j[p_j,p_{j+1}]$・有限個の点の凸包とその合併（`textbook/hulls.rs`・`views/hulls.rs`）。
//! 頂点・辺の数と穴の数は手計算。
//!
//! 行は計算エンジンの文。`定義 ; 定義 ; 見る行`（`a=2` の形はスライダー）
#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use graph_core::scene::Scene;
use sets::Sets;

fn ctx(text: &str) -> (Sets, String) {
    let mut parts: Vec<&str> = text.split(" ; ").collect();
    let row = parts.pop().unwrap().to_string();
    let c = parts.into_iter().fold(Sets::new(), |c, p| match p.split_once('=').and_then(|(n, v)| Some((n.trim(), v.trim().parse::<f64>().ok()?))) {
        Some((n, v)) => c.slider(n, v),
        None => c.def(p),
    });
    (c, row)
}

fn scene(text: &str) -> Result<Scene, String> {
    let (c, row) = ctx(text);
    match c.plot(&row)? {
        Plot::Scene(s) => Ok(*s),
        _ => Err(format!("図でない: {}", c.read(&row)?)),
    }
}

/// 図の注に、書いた言葉が全部入っているか
#[track_caller]
fn says(rows: &[(&str, &[&str])]) {
    let mut wrong = Vec::new();
    for (row, words) in rows {
        let got = scene(row).map(|s| format!("{} ／ {}", s.kind, s.notes.join(" ／ "))).unwrap_or_else(|e| format!("誤り: {e}"));
        for w in *words {
            if !got.contains(w) {
                wrong.push(format!("{row}\n    「{w}」のはずが {got}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} 件:\n{}", wrong.len(), wrong.join("\n"));
}

#[track_caller]
fn refused(rows: &[(&str, &str)]) {
    let wrong: Vec<String> = rows.iter().map(|(r, w)| (r, w, ctx(r))).map(|(r, w, (c, row))| (r, w, c.read(&row))).filter(|(_, w, g)| !g.as_ref().is_err_and(|e| e.contains(*w))).map(|(r, w, g)| format!("{r}\n    「{w}」のはずが {g:?}")).collect();
    assert!(wrong.is_empty(), "{} 件:\n{}", wrong.len(), wrong.join("\n"));
}

/// 五角形の頂点 q_0, …, q_5 = q_0
const Q: &str = "m=5 ; q_(j)=( cos (2 pi j/m), sin (2 pi j/m)),0<=j<=m";

#[test]
fn a_polyline_through_a_family_of_points() {
    let q = |row: &str| format!("{Q} ; {row}");
    says(&[
        (&q("C=⦃x∣@bigcup(j; 0<=j<=m-1) (q_(j)<=x<=q_(j+1))⦄"), &["折れ線・凸包の合併", "頂点 5・辺 5", "V − E = 0", "つながった部分 1 個", "穴（1 次の輪）1 個"]),
        // 閉じない折れ線・離れた線分
        (&q("L=⦃x∣@bigcup(k; 0<=k<=3) (q_(k)<=x<=q_(k+1))⦄"), &["頂点 5・辺 4", "V − E = 1", "穴（1 次の輪）0 個"]),
        ("r_(i)=(i,0),1<=i<=6 ; @bigcup(j; 1<=j<=3) {conv} (r_(2j-1),r_(2j))", &["頂点 6・辺 3", "つながった部分 3 個"]),
        // 範囲を書かない ⋃_j は、使う点が全部そろう番号
        (&q("C=⦃x∣@bigcup(j; ⊤) (q_(j)<=x<=q_(j+1))⦄"), &["頂点 5・辺 5", "V − E = 0"]),
        // 星形は、辺が途中で交わる
        ("m=5 ; s_(j)=( cos (4 pi j/m), sin (4 pi j/m)),0<=j<=m ; @bigcup(j; 0<=j<=m-1) {conv} (s_(j),s_(j+1))", &["頂点 5・辺 5", "途中で交わる"]),
        ("p=(0,0) ; q=(1,0) ; r=(1,1) ; [p,q]∪[q,r]", &["頂点 3・辺 2"]),
        // 多角形として決めた三角形と、線分の合併
        ("p=(0,0) ; q=(1,0) ; r=(0,1) ; s=(-1,0) ; T={conv} (p,q,r) ; T∪[p,s]", &["頂点 4・辺 4・三角形 1", "穴（1 次の輪）0 個"]),
    ]);
}

/// 扇形に三角形を足していくと、穴が 1 つずつ減る（m = 5: K_k の穴は 5 − k 個、オイラー標数は 1 − 5 + k）
#[test]
fn filling_a_wheel_removes_one_hole_at_a_time() {
    for k in 0..=5 {
        let row = format!("k={k} ; {Q} ; C=⦃x∣@bigcup(j; 0<=j<=m-1) (q_(j)<=x<=q_(j+1))⦄ ; W_(k)=C∪ @bigcup(j; 0<=j<=m-1) [0,q_(j)]∪ @bigcup(j; 0<=j<=k-1) {{conv}} (0,q_(j),q_(j+1))");
        let holes = format!("穴（1 次の輪）{} 個", 5 - k);
        let euler = format!("= {}", k - 4);
        says(&[(&row, &[&holes, &euler, &format!("図は k = {k}")])]);
    }
    // 番号を付けて、ほかの行で使う。スライダーが無ければ、図は出ず、そう言う
    let w = format!("{Q} ; W_(k)=@bigcup(j; 0<=j<=m-1) [0,q_(j)]∪ @bigcup(j; 0<=j<=k-1) {{conv}} (0,q_(j),q_(j+1))");
    says(&[(&w, &["k のスライダーを足すと"]), (&format!("{w} ; W_(2)"), &["頂点 6・辺 7・三角形 2", "穴（1 次の輪）0 個"])]);
}

/// 両端が数の族は、今までの数直線の区間
#[test]
fn intervals_of_numbers_stay_intervals() {
    let c = Sets::new().def("a_(j)=j^2,1<=j<=4").def("S=⦃x∣@bigcup(j; 1<=j<=2) (a_(j)<=x<=a_(j)+1)⦄");
    assert_eq!(c.inside("S", &[0.5, 1.5, 3.0, 4.5, 6.0]), [false, true, false, true, false]);
    let kind = c.read("S").unwrap();
    assert!(!kind.contains("折れ線"), "{kind}");
}

/// 平面の凸包は、今までの多角形（所属も読める）。点の書き方のどれでも同じ
#[test]
fn plane_hulls_are_the_same_polygon_however_the_points_are_written() {
    // 1 行ずつ決めた点でも
    let (c, _) = ctx("p_1=(0,0) ; p_2=(2,0) ; p_3=(0,2) ; H={conv} ⦃p_(j)∣1<=j<=3⦄ ; H");
    assert_eq!(c.inside("H", &[(0.5, 0.5), (1.5, 1.5)]), [true, false]);
    let p = "n=5 ; p_(j)=(j,(j-3)^2),1<=j<=n";
    for row in ["{conv} (p_1,p_2,p_3,p_4,p_5)", "{conv} (p_1,…,p_(n))", "{conv} (p_1,p_2,…,p_(n))", "{conv} ⦃p_(j)∣1<=j<=n⦄", "{conv} ⦃p_(i)∣1<=i<=n⦄", "{conv} @nodes(p_(i),i,1,n)"] {
        let (c, _) = ctx(&format!("{p} ; H={row} ; H"));
        let got = c.def(&format!("H={row}")).inside("H", &[(3.0, 2.0), (2.0, 1.5), (2.0, 0.5), (3.0, 4.5), (5.5, 4.0)]);
        assert_eq!(got, [true, true, false, false, false], "{row}");
    }
}

#[test]
fn hulls_in_higher_dimensions_are_drawn_as_projections() {
    let e = "b_(k)=@cases((1,0,0,0), k=1; (0,1,0,0), k=2; (0,0,1,0), k=3; (0,0,0,1), k=4),1<=k<=4";
    let row = format!("{e} ; {{conv}} ⦃b_(k)∣1<=k<=4⦄");
    says(&[(&row, &["4 個の点の凸包", "次元を 4 にすると"])]);
    // 空間の立方体の頂点: 面は 12 個の三角形、見える辺は 12 本
    let s = {
        let (c, row) = ctx("{conv} ((0,0,0),(1,0,0),(0,1,0),(1,1,0),(0,0,1),(1,0,1),(0,1,1),(1,1,1),(((1)/(2)),((1)/(2)),((1)/(2))))");
        let Ok(Plot::Scene(s)) = c.solid().plot(&row) else { panic!("図でない") };
        s
    };
    let count = |v: &[graph_core::scene::Layer]| v.iter().map(|l| l.points.chunks(3).filter(|p| p[0].is_finite()).count()).sum::<usize>();
    assert_eq!(count(&s.fills), 36, "{:?}", s.notes);
    let edges: usize = s.lines.iter().flat_map(|l| l.points.chunks(3).collect::<Vec<_>>().windows(2).map(|w| usize::from(w[0][0].is_finite() && w[1][0].is_finite())).collect::<Vec<_>>()).sum();
    assert_eq!(edges, 12);
}

#[test]
fn what_cannot_be_joined_says_why() {
    refused(&[
        (&format!("{Q} ; C=⦃x∣@bigcup(j; 0<=j<=m-1) (q_(j)<=x<=q_(j+1))⦄ ; (1,0)∈C"), "まだ判定できません"),
        // 点と数が混ざる・成分の数が違う
        ("p=(1,2) ; a=3 ; b=4 ; @bigcup(j; 1<=j<=2) {conv} (p,j)", "点を書いてください"),
        ("p=(1,2) ; q=(1,2,3) ; @bigcup(j; 1<=j<=2) {conv} (p,q)", "成分の数の違う点"),
        (&format!("{Q} ; @bigcup(j; 0<=j<=m) {{conv}} (q_(j),q_(j+1))"), "は範囲の外です"),
        (&format!("{Q} ; @bigcup(j; 0<=j) {{conv}} (q_(j),q_(j+1))"), "範囲"),
    ]);
}
