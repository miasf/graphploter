//! 点の集まりを広がりの大きい向きから見る図と、共分散行列 cov(P)・手で書いた定義のテスト。中身は `core/src/views/principal.rs`・
//! `core/src/expand/listed.rs`、計算の芯のテストは `core/fieldnum/src/principal.rs`。流すのは
//! `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(view_principal)' < /dev/null`
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Act, Scene, P3};
use view::{points, Sheet};

const P: &str = "P=[(0,0),(1,1),(2,2.1),(3,2.9)]";
/// 4 成分の点 6 つ
const Q: [[f64; 4]; 6] = [[1.0, 2.0, 3.0, 4.0], [2.0, 1.0, 0.0, 1.0], [3.0, 3.0, 1.0, 2.0], [0.0, 1.0, 2.0, 5.0], [4.0, 0.0, 1.5, 0.5], [-1.0, 2.5, 0.0, 3.0]];

fn list(name: &str, p: &[Vec<f64>]) -> String {
    format!("{name}=[{}]", p.iter().map(|q| format!("({})", q.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join(","))
}

fn cloud() -> Vec<Vec<f64>> {
    Q.iter().map(|q| q.to_vec()).collect()
}

/// 1 行だけの図を、広がりの向きから（3D 表示）
fn seen(row: &str) -> Scene {
    Sheet::new(&[row]).solid().set("linalg", "spread").scene(0)
}

/// 札の番号（始めの数）の順に並べた点
fn places(s: &Scene) -> Vec<P3> {
    let mut all: Vec<(usize, P3)> = Vec::new();
    for (tag, p) in s.points[0].tags.iter().zip(points(&s.points[0])) {
        for one in tag.split('、') {
            all.push((one.split(' ').next().unwrap().parse().unwrap(), p));
        }
    }
    all.sort_by_key(|a| a.0);
    all.into_iter().map(|a| a.1).collect()
}

fn distances(p: &[P3]) -> Vec<f64> {
    p.iter().flat_map(|a| p.iter().map(move |b| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt())).collect()
}

fn same(a: &[f64], b: &[f64], tol: f64) {
    assert!(a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() <= tol), "{a:?}\n{b:?}");
}

/// 図 `rows` の中での、数の式の値
fn number(rows: &[&str], params: &[(&str, f64)], text: &str) -> f64 {
    let row = format!("y=0x+{text}");
    let rows: Vec<&str> = rows.iter().copied().chain([row.as_str()]).collect();
    params.iter().fold(Sheet::new(&rows), |s, (n, v)| s.param(n, *v)).graph(rows.len() - 1, &[1.0])[0]
}

/// 行列の式の成分（d × d）
fn table(rows: &[&str], params: &[(&str, f64)], value: &str, d: usize) -> Vec<f64> {
    let named = format!("H={value}");
    let rows: Vec<&str> = rows.iter().copied().chain([named.as_str()]).collect();
    (1..=d).flat_map(|i| (1..=d).map(move |j| (i, j))).map(|(i, j)| number(&rows, params, &format!("H_({i},{j})"))).collect()
}

/// 厳密値の文
fn exact(rows: &[&str]) -> String {
    let params = Default::default();
    let mut own = [rows[rows.len() - 1].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap();
    graph_core::exact::evaluate(&own[0], &params).latex
}

// ---------------------------------------------------------------------------
// cov(P)
// ---------------------------------------------------------------------------

/// 平均 (1.5, 1.5)。n で割るので、x の分散は (2.25 + 0.25 + 0.25 + 2.25)/4 = 1.25
#[test]
fn covariance_of_a_point_list() {
    let want = [1.25, 1.225, 1.225, 1.205];
    for (def, call) in [
        (P, " {cov} (P)"),
        (P, " {Cov} (P)"),
        ("P=⦃(0,0),(1,1),(2,2.1),(3,2.9)⦄", " {cov} (P)"),
        ("P= ⟦0,0;1,1;2,2.1;3,2.9⟧", " {cov} (P)"),
        ("D=[(3,2.9),(1,1),(0,0),(2,2.1)]", " {cov} (D)"),
        // 平行移動では変わらない
        ("D=[(10,-5),(11,-4),(12,-2.9),(13,-2.1)]", " {cov} (D)"),
    ] {
        same(&table(&[def], &[], call, 2), &want, 1e-12);
        let kind = Sheet::new(&[def, call]).kind(1);
        assert!(kind.contains("n = 4 で割ったもの") && kind.contains("4/3 倍"), "{kind}");
    }
    assert!(Sheet::new(&["P= ⟦0,0;1,1;2,2.1;3,2.9⟧", " {cov} (P)"]).kind(1).contains("行列の 1 行を 1 つの点"));
    // 名前を付けた行と、その先の計算
    let rows = [P, "C= {cov} (P)"];
    assert!((number(&rows, &[], "@det(C)") - (1.25 * 1.205 - 1.225 * 1.225)).abs() < 1e-12);
    // 対角の成分は Var と同じ
    assert!((number(&["L=[0,1,2.1,2.9]"], &[], " {Var} (L)") - 1.205).abs() < 1e-12);
    // 分数は分数のまま: x = 0, 0, 1 の分散は 2/9、y = 1, 2, 4 との共分散は 5/9
    assert_eq!(exact(&["P=[(0,1),(0,2),(1,4)]", " {cov} (P)"]), r"\begin{pmatrix}\frac{2}{9} & \frac{5}{9}\\\frac{5}{9} & \frac{14}{9}\end{pmatrix}");
    // スライダーの入った点
    same(&table(&["P=[(0,0),(a,2)]"], &[("a", 4.0)], " {cov} (P)", 2), &[4.0, 2.0, 2.0, 1.0], 1e-12);
    // 点が 1 つ・同じ点ばかり
    same(&table(&["P=[(3,4)]"], &[], " {cov} (P)", 2), &[0.0; 4], 0.0);
    same(&table(&["P=[(0.1,0.7),(0.1,0.7),(0.1,0.7)]"], &[], " {cov} (P)", 2), &[0.0; 4], 0.0);
    // 並びでは同じ点も数え、集合では 1 つ
    same(&table(&["P=[(0,0),(0,0),(3,3)]"], &[], " {cov} (P)", 2), &[2.0; 4], 1e-12);
    same(&table(&["P=⦃(0,0),(0,0),(3,3)⦄"], &[], " {cov} (P)", 2), &[2.25; 4], 1e-12);
}

#[test]
fn covariance_keeps_the_other_readings() {
    // 並び 2 つの共分散と、自分で決めた関数 cov
    let lists = ["L=[0,1,2,3]", "M=[0,1,2.1,2.9]"];
    assert!((number(&lists, &[], " {Cov} (L,M)") - 1.225).abs() < 1e-12);
    assert!((number(&lists, &[], " {cov} (L,M)") - 1.225).abs() < 1e-12);
    assert_eq!(number(&[" {cov} (x)=x^(2)"], &[], " {cov} (3)"), 9.0);
    // 点の集まりでないものは、直し方の分かる誤り
    let wrong = |rows: &[&str]| Sheet::new(rows).error(rows.len() - 1);
    for rows in [&["L=[0,1,2]", " {cov} (L)"][..], &["A=(1,2,5)", " {cov} (A)"], &[" {cov} (7)"]] {
        assert!(wrong(rows).contains("点の並び P"), "{rows:?}: {}", wrong(rows));
    }
    assert!(wrong(&["P=[(0,1),(2,3,4)]", " {cov} (P)"]).contains("そろっていません"));
    assert!(wrong(&["P=[(0,1),(q,3)]", " {cov} (P)"]).contains('q'));
    assert!(wrong(&[" {cov} (P)"]).contains('P'));
}

// ---------------------------------------------------------------------------
// 手で書いた定義
// ---------------------------------------------------------------------------

/// m = (1/n) Σ p_j・C = (1/n) Σ (p_j − m)(p_j − m)ᵀ が定義になり、cov と同じ値になる
#[test]
fn written_definitions_match() {
    let q = list("p", &cloud());
    for (rows, n, d) in [
        (vec!["p=[(0,0),(1,1),(2,2.1),(3,2.9)]", "m=((1)/(n)) @sum(j,1,n) p_(j)", "C=((1)/(n)) @sum(j,1,n) (p_(j)-m)(p_(j)-m)^(T)"], 4.0, 2),
        (vec![q.as_str(), "m=((1)/(n)) @sum(j,1,n) p_(j)", "C=((1)/(n)) @sum(j,1,n) (p_(j)-m)(p_(j)-m)^(T)"], 6.0, 4),
        // ほかの名前・波括弧・1/n を後ろに
        (vec!["q=⦃(0,0),(1,1),(2,2.1),(3,2.9)⦄", "c=( @sum(k,1,n) q_(k))/(n)", "S=( @sum(k,1,n) (q_(k)-c)(q_(k)-c)^(T))/(n)"], 4.0, 2),
        // 番号の付いた点の行
        (vec!["x_1=(0,0)", "x_2=(1,1)", "x_3=(2,2.1)", "x_4=(3,2.9)", "m=((1)/(n)) @sum(j,1,n) x_(j)", "C=((1)/(n)) @sum(j,1,n) (x_(j)-m)(x_(j)-m)^(T)"], 4.0, 2),
        // 式で決めた点の列
        (vec!["x_(j)=(j,j^(2))", "m=((1)/(n)) @sum(j,1,n) x_(j)", "C=((1)/(n)) @sum(j,1,n) (x_(j)-m)(x_(j)-m)^(T)"], 3.0, 2),
    ] {
        let last = rows.last().unwrap().chars().next().unwrap().to_string();
        let got = table(&rows, &[("n", n)], &last, d);
        let want = if rows[0].starts_with("x_(j)") {
            // (1, 1), (2, 4), (3, 9): 平均 (2, 14/3)
            vec![2.0 / 3.0, 8.0 / 3.0, 8.0 / 3.0, 98.0 / 9.0]
        } else if d == 4 {
            table(&[q.as_str()], &[], " {cov} (p)", 4)
        } else {
            vec![1.25, 1.225, 1.225, 1.205]
        };
        same(&got, &want, 1e-12);
        // 平均の行も定義の行
        let s = Sheet::new(&rows).param("n", n);
        for k in rows.len() - 2..rows.len() {
            assert!(s.read(k).unwrap().def.is_some(), "{}", rows[k]);
        }
    }
}

/// 値が数の行は、今までどおりスライダー（定義にしない）
#[test]
fn number_rows_stay_parameters() {
    for row in ["d=P_1*P_2", "d=P_2^(T)P_2", "d= abs(P_1-P_2)", "d=P_1P_2", "d=2+3"] {
        let l = Sheet::new(&[P, row]).read(1).unwrap();
        assert!(l.def.is_none() && l.kind.contains("パラメータ"), "{row}: {}", l.kind);
    }
    let l = Sheet::new(&["L=[1,2,4]", "s=L_1+L_2"]).read(1).unwrap();
    assert!(l.def.is_none(), "{}", l.kind);
}

/// 手で書いた共分散行列の固有ベクトルは、図の向きと（符号のほか）同じ
#[test]
fn written_eigenvectors_are_the_directions() {
    let p = list("p", &cloud());
    let rows = [p.as_str(), "m=((1)/(n)) @sum(j,1,n) p_(j)", "C=((1)/(n)) @sum(j,1,n) (p_(j)-m)(p_(j)-m)^(T)"];
    let n = [("n", 6.0)];
    let c = table(&rows, &n, "C", 4);
    let s = seen(&p);
    let total: f64 = (0..4).map(|i| c[5 * i]).sum();
    for k in 0..3 {
        let note = s.notes.iter().find_map(|t| t.strip_prefix(&format!("向き {} = (", k + 1))).unwrap_or_else(|| panic!("{:?}", s.notes));
        let v: Vec<f64> = note.trim_end_matches(')').split(", ").map(|t| t.replace('−', "-").parse().unwrap()).collect();
        // 行の計算の固有値 λ_k(C) と、C v = λ v
        let l = number(&rows, &n, &format!("{{lambda}}_{}(C)", k + 1));
        let cv: Vec<f64> = (0..4).map(|i| (0..4).map(|j| c[4 * i + j] * v[j]).sum()).collect();
        same(&cv, &v.iter().map(|x| l * x).collect::<Vec<_>>(), 1e-4);
        // 図の座標の分散も λ_k、割合は λ_k ÷ 合計
        let q = places(&s);
        assert!((q.iter().map(|p| p[k] * p[k]).sum::<f64>() / 6.0 - l).abs() < 1e-9);
        assert!(s.labels[k].text.contains(&format!("{:.1}", 100.0 * l / total)), "{:?}", s.labels);
    }
    // 固有値と固有ベクトルの行も読める
    let eig = Sheet::new(&[rows[0], rows[1], rows[2], "@eig(C)"]).param("n", 6.0).kind(3);
    assert!(eig.contains("C の固有値"), "{eig}");
}

// ---------------------------------------------------------------------------
// 広がりの向きから見た図
// ---------------------------------------------------------------------------

#[test]
fn the_picture_is_opened_by_the_setting() {
    let row = list("D", &cloud());
    // 選ばなければ、今までの行
    assert_eq!(Sheet::new(&[&row]).solid().kind(0), "D の定義");
    let s = seen(&row);
    assert_eq!((s.points[0].len(), s.lines.len(), s.labels.len(), s.kind.as_str()), (6, 3, 3, "広がりの向きから見た図（6 個の点・4 成分）"));
    assert!(s.notes[0].contains("向き 1・2・3 の広がり") && s.notes[0].contains("失われる分散の割合") && s.notes[0].contains("残りの 1 個"), "{:?}", s.notes);
    assert!(s.notes[1].contains("元の成分ではなく") && s.notes[1].contains("平均 (1.5, 1.58333, 1.25, 2.58333)"), "{:?}", s.notes);
    // 名前・波括弧・行列・直に書いた並び。点の番号と、元の成分の全部が札に出る
    assert_eq!(s.points[0].tags[3], "4 番の点 (0, 1, 2, 5)");
    let cells = |sep: &str| Q.iter().map(|q| q.map(|v| format!("{v:?}")).join(",")).collect::<Vec<_>>().join(sep);
    let matrix = format!("A= ⟦{}⟧", cells(";"));
    let m = seen(&matrix);
    assert_eq!(m.points[0].tags[4], "5 行目 (4, 0, 1.5, 0.5)");
    let set = row.replace('[', "⦃").replace(']', "⦄");
    let bare = row.trim_start_matches("D=").to_string();
    for t in [m, seen(&set), seen(&bare), Sheet::new(&[&row, "D"]).solid().set("linalg", "spread").scene(1)] {
        same(&places(&t).concat(), &places(&s).concat(), 1e-12);
    }
    // 定義の行は、図にしても定義のまま
    let sheet = Sheet::new(&[&row, "D_2"]).solid().set("linalg", "spread");
    assert_eq!(sheet.read(0).unwrap().def.as_deref(), Some("D"));
    sheet.read(1).unwrap();
    // 2D 表示では 2 つの向きだけ。3 つ目もつぶした側に数える
    let flat = Sheet::new(&[&row]).set("linalg", "spread").scene(0);
    assert!(flat.lines.len() == 2 && flat.notes[0].contains("残りの 2 個") && points(&flat.points[0]).iter().all(|p| p[2] == 0.0), "{:?}", flat.notes);
    // 数の並び・数の行には効かない
    assert!(Sheet::new(&["L=[1,2,3]"]).set("linalg", "spread").kind(0).contains("数の並び"));
    assert!(Sheet::new(&["y=x^(2)"]).set("linalg", "spread").kind(0).contains("y ="));
}

/// 並べ替え・平行移動・回転で、図の形が変わらない
#[test]
fn the_shape_does_not_depend_on_the_placement() {
    let p = cloud();
    let want = distances(&places(&seen(&list("P", &p))));
    let order = [3usize, 0, 5, 1, 4, 2];
    let mixed = places(&seen(&list("P", &order.map(|k| p[k].clone()))));
    let mut back = [[0.0; 3]; 6];
    order.iter().zip(&mixed).for_each(|(k, q)| back[*k] = *q);
    same(&distances(&back), &want, 1e-9);
    let moved: Vec<Vec<f64>> = p.iter().map(|q| vec![q[0] + 40.0, q[1] - 7.0, q[2] + 0.25, q[3] - 100.0]).collect();
    // 3-4-5 の回転を 2 回と、成分の入れ替え・符号の反転
    let turned: Vec<Vec<f64>> = p.iter().map(|q| (0.6 * q[0] - 0.8 * q[2], q[1], 0.8 * q[0] + 0.6 * q[2], q[3])).map(|(a, b, c, d)| vec![b, 0.28 * a + 0.96 * d, -c, 0.96 * a - 0.28 * d]).collect();
    for q in [moved, turned] {
        same(&distances(&places(&seen(&list("P", &q)))), &want, 1e-9);
    }
    // 1 点でも動けば、形は変わる
    let mut other = p;
    other[0][3] += 1.0;
    assert!(distances(&places(&seen(&list("P", &other)))).iter().zip(&want).any(|(a, b)| (a - b).abs() > 0.1));
}

#[test]
fn undecided_directions_are_told() {
    let notes = |row: &str| seen(row).notes.join(" / ");
    // 円の上の点（正方形）: 向き 1 と 2 が決まらない。図は回るだけ
    let ring = notes("P=[(1,0,0,0),(0,1,0,0),(-1,0,0,0),(0,-1,0,0)]");
    assert!(ring.contains("50%・50%") && ring.contains("向き 1・2 の広がりが同じ") && ring.contains("回るだけ") && ring.contains("1 枚の平面"), "{ring}");
    // 4 次元の立方体の角: つぶす向きまで決まらない
    let cube: Vec<Vec<f64>> = (0..16).map(|k| (0..4).map(|j| f64::from(k >> j & 1)).collect()).collect();
    let cube = notes(&list("P", &cube));
    assert!(cube.contains("25%・25%・25%") && cube.contains("失われる分散の割合 25%") && cube.contains("形が変わります"), "{cube}");
    // 1 本の線・同じ点・点 1 つ
    let line = notes("P=[(0,1,2,3),(1,1,0,4),(2,1,-2,5),(5,1,-8,8)]");
    assert!(line.contains("100%") && line.contains("1 本の直線") && line.contains("向き 2 から先は") && line.contains("失われる分散の割合 0%"), "{line}");
    let dots = seen("P=[(1,2,3,4),(1,2,3,4),(1,2,3,4)]");
    assert!(dots.notes[0].contains("3 個の点がすべて同じ位置") && dots.notes.len() == 1 && dots.lines.is_empty(), "{:?}", dots.notes);
    assert_eq!((points(&dots.points[0]), dots.points[0].tags[0].matches("(1, 2, 3, 4)").count()), (vec![[0.0; 3]], 3));
    let one = seen("P=[(1,2,3,4)]");
    assert!(one.notes[0].contains("点が 1 つ") && one.points[0].len() == 1 && one.lines.is_empty(), "{:?}", one.notes);
    // 決まるときは、何も言わない
    let free = notes(&list("P", &cloud()));
    assert!(!free.contains("決まりません"), "{free}");
}

#[test]
fn overlapping_points_keep_every_tag() {
    // 5 番目の向き（小さい揺れ）だけが違う 2 点は、図では同じ所
    let s = seen("P=[(9,0,0,0.1),(9,0,0,-0.1),(-9,0,0,0.1),(-9,0,0,-0.1),(0,5,0,0.1),(0,5,0,-0.1),(0,-5,0,0.1),(0,-5,0,-0.1),(0,0,3,0.1),(0,0,3,-0.1),(0,0,-3,0.1),(0,0,-3,-0.1)]");
    assert_eq!(s.points[0].len(), 6);
    assert_eq!(s.points[0].tags[0], "1 番の点 (9, 0, 0, 0.1)、2 番の点 (9, 0, 0, −0.1)");
    assert!(s.notes[0].contains("失われる分散の割合 0.1% 未満"), "{:?}", s.notes);
    // はみ出すときと小さすぎるときだけ「図に合わせて拡大」
    let zoom = |row: &str| seen(row).actions.iter().any(|a| matches!(a.what, Act::Zoom(_)));
    assert!(!zoom("P=[(9,0,0,0),(-9,0,0,0),(0,1,0,0)]") && zoom("P=[(90,0,0,0),(-90,0,0,0),(0,1,0,0)]") && zoom("P=[(0.1,0,0,0),(-0.1,0,0,0),(0,0.01,0,0)]"));
}

/// 点の成分に決めていない文字・複素数があれば、名前を書いて断る。スライダーなら描ける
#[test]
fn missing_values_are_named() {
    let sheet = |row: &str| Sheet::new(&[row]).solid().set("linalg", "spread");
    let e = sheet("P=[(1,2,3,q),(1,0,0,2)]").error(0);
    assert!(e.contains('q'), "{e}");
    let s = sheet("P=[(1,2,3,q),(1,0,0,2),(0,1,0,0)]").param("q", 5.0);
    assert_eq!(s.scene(0).points[0].tags[0], "1 番の点 (1, 2, 3, 5)");
    assert!(s.read(0).unwrap().used_params.contains(&"q".to_string()));
    assert!(sheet("P=[(1,2,3,4),(1,0)]").error(0).contains("そろっていません"));
}
