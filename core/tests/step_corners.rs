//! #386: 床関数・天井関数で書いた段々の領域の、角の印（●○）。
//!
//! 決まり: 角の点を式に代入した真偽で、線と違う側だけに 1 つずつ付ける。実線と破線が出会う角は、入るなら ●・入らないなら ○。
//! 破線どうしの角で入らないもの、実線どうしの角で入るものには付けない。角でない所・領域の外には付けない。

use graph_core::{definitions, plot, MeshResult};

type Pts = Vec<[f64; 2]>;

fn draw(src: &str, dom: &[f64; 4], res: u32) -> MeshResult {
    definitions("");
    let dom = [dom[0], dom[1], dom[2], dom[3], -1.0, 1.0];
    plot(src, &dom, 150, res, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
        .unwrap_or_else(|_| panic!("{src} が描けない"))
}

fn points(v: &[f32]) -> Pts {
    v.chunks_exact(3).map(|c| [c[0] as f64, c[1] as f64]).collect()
}

/// `got` が `want` とちょうど同じ点の集まりか（1 対 1。位置は 1e-6 まで）
fn same(got: &Pts, want: &Pts) -> bool {
    got.len() == want.len() && want.iter().all(|w| got.iter().filter(|g| (g[0] - w[0]).abs() < 1e-6 && (g[1] - w[1]).abs() < 1e-6).count() == 1)
}

/// 白丸・黒丸が答えと同じか。違えば、足りないもの・余分なものを文にする
fn compare(src: &str, dom: &[f64; 4], res: u32, holes: &Pts, marks: &Pts) -> Result<(), String> {
    let mut m = draw(src, dom, res);
    let (h, b) = (points(&m.take_holes()), points(&m.take_marks()));
    if same(&h, holes) && same(&b, marks) {
        return Ok(());
    }
    Err(format!("{src} {dom:?} {res}\n  白丸 {h:?}\n  正解 {holes:?}\n  黒丸 {b:?}\n  正解 {marks:?}"))
}

const VIEWS: [[f64; 4]; 5] = [
    [-5.0, 5.0, -5.0, 5.0],
    [-4.9, 4.9, -4.3, 4.3],
    [-4.27, 4.61, -4.83, 4.39],
    [-8.137, 8.137, -4.79, 4.79],
    [-4.5, 4.5, -4.5, 4.5],
];

fn check(rows: &[(&str, Pts, Pts)], views: &[[f64; 4]], res: &[u32]) {
    let mut bad = Vec::new();
    for (src, holes, marks) in rows {
        for dom in views {
            for &r in res {
                bad.extend(compare(src, dom, r, holes, marks).err());
            }
        }
    }
    assert!(bad.is_empty(), "{} 件\n{}", bad.len(), bad.join("\n"));
}

/// 手で数えた表（升 3〜10 個）。升は左下を含み右上を含まない（床関数）ので、左と下の辺が実線、右と上の辺が破線
#[test]
fn hand_counted_corners() {
    let s2 = 2f64.sqrt();
    let rows: Vec<(&str, Pts, Pts)> = vec![
        // issue の式（右上の角は全部破線どうしで入らない。左上・右下の端だけ、実線と破線の角で入らない）
        ("⦃(x,y)∣floor(x)+floor(y)<=1,x>=-2,y>=-2⦄", vec![[4.0, -2.0], [-2.0, 4.0]], vec![]),
        // 升 3 個の L 字（(0,0)・(1,0)・(0,1)）
        ("⦃(x,y)∣floor(x)+floor(y)<=1,x>=0,y>=0⦄", vec![[2.0, 0.0], [0.0, 2.0]], vec![]),
        // 左と下の辺も開く: 全部破線
        ("⦃(x,y)∣floor(x)+floor(y)<=1,x>0,y>0⦄", vec![], vec![]),
        // 十字（升 5 個）。(1,0) と (0,1) は中の升の辺の端で入る
        ("⦃(x,y)∣floor(x)^2+floor(y)^2<=1⦄", vec![[0.0, 2.0], [2.0, 0.0], [1.0, -1.0], [-1.0, 1.0]], vec![[1.0, 0.0], [0.0, 1.0]]),
        // 天井関数の十字は、原点について反対（右と上が実線）
        ("⦃(x,y)∣ceil(x)^2+ceil(y)^2<=1⦄", vec![[0.0, -2.0], [-2.0, 0.0], [-1.0, 1.0], [1.0, -1.0]], vec![[-1.0, 0.0], [0.0, -1.0]]),
        // 閉じた長方形 2 つの和（階段。実線だけ）と、開いたもの（破線だけ）
        ("⦃(x,y)∣0<=x<=2,0<=y<=1⦄∪⦃(x,y)∣0<=x<=1,0<=y<=2⦄", vec![], vec![]),
        ("⦃(x,y)∣0<x<2,0<y<1⦄∪⦃(x,y)∣0<x<1,0<y<2⦄", vec![], vec![]),
        // 床関数を別々の条件に分けた 1 つの升（2 × 1）
        ("⦃(x,y)∣0<=floor(x)<=1,0<=floor(y)<1⦄", vec![[2.0, 0.0], [0.0, 1.0]], vec![]),
        // 斜めの升: ⌊x+y⌋・⌊x−y⌋ の十字
        ("⦃(x,y)∣floor(x+y)^2+floor(x-y)^2<=1⦄", vec![[1.0, -1.0], [1.0, 1.0], [0.0, 1.0], [0.0, -1.0]], vec![[0.5, 0.5], [0.5, -0.5]]),
        // 弧と縦の辺の角。(1, ±1)・(0, ±1) は入り、(0, ±√2)・(1, ±√2) は入らない
        (
            "⦃(x,y)∣floor(x^2+y^2)-floor(x)<=1⦄",
            vec![[0.0, s2], [0.0, -s2], [1.0, s2], [1.0, -s2]],
            vec![[0.0, 1.0], [0.0, -1.0], [1.0, 1.0], [1.0, -1.0]],
        ),
    ];
    check(&rows, &VIEWS, &[40, 80, 150]);
}

/// 段差のある 1 本の式の、零点の線と段差の線の角（表示範囲の中に角が 2 段分だけ入る）
#[test]
fn graph_of_floor_corners() {
    let rows: Vec<(&str, Pts, Pts)> = vec![
        ("y<=floor(x)", vec![], vec![]),
        ("y<floor(x)", vec![[0.0, 0.0], [1.0, 1.0]], vec![[0.0, -1.0], [1.0, 0.0]]),
        // x = k の縦の辺（k − 1 < y ≤ k）は入らない。(k, k − 1) も (k, k) も破線どうしの角で、入らない
        ("y>floor(x)", vec![], vec![]),
    ];
    check(&rows, &[[-0.93, 1.87, -1.71, 1.83], [-0.7, 1.7, -1.2, 1.2]], &[40, 80, 150]);
}

// ---------------------------------------------------------------- 式から機械的に作った答えとの比べ

/// 升目の点の所属 `member(i, j)`（x = i/2・y = j/2 段。偶数が升目の線の上、奇数が升の中）から、角ごとの印を作る
fn expected(member: &dyn Fn(i64, i64) -> bool, range: i64) -> (Vec<[i64; 2]>, Vec<[i64; 2]>) {
    let (mut holes, mut marks) = (Vec::new(), Vec::new());
    for a in -range..=range {
        for b in -range..=range {
            let (i, j) = (2 * a, 2 * b);
            let at = |di: i64, dj: i64| member(i + di, j + dj);
            // 角から出る 4 本の辺: (両側, 辺の上)
            let arms = [
                (at(1, 1), at(1, 0), at(1, -1)),
                (at(-1, 1), at(-1, 0), at(-1, -1)),
                (at(1, 1), at(0, 1), at(-1, 1)),
                (at(1, -1), at(0, -1), at(-1, -1)),
            ];
            let boundary = |t: &(bool, bool, bool)| t.0 != t.2 || t.0 != t.1;
            let solid = arms.iter().any(|t| boundary(t) && t.1);
            let dashed = arms.iter().any(|t| boundary(t) && !t.1);
            match at(0, 0) {
                false if solid => holes.push([a, b]),
                true if dashed => marks.push([a, b]),
                _ => {}
            }
        }
    }
    (holes, marks)
}

/// 床関数・天井関数の升目の式を、升目の点の真偽から作った答えと比べる。`q` は 1 目盛りの中の升の数（升目の線は x = a/q）
#[test]
fn corners_match_the_formula() {
    let f = |i: i64| i.div_euclid(2);
    let c = |i: i64| -(-i).div_euclid(2);
    type Member = Box<dyn Fn(i64, i64) -> bool>;
    let rows: Vec<(&str, f64, Member)> = vec![
        ("⦃(x,y)∣floor(3x)^2+floor(3y)^2<=70⦄", 3.0, Box::new(move |i, j| f(i).pow(2) + f(j).pow(2) <= 70)),
        ("⦃(x,y)∣floor(3x)^2+floor(3y)^2<70⦄", 3.0, Box::new(move |i, j| f(i).pow(2) + f(j).pow(2) < 70)),
        ("⦃(x,y)∣floor(x)+floor(y)<=1,x>=-2,y>-2⦄", 1.0, Box::new(move |i, j| f(i) + f(j) <= 1 && i >= -4 && j > -4)),
        ("⦃(x,y)∣floor(x)+ceil(y)<2,floor(x)>=-2,y>=-2⦄", 1.0, Box::new(move |i, j| f(i) + c(j) < 2 && f(i) >= -2 && j >= -4)),
        ("⦃(x,y)∣ceil(2x)^2+floor(2y)^2<=9⦄", 2.0, Box::new(move |i, j| c(i).pow(2) + f(j).pow(2) <= 9)),
        // 分母 7・無理数の幅（角の座標が浮動小数点数でちょうどにならない）
        ("⦃(x,y)∣floor(7x)^2+floor(7y)^2<=20⦄", 7.0, Box::new(move |i, j| f(i).pow(2) + f(j).pow(2) <= 20)),
        ("⦃(x,y)∣floor(sqrt(2)x)^2+floor(sqrt(2)y)^2<=5⦄", 2f64.sqrt(), Box::new(move |i, j| f(i).pow(2) + f(j).pow(2) <= 5)),
        // 市松模様（角で 4 本の辺が出会う）
        (
            "⦃(x,y)∣mod(floor(x)+floor(y),2)<1,-2<=x<2,-2<=y<=1⦄",
            1.0,
            Box::new(move |i, j| (f(i) + f(j)).rem_euclid(2) == 0 && (-4..4).contains(&i) && (-4..=2).contains(&j)),
        ),
        // 補集合（升の抜けた平面）
        ("⦃(x,y)∣floor(x)^2+floor(y)^2>2⦄", 1.0, Box::new(move |i, j| f(i).pow(2) + f(j).pow(2) > 2)),
    ];
    let mut bad = Vec::new();
    for (src, q, member) in &rows {
        let (h, m) = expected(member, 12);
        let to = |v: Vec<[i64; 2]>| -> Pts { v.iter().map(|p| [p[0] as f64 / q, p[1] as f64 / q]).collect() };
        let (h, m) = (to(h), to(m));
        assert!(h.len() + m.len() > 0, "{src}: 印のある例");
        for dom in &VIEWS {
            for res in [40, 80, 150] {
                // 升が 3 マスより細かい表示では、角どうしが分かれないので比べない
                if (dom[1] - dom[0]) / f64::from(4 * res) * 3.0 > 1.0 / q {
                    continue;
                }
                bad.extend(compare(src, dom, res, &h, &m).err());
            }
        }
    }
    assert!(bad.is_empty(), "{} 件\n{}", bad.len(), bad.join("\n"));
}

/// 角でない所・領域の外には印が無い: 段差の線だけの領域（帯・円の輪）
#[test]
fn no_marks_away_from_corners() {
    let rows: Vec<(&str, Pts, Pts)> = vec![
        ("⦃(x,y)∣1<=floor(x)<2⦄", vec![], vec![]),
        ("⦃(x,y)∣0<=floor(x+y)<=0⦄", vec![], vec![]),
        ("⦃(x,y)∣floor(x^2+y^2)<=2⦄", vec![], vec![]),
        ("⦃(x,y)∣1<=floor(x^2+y^2)<=1⦄", vec![], vec![]),
        ("⦃(x,y)∣floor(sqrt(2)x)>=1⦄", vec![], vec![]),
    ];
    check(&rows, &VIEWS, &[40, 80, 150]);
}

/// 辺の線は角まで届く: 十字（升 5 個）の周 12 のうち、左と下の辺 6 が実線・右と上の 6 が破線
#[test]
fn step_edges_reach_the_corners() {
    for dom in &VIEWS {
        for res in [40, 80, 150] {
            let info = draw("⦃(x,y)∣floor(x)^2+floor(y)^2<=1⦄", dom, res).set_info();
            let (solid, all) = (info[2], info[1]);
            assert!((solid - 6.0).abs() < 1e-5 && (all - 12.0).abs() < 1e-5, "{dom:?} {res}: 実線 {solid}・全部 {all}");
        }
    }
}

/// 辺の終わりを含む線分を 2 重に引かない: シェルピンスキーのカーペットの 2 段目（サンプル）の周は 4 + 4/3 + 8 × 4/9 = 80/9。
/// 真ん中の穴の辺は、$x = 1/3$ の零点の線と $\operatorname{mod}(3x, 1)$ の段差の線の両方で見つかり、前は 8.936 だった
#[test]
fn shared_edges_are_counted_once() {
    let src = "⦃(x,y)∣0<=x<=1,0<=y<=1⦄∖(⦃(x,y)∣1/3<x<2/3,1/3<y<2/3⦄∪⦃(x,y)∣1/3<mod(3x,1)<2/3,1/3<mod(3y,1)<2/3⦄)";
    for dom in [[-0.1, 1.1, -0.1, 1.1], [-0.3, 1.3, -0.4, 1.2], [-0.23, 1.37, -0.31, 1.13]] {
        for res in [80, 150] {
            let info = draw(src, &dom, res).set_info();
            assert!((info[1] - 80.0 / 9.0).abs() < 1e-4 && info[1] == info[2], "{dom:?} {res}: {info:?}");
        }
    }
}
