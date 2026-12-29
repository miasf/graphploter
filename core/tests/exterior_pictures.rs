//! 外積の図（文書 40 の EA5。`core/src/exterior/picture.rs`・`core/src/views/exterior/`）。数は手計算
//!
//! 流すのは `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(exterior_pictures)' < /dev/null`

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::scene::{Role, Scene, Target, Write};
use graph_core::views::look;
use num_complex::Complex64;

#[derive(Clone)]
struct Page {
    rows: Vec<String>,
    params: Params,
    flat: bool,
    settings: String,
}

fn page(rows: &str) -> Page {
    Page { rows: rows.split(";;").map(|r| r.trim().to_string()).filter(|r| !r.is_empty()).collect(), params: Params::new(), flat: true, settings: String::new() }
}

/// 描いた行: 種類の文・絵・重ねた絵か
struct Drawn {
    kind: String,
    scene: Option<Scene>,
}

impl Page {
    fn with(mut self, name: &str, v: f64) -> Page {
        self.params.insert(name.into(), Complex64::new(v, 0.0));
        self
    }

    fn solid(mut self) -> Page {
        self.flat = false;
        self
    }

    fn set(mut self, text: &str) -> Page {
        self.settings = text.into();
        self
    }

    #[track_caller]
    fn draw(&self, row: &str) -> Drawn {
        let mut r = [row.to_string()];
        let mut rows = self.rows.clone();
        rows.push(row.to_string());
        let _d = graph_core::generic::install(&rows.join("\n"), &mut r, &self.params).unwrap_or_else(|e| panic!("{row}: {e}"));
        let l = look(&r[0], &self.params, &Space::standard(), [-6.0, 6.0, -6.0, 6.0, -6.0, 6.0], self.flat, &self.settings).unwrap_or_else(|e| panic!("{row}: {e}"));
        let scene = l.over.or(if let Plot::Scene(s) = l.plot { Some(*s) } else { None });
        if let Some(s) = &scene {
            s.check().unwrap_or_else(|e| panic!("{row}: {e}"));
            // 数でない座標は、線の切れ目だけ
            assert!(s.labels.iter().all(|l| l.at.iter().all(|x| x.is_finite())), "{row}: {:?}", s.labels);
        }
        Drawn { kind: l.kind, scene }
    }

    #[track_caller]
    fn scene(&self, row: &str) -> Scene {
        self.draw(row).scene.unwrap_or_else(|| panic!("{row} に絵が無い"))
    }
}

fn labels(s: &Scene) -> Vec<&str> {
    s.labels.iter().map(|l| l.text.as_str()).collect()
}

fn choices(s: &Scene) -> &str {
    s.knobs.iter().find(|k| k.key == "extpics").map_or("", |k| k.name.as_str())
}

/// 名前に `name` を含む塗りの、三角形の面積の和
fn area(s: &Scene, name: &str) -> f64 {
    let l = s.fills.iter().find(|f| f.name.contains(name)).unwrap_or_else(|| panic!("塗り {name} が無い: {:?}", s.fills.iter().map(|f| &f.name).collect::<Vec<_>>()));
    triangles(&l.points)
}

fn triangles(p: &[f64]) -> f64 {
    p.chunks(9)
        .map(|t| {
            let (a, b) = ([t[3] - t[0], t[4] - t[1], t[5] - t[2]], [t[6] - t[0], t[7] - t[1], t[8] - t[2]]);
            let c = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
            0.5 * (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt()
        })
        .sum()
}

#[track_caller]
fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9 * (1.0 + b.abs()), "{a} ≠ {b}");
}

#[track_caller]
fn has(text: &str, part: &str) {
    assert!(text.contains(part), "「{text}」に「{part}」が無い");
}

/// つまみの書き込む先: 座標ごとの（鍵, 今の値, 傾き）
fn writes(s: &Scene, k: usize) -> Vec<Option<(String, f64, Vec<f64>)>> {
    s.handles[k]
        .write
        .iter()
        .map(|w| match w {
            Write::None => None,
            Write::Param(n) => Some((format!("param:{n}"), f64::NAN, vec![])),
            Write::Slide { key, value, slope, .. } => Some((key.clone(), *value, slope.to_vec())),
            w => panic!("{w:?}"),
        })
        .collect()
}

fn keys(s: &Scene, k: usize) -> Vec<String> {
    writes(s, k).into_iter().map(|w| w.map_or("-".into(), |w| w.0)).collect()
}

/// 係数ごとの、間隔で割った値の注
fn shares(s: &Scene) -> Vec<&String> {
    s.notes.iter().filter(|n| n.contains(" の係数 ")).collect()
}

/// 物の数（つぶれても裏返っても変わらない）
fn count(s: &Scene) -> [usize; 6] {
    [s.fills.len(), s.lines.len(), s.arrows.len(), s.labels.len(), s.notes.len(), s.points.len()]
}

// ---- 1. 向きつきの平行四辺形 ----

#[test]
fn the_value_row_has_a_parallelogram() {
    let p = page("u=(3,1);;v=(1,2)");
    // 3·2 − 1·1 = 5
    for (row, kind) in [("u∧v", "z = f(x, y)（外積 5 e₁∧e₂"), ("W=u∧v", "W の定義（外積 5 e₁∧e₂"), ("(3,1)∧(1,2)", "z = f(x, y)（外積 5 e₁∧e₂")] {
        let d = p.draw(row);
        // 値の文は、前からのまま
        assert!(d.kind.starts_with(kind), "{row}: {}", d.kind);
        let s = d.scene.unwrap();
        near(area(&s, "正の向き"), 5.0);
        near(area(&s, "負の向き"), 0.0);
        assert_eq!(s.labels[0].text, "+5 e₁∧e₂", "{row}");
        assert_eq!(choices(&s), "area,table,none");
        assert_eq!(s.feature, "exterior");
        assert_eq!(s.handles.len(), 2);
    }
    // 入れ替えると −5。つぶれると 0。物の数は同じ
    let (a, b) = (p.scene("u∧v"), p.scene("v∧u"));
    near(area(&b, "正の向き"), 0.0);
    near(area(&b, "負の向き"), 5.0);
    assert_eq!(b.labels[0].text, "−5 e₁∧e₂");
    let c = page("u=(1,2);;v=(2,4)").scene("u∧v");
    assert_eq!(c.labels[0].text, "0（1 次従属）");
    assert_eq!(count(&a), count(&b));
    assert_eq!(count(&a), count(&c));
    // 名前の行の値は、ほかの式で今までどおり数
    let mut q = p.clone();
    q.rows.push("W=u∧v".into());
    has(&q.draw("y=W x").kind, "y = ");
}

#[test]
fn a_picture_can_be_put_away() {
    let p = page("u=(3,1);;v=(1,2)").set("extpic=none");
    for row in ["u∧v", "W=u∧v"] {
        let s = p.scene(row);
        assert!(s.fills.is_empty() && s.arrows.is_empty() && !s.value_only, "{row}");
        // ⚙ から戻せる
        assert_eq!(choices(&s), "area,table,none");
    }
    assert!(page("u=(3,1);;v=(1,2)").scene("u∧v").value_only);
    // 知らない見せ方の名前（ほかの種類の行だったときの残り）なら、始めの図
    assert!(!page("u=(3,1);;v=(1,2)").set("extpic=cards").scene("u∧v").fills.is_empty());
}

/// つかんだ値の書き戻し先: 数の書いてある行の、何番目の数か
#[test]
fn a_tip_writes_back_to_the_number_it_came_from() {
    // (前の行, 図の行, 1 本目の鍵, 2 本目の鍵)
    for (defs, row, first, second) in [
        ("u=(3,1);;v=(1,2)", "u∧v", ["row:u:0", "row:u:1"], ["row:v:0", "row:v:1"]),
        ("u=(3,1);;v=(1,2)", "v∧u", ["row:v:0", "row:v:1"], ["row:u:0", "row:u:1"]),
        ("u=(3,1);;v=(1,2)", "W=u∧v", ["row:u:0", "row:u:1"], ["row:v:0", "row:v:1"]),
        ("", "(3,1)∧(1,2)", ["number:0", "number:1"], ["number:2", "number:3"]),
        ("u=(3,1)", "u∧(1,2)", ["row:u:0", "row:u:1"], ["number:0", "number:1"]),
        // 基底で書いたベクトル: 書いていない係数 1 も
        ("u=3e_1+e_2;;v=e_1+2e_2", "u∧v", ["basis:u:0", "basis:u:1"], ["basis:v:0", "basis:v:1"]),
        ("", "(3e_1+4e_2)∧(5e_1+2e_2)", ["number:0", "number:1"], ["number:2", "number:3"]),
        // 列が行き先の行列
        ("A=⟦3,1;1,2⟧;;T(x)=A x", "T(e_1)∧T(e_2)", ["row:A:0", "row:A:2"], ["row:A:1", "row:A:3"]),
        ("A=⟦3,1;1,2⟧;;T(x)=A x", "( {Lambda} ^(2)T)(e_1∧e_2)", ["row:A:0", "row:A:2"], ["row:A:1", "row:A:3"]),
        // スライダー
        ("u=(a,1);;v=(1,2)", "u∧v", ["param:a", "row:u:0"], ["row:v:0", "row:v:1"]),
    ] {
        let s = page(defs).with("a", 3.0).scene(row);
        assert_eq!(keys(&s, 0)[..2], first, "{defs} {row}");
        assert_eq!(keys(&s, 1)[..2], second, "{defs} {row}");
        assert_eq!(keys(&s, 0)[2], "-");
    }
    // 1 つの数で 2 つの成分が動く・数で書いていない成分は、つかめない
    for (defs, row, n) in [("u=(pi,1);;v=(1,2)", "u∧v", 2), ("p=(1,1);;u=2p;;v=(1,2)", "u∧v", 2), ("u=(pi,e);;v=(1,2)", "u∧v", 1), ("u=e_1;;v=e_2", "u∧v", 2)] {
        assert_eq!(page(defs).scene(row).handles.len(), n, "{defs}");
    }
}

#[test]
fn a_tip_moves_by_the_right_amount() {
    // − の付いた数は、− ごと書き直す
    let s = page("u=(-3,1);;v=(1,-2)").scene("u∧v");
    assert_eq!(writes(&s, 0)[0], Some(("row:u:0".into(), -3.0, vec![1.0, 0.0, 0.0])));
    assert_eq!(writes(&s, 1)[1], Some(("row:v:1".into(), -2.0, vec![0.0, 1.0, 0.0])));
    // 2p の成分は、p の数の 2 倍で動くので、数は半分だけ動かす
    let s = page("p=(3,5);;u=2p;;v=(1,2)").scene("u∧v");
    assert_eq!(writes(&s, 0)[0], Some(("row:p:0".into(), 3.0, vec![0.5, 0.0, 0.0])));
    // 引く数 1−2 の 2 は、増やすと成分が減る
    let s = page("u=(1-2,0);;v=(0,1)").scene("u∧v");
    assert_eq!(writes(&s, 0)[0].as_ref().unwrap().2[0].abs(), 1.0);
    // スライダーの式: 2a・b+1
    let q = page("u=(2a,b+1);;v=(1,2)").with("a", 1.0).with("b", 0.0);
    assert_eq!(writes(&q.scene("u∧v"), 0), vec![Some(("param:a".into(), 1.0, vec![0.5, 0.0, 0.0])), Some(("param:b".into(), 0.0, vec![0.0, 1.0, 0.0])), None]);
    // (a, a) は斜めの線の上だけ: Δa = (Δx + Δy)/2
    let q = page("u=(a,a);;v=(1,2)").with("a", 1.0).scene("u∧v");
    let own: Vec<_> = writes(&q, 0).into_iter().flatten().collect();
    assert_eq!(own, vec![("param:a".to_string(), 1.0, vec![0.5, 0.5, 0.0])]);
    // (a+b, a−b): Δa = (Δx+Δy)/2、Δb = (Δx−Δy)/2
    let q = page("u=(a+b,a-b);;v=(1,2)").with("a", 1.0).with("b", 2.0).scene("u∧v");
    let own: Vec<_> = writes(&q, 0).into_iter().flatten().map(|w| (w.0, w.2)).collect();
    assert_eq!(own, vec![("param:a".to_string(), vec![0.5, 0.5, 0.0]), ("param:b".to_string(), vec![0.5, -0.5, 0.0])]);
    // 曲がった式 (a², 1) は、今の傾き 2a = 6 で
    let q = page("u=(a^(2),1);;v=(1,2)").with("a", 3.0).scene("u∧v");
    near(writes(&q, 0)[0].as_ref().unwrap().2[0], 1.0 / 6.0);
}

/// べき・階乗・添字の数は、つまみにしない（大きな数を入れて試すと、計算が終わらない）
#[test]
fn numbers_in_powers_are_not_tried() {
    let start = std::time::Instant::now();
    for (defs, row, first) in [
        ("u=(2^(3),1);;v=(1,2)", "u∧v", ["-", "row:u:2"]),
        ("u=(3!,1);;v=(1,2)", "u∧v", ["-", "row:u:1"]),
        ("u=(@sum(k,1,3)(k),1);;v=(1,2)", "u∧v", ["-", "row:u:2"]),
        ("V=ℝ^(2);;u=(4,1);;v=(1,2)", "u∧v", ["row:u:0", "row:u:1"]),
    ] {
        assert_eq!(keys(&page(defs).scene(row), 0)[..2], first, "{defs}");
    }
    // 時間を測るのではなく、止まらない計算に入っていないことの見張り
    assert!(start.elapsed().as_secs() < 60);
}

/// 前から図の無い行・ほかの読みの行には、図を足さない
#[test]
fn other_rows_have_no_picture() {
    for (defs, row) in [("", "p∧q"), ("", "x>0∧y>0"), ("u=(3,1);;v=(1,2)", "2(u∧v)"), ("u=(3,1);;v=(1,2)", "(u∧v)+1"), ("u=(3,1)", "u"), ("V=ℝ^(3)", "@dim {Lambda} ^(2)V")] {
        let s = page(defs).draw(row).scene;
        assert!(s.is_none_or(|s| choices(&s).is_empty()), "{row}");
    }
    assert!(page("").scene("e_1∧e_2+2e_1∧e_2").fills.is_empty());
    // 数のベクトルの和は、前からの値の絵のまま
    for row in ["u∧v+v∧a", "2(u∧v)"] {
        let s = page("u=(3,1,0);;v=(1,2,1);;a=(0,1,1)").solid().draw(row).scene;
        assert!(s.is_none_or(|s| choices(&s).is_empty()), "{row}");
    }
    assert!(page("V={vec_F}_3^(3)").scene("e_1∧e_2").fills.is_empty());
}

// ---- 2. 展開の表 ----

#[test]
fn four_cells_become_one_number() {
    let p = page("(ae_1+be_2)∧(ce_1+de_2)").with("a", 3.0).with("b", 1.0).with("c", 1.0).with("d", 2.0).set("extpic=table");
    let row = "(a e_1+b e_2)∧(c e_1+d e_2)";
    let s = p.scene(row);
    let f = s.frames.as_ref().unwrap();
    for part in ["4 個の升", "同じ e が重なる 2 個は 0", "入れ替えて符号を変え", "1 つの数: +5 e₁∧e₂"] {
        assert!(f.texts.iter().any(|t| t.contains(part)), "{part}: {:?}", f.texts);
    }
    let tags: Vec<&str> = s.arrows.iter().map(|a| a.tag.as_str()).collect();
    // 升ごとの行き先: 2 つ消え、1 つそのまま、1 つ入れ替え
    for (tag, n) in [("重なって消える", 2), ("そのまま", 1), ("入れ替えて −", 1), ("3·2 e₁∧e₂", 3), ("1·1 e₂∧e₁", 2), ("− 1·1", 1), ("5 e₁∧e₂", 1)] {
        assert_eq!(tags.iter().filter(|t| **t == tag).count(), n, "{tag}: {tags:?}");
    }
    // 初めに選んでいるのは、そのまま残る升。押すと、元の項が光る
    has(&s.notes.join(" "), "3 e₁");
    has(&s.notes.join(" "), "そのまま 6");
    let t = p.clone().set("extpic=table\nextpick=2").scene(row);
    has(&t.notes.join(" "), "入れ替えて −1 e₁∧e₂");
    assert_eq!(count(&s), count(&t));
    let u = p.clone().set("extpic=table\nextpick=3").scene(row);
    has(&u.notes.join(" "), "重なるので 0");
    // 光る見出しは、選んだ升の行と列
    let lit = |s: &Scene| s.fills.iter().find(|f| f.name.contains("元の項")).unwrap().points.clone();
    assert_ne!(lit(&s), lit(&t));
    // たたける升は 4 つ
    let tap = s.fills.iter().find(|f| f.pick == "extpick").unwrap();
    assert_eq!(tap.pieces, vec![0, 6, 12, 18]);
    // 符号が反対でも、0 でも、物の数は同じ
    for d in [-2.0, 1.0 / 3.0, 0.0] {
        assert_eq!(count(&p.clone().with("d", d).scene(row))[..3], count(&s)[..3], "{d}");
    }
    // 名前の行・数の行でも
    assert_eq!(choices(&page("u=(3,1);;v=(1,2)").set("extpic=table").scene("W=u∧v")), "area,table,none");
}

#[test]
fn nine_cells_become_three_numbers() {
    let s = page("u=(1,2,0);;v=(0,1,3)").set("extpic=table").scene("u∧v");
    let f = s.frames.as_ref().unwrap();
    has(f.texts.last().unwrap(), "3 つの数: +1 e₁∧e₂、+3 e₁∧e₃、+6 e₂∧e₃");
    let gone = s.arrows.iter().filter(|a| a.tag == "重なって消える").count();
    let turned = s.arrows.iter().filter(|a| a.tag == "入れ替えて −").count();
    assert_eq!((gone, turned), (3, 3));
}

#[test]
fn six_of_twenty_seven_terms_stay() {
    // 列 (2,0,1), (1,3,−1), (0,5,4) の行列式: 2(12+5) − 1(0−5) + 0 = 39
    let p = page("A=⟦2,1,0;0,3,5;1,-1,4⟧").set("extpic=terms");
    let s = p.scene("Ae_1∧Ae_2∧Ae_3");
    let f = s.frames.as_ref().unwrap();
    assert_eq!(f.texts.len(), 6);
    has(f.texts.last().unwrap(), "ここまでの和 39");
    assert_eq!(f.texts.iter().filter(|t| t.contains("−e₁∧e₂∧e₃")).count(), 3);
    assert_eq!(s.graphs[0].series[0].ys.last(), Some(&39.0));
    has(&labels(&s).join(" "), "+ 2·3·4 = 24");
    has(&labels(&s).join(" "), "合計 +39 e₁∧e₂∧e₃");
    // 選んだ項が使う成分は 3 つ。▶ の始めは、選んだ項
    assert_eq!(p.clone().set("extpic=terms\nextpick=4").scene("Ae_1∧Ae_2∧Ae_3").frames.unwrap().at, 4);
}

// ---- 3. 3 枚の壁への影・小行列式 ----

#[test]
fn shadows_have_the_coefficients_as_areas() {
    // u∧v = e₁∧e₂ + 3 e₁∧e₃ + 6 e₂∧e₃、面積 √(1+9+36) = √46
    let p = page("u=(1,2,0);;v=(0,1,3)").solid();
    for row in ["u∧v", "W=u∧v"] {
        let d = p.draw(row);
        has(&d.kind, "3 成分は (e₂∧e₃, e₃∧e₁, e₁∧e₂) の係数の順");
        let s = d.scene.unwrap();
        near(area(&s, "もとの平行四辺形"), 46f64.sqrt());
        let own = s.fills.iter().find(|f| f.name.contains("正の向き")).unwrap();
        for (k, want) in [1.0, 3.0, 6.0].into_iter().enumerate() {
            near(triangles(&own.points[18 * k..18 * (k + 1)]), want);
        }
        near(area(&s, "負の向き"), 0.0);
        for text in ["+1 e₁∧e₂", "+3 e₁∧e₃", "+6 e₂∧e₃", "面積 √46"] {
            assert!(labels(&s).contains(&text), "{text}: {:?}", labels(&s));
        }
        has(&s.notes.join(" "), "1² + 3² + 6² = 面積²（面積 √46）");
        assert_eq!(keys(&s, 0), ["row:u:0", "row:u:1", "row:u:2"]);
        // 影は壁の上（始めの向きから見て奥: x の小さい側・y の大きい側・z の小さい側）
        let wall: f64 = s.keep.iter().find(|k| k.0 == "extwall").unwrap().1.parse().unwrap();
        assert!(own.points[..18].chunks(3).all(|q| q[2] == -wall));
        assert!(own.points[18..36].chunks(3).all(|q| q[1] == wall));
        assert!(own.points[36..54].chunks(3).all(|q| q[0] == -wall));
    }
    // 係数を 1 つ負に: (1,2,0)∧(0,1,−3) = e₁∧e₂ − 3 e₁∧e₃ − 6 e₂∧e₃。面積は同じ
    let s = page("u=(1,2,0);;v=(0,1,-3)").solid().scene("u∧v");
    near(area(&s, "正の向き"), 1.0);
    near(area(&s, "負の向き"), 9.0);
    near(area(&s, "もとの平行四辺形"), 46f64.sqrt());
    assert!(labels(&s).contains(&"−6 e₂∧e₃"));
    has(&s.notes.join(" "), "1² + (−3)² + (−6)²");
    assert_eq!(count(&s), count(&p.scene("u∧v")));
    // 選んだ影
    let t = p.clone().set("extpick=2").scene("u∧v");
    has(&t.notes.join(" "), "2 番目と 3 番目の成分だけ");
    // つぶれたとき
    let z = page("u=(1,2,0);;v=(2,4,0)").solid().scene("u∧v");
    near(area(&z, "もとの平行四辺形"), 0.0);
    assert!(labels(&z).contains(&"面積 0"));
    assert_eq!(count(&z), count(&s));
}

#[test]
fn the_flat_view_shows_the_shadow_on_the_floor() {
    let s = page("u=(1,2,5);;v=(0,3,7)").scene("u∧v");
    near(area(&s, "正の向き"), 3.0);
    assert_eq!(s.labels[0].text, "+3 e₁∧e₂");
    // 奥行きの向きには動かさない
    assert_eq!(keys(&s, 0), ["row:u:0", "row:u:1", "-"]);
}

#[test]
fn a_minor_uses_its_rows_and_columns() {
    let p = page("A=⟦1,2;3,4;5,6⟧");
    for row in ["{Lambda} ^(2)A", "B={Lambda}^(2)A"] {
        let s = p.scene(row);
        assert_eq!(choices(&s), "minors,none");
        // 1·4−2·3 = −2、1·6−2·5 = −4、3·6−4·5 = −2
        let f = s.frames.as_ref().unwrap();
        assert_eq!(f.texts, ["A の行 1,2 と列 1,2 の小行列式 = 1·4 − 2·3 = −2", "A の行 1,3 と列 1,2 の小行列式 = 1·6 − 2·5 = −4", "A の行 2,3 と列 1,2 の小行列式 = 3·6 − 4·5 = −2"], "{row}");
        // 行 1,2 と列 1,2 の 4 つの成分が光る
        let light = s.fills.iter().position(|f| f.name.contains("使う成分")).unwrap();
        assert_eq!(s.fills[light].points.len(), 4 * 18);
        let t = p.clone().set("extpick=1").scene(row);
        assert_ne!(s.fills[light].points, t.fills[light].points);
        assert_eq!(t.frames.unwrap().at, 1);
        has(&t.notes.join(" "), "行 1,3");
    }
    // 名前を変え、3 次・横長でも
    let s = page("M=⟦1,0,2;0,3,1⟧").scene("{Lambda} ^(2)M");
    assert_eq!(s.frames.as_ref().unwrap().texts.len(), 3);
    has(&s.frames.unwrap().texts[2], "M の行 1,2 と列 2,3 の小行列式 = 0·1 − 2·3 = −6");
    let s = page("M=⟦1,0,2;0,3,1;1,1,1⟧").scene("{Lambda} ^(3)M");
    // 1(3−1) − 0 + 2(0−3) = −4
    has(&s.frames.unwrap().texts[0], "= −4");
    // もとの行列が残っていない写像・次数の大きすぎる行には、図が無い
    assert!(page("A=⟦1,2;3,4⟧").scene("{Lambda} ^(3)A").fills.is_empty());
}

// ---- 4. 体積 ----

#[test]
fn the_volume_is_base_times_height() {
    let p = page("u=(1,0,0);;v=(0,2,0);;w=(1,1,c)").solid();
    let row = "u∧v∧w";
    let at = |c: f64| p.clone().with("c", c).scene(row);
    // 底 2 × 高さ 3 = 6
    let s = at(3.0);
    assert_eq!(s.labels[0].text, "+6 e₁∧e₂∧e₃");
    assert!(labels(&s).contains(&"w の高さ 3"));
    has(&s.notes.join(" "), "右手の並び");
    // 平面に乗ると 0、越えると負
    let z = at(0.0);
    assert_eq!(z.labels[0].text, "0（1 次従属）");
    has(&z.notes.join(" "), "平面に乗っているので、体積は 0");
    let n = at(-1.5);
    assert_eq!(n.labels[0].text, "−3 e₁∧e₂∧e₃");
    assert!(labels(&n).contains(&"w の高さ −1.5"));
    has(&n.notes.join(" "), "左手の並び");
    assert_eq!(count(&s), count(&z));
    assert_eq!(count(&s), count(&n));
    // 3 本ともつかめ、w の高さはスライダー c
    assert_eq!(s.handles.len(), 3);
    assert_eq!(keys(&s, 2), ["row:w:0", "row:w:1", "param:c"]);
    // 見る 1 本を替える: u（v と w の平面から）。底 |v×w| = |(6,0,−2)| = 2√10、高さ 6/(2√10)
    let t = p.clone().with("c", 3.0).set("extone=1").scene(row);
    assert!(labels(&t).contains(&"u の高さ 0.9487"), "{:?}", labels(&t));
    // 残りの 2 本が平行
    let f = page("u=(1,0,0);;v=(2,0,0);;w=(1,1,1)").solid().scene(row);
    has(&f.notes.join(" "), "平行なので");
    assert_eq!(count(&f)[..4], count(&s)[..4]);
}

// ---- 5. 4 次元 ----

#[test]
fn a_mixed_element_is_not_drawn_as_one_plane() {
    let s = page("").scene("e_1∧e_2+e_3∧e_4");
    assert_eq!(choices(&s), "cards,world,none");
    // ξ₁₂ξ₃₄ − ξ₁₃ξ₂₄ + ξ₁₄ξ₂₃ = 1
    has(&s.notes.join(" "), "ξ₁₂ξ₃₄ − ξ₁₃ξ₂₄ + ξ₁₄ξ₂₃ = 1");
    assert!(labels(&s).contains(&"1 枚の面には戻せない"));
    assert!(!s.fills.iter().any(|f| f.name.contains("1 枚の面")));
    // 6 枚のカード
    for text in ["+1 e₁∧e₂", "0 e₁∧e₃", "0 e₁∧e₄", "0 e₂∧e₃", "0 e₂∧e₄", "+1 e₃∧e₄"] {
        assert!(labels(&s).contains(&text), "{text}");
    }
}

#[test]
fn a_simple_element_goes_back_to_one_plane() {
    // (e₁+e₂)∧(e₃−e₄) = e₁∧e₃ − e₁∧e₄ + e₂∧e₃ − e₂∧e₄、面積 √4 = 2
    let good = page("").scene("e_1∧e_3-e_1∧e_4+e_2∧e_3-e_2∧e_4");
    assert!(labels(&good).contains(&"1 枚の面。面積 2"), "{:?}", labels(&good));
    has(&good.notes.join(" "), "1 枚の面に戻せる");
    // 符号を 1 つ変えると戻せない: −(1)(1) + (−1)(1) = −2
    let bad = page("").scene("e_1∧e_3-e_1∧e_4+e_2∧e_3+e_2∧e_4");
    has(&bad.notes.join(" "), "= −2（戻せる元では 0）");
    assert!(!bad.fills.iter().any(|f| f.name.contains("1 枚の面")));
    // もう 1 組: e₁∧(2e₂+3e₄)
    assert!(labels(&page("").scene("2e_1∧e_2+3e_1∧e_4")).contains(&"1 枚の面。面積 √13"));
    has(&page("").scene("2e_1∧e_2+3e_3∧e_4").notes.join(" "), "= 6（戻せる元では 0）");
    // スライダーで、戻せる所と戻せない所が替わる: p q = k
    let p = page("{xi}=e_1∧e_2+p e_1∧e_3+q e_2∧e_4+k e_3∧e_4").with("p", 2.0).with("q", 1.0);
    let row = "{xi}=e_1∧e_2+p e_1∧e_3+q e_2∧e_4+k e_3∧e_4";
    assert!(p.clone().with("k", 2.0).scene(row).fills.iter().any(|f| f.name.contains("1 枚の面")));
    assert!(!p.clone().with("k", 1.0).scene(row).fills.iter().any(|f| f.name.contains("1 枚の面")));
}

#[test]
fn two_vectors_in_four_dimensions() {
    // (1,2,0,1)∧(0,1,3,2): 係数 1, 3, 2, 6, 3, −3。2 乗の和 1+9+4+36+9+9 = 68
    let s = page("u=(1,2,0,1);;v=(0,1,3,2)").scene("u∧v");
    assert_eq!(choices(&s), "cards,world,table,none");
    for text in ["+1 e₁∧e₂", "+3 e₁∧e₃", "+2 e₁∧e₄", "+6 e₂∧e₃", "+3 e₂∧e₄", "−3 e₃∧e₄", "1 枚の面。面積 2√17"] {
        assert!(labels(&s).contains(&text), "{text}: {:?}", labels(&s));
    }
    // カードの中の矢先は、その 2 つの成分をつかむ（e₃∧e₄ のカードなら 3 番目と 4 番目）
    assert_eq!(s.handles.len(), 12);
    assert_eq!(keys(&s, 10), ["row:u:2", "row:u:3", "-"]);
    // 影の面積の割合は、係数の割合
    let own = s.fills.iter().find(|f| f.name.contains("正の向き")).unwrap();
    near(triangles(&own.points[54..72]) / triangles(&own.points[..18]), 6.0);
    // 番号の飛んだ、大きい次元: 出てくる座標だけ
    let s = page("").scene("e_1∧e_90");
    assert_eq!(labels(&s).iter().filter(|t| t.contains("e₁∧e₉₀")).count(), 1);
}

// ---- 6. 近づく 2 点 ----

#[test]
fn a_difference_divided_by_its_step() {
    // γ(t) = (t, t²)、γ(1+h)−γ(1) = (h, 2h+h²)。(1,1) との外積は h − 2h − h² = −h − h²。割ると −1 − h → −1
    let p = page("{gamma}(t)=(t,t^(2));;v=(1,1)").with("c", 1.0);
    let row = "({gamma}(c+h)-{gamma}(c))∧v";
    let s = p.clone().with("h", 0.5).scene(row);
    assert_eq!(choices(&s), "quotient,area,table,none");
    has(shares(&s)[0], "e₁∧e₂ の係数 −0.75。h で割ると −1.5。h → 0 で −1 へ");
    // 割った平行四辺形の面積は 1.5、細いほうは 0.75
    near(area(&s, "h で割った"), 1.5);
    near(area(&s, "2 点の差で作った平行四辺形（負の向き）"), 0.75);
    // h が負でも、割った値は続く
    has(shares(&p.clone().with("h", -0.5).scene(row))[0], "係数 0.25。h で割ると −0.5。h → 0 で −1 へ");
    let z = p.clone().with("h", 0.0).scene(row);
    has(shares(&z)[0], "h = 0 では割れない。h → 0 で −1 へ");
    assert_eq!(count(&z), count(&s));
    // 小さなグラフ: h = 0 だけ値が無い
    let g = &s.graphs[0];
    assert_eq!(g.series.len(), 2);
    assert_eq!(g.series[1].ys.iter().filter(|y| y.is_nan()).count(), 1);
    let k = g.xs.iter().position(|x| (x - 0.5).abs() < 1e-12).unwrap();
    near(g.series[0].ys[k], -0.75);
    near(g.series[1].ys[k], -1.5);
}

#[test]
fn a_difference_on_other_curves() {
    // 円: γ' = (−sin c, cos c)。(1,0) との外積は −cos c
    let p = page("g(t)=(cos(t),sin(t));;v=(1,0)").with("c", 0.0);
    let s = p.clone().with("k", 0.1).scene("(g(c+k)-g(c))∧v");
    has(shares(&s)[0], "k → 0 で −1 へ");
    // 名前の行・因子の順を逆に・空間の曲線
    has(shares(&p.clone().with("k", 0.1).scene("W=v∧(g(c+k)-g(c))"))[0], "k → 0 で 1 へ");
    let q = page("g(t)=(t,t^(2),t^(3));;v=(1,1,0)").with("c", 1.0).with("s", 0.5).solid().scene("(g(c+s)-g(c))∧v");
    assert_eq!(choices(&q), "quotient,shadows,table,none");
    // γ' = (1,2,3): (1,2,3)∧(1,1,0) = (1−2) e₁∧e₂ + (0−3) e₁∧e₃ + (0−3) e₂∧e₃
    for (k, want) in ["s → 0 で −1 へ", "s → 0 で −3 へ", "s → 0 で −3 へ"].iter().enumerate() {
        has(shares(&q)[k], want);
    }
    // 2 点を名前で決めても
    let r = page("P=(1,1);;Q=(1+h,(1+h)^(2));;v=(1,1)").with("h", 0.5).scene("(Q-P)∧v");
    has(shares(&r)[0], "h → 0 で −1 へ");
}

/// 差で書いていない・0 へ近づかない・間隔でない文字のときは、割らない
#[test]
fn not_every_slider_is_a_step() {
    for (defs, row) in [
        ("", "(h,0)∧(0,1)"),
        ("u=(h,0);;v=(0,1)", "u∧v"),
        ("", "((h+1,0)-(2,0))∧(0,1)"),
        ("g(t)=(t,t^(2));;v=(1,1)", "(g(c+h)-g(1))∧v"),
        ("g(t)=(t,t^(2));;v=(1,1)", "(g(c+h)+g(c))∧v"),
    ] {
        let s = page(defs).with("h", 0.5).with("c", 1.0).scene(row);
        assert_eq!(choices(&s), "area,table,none", "{defs} {row}");
    }
}

// ---- どの図でも ----

/// スライダーで動かしている間、図の置き場所を覚えていれば、表やカードの枠は動かない
#[test]
fn boards_stay_where_they_are() {
    let p = page("u=(a,1,0,1);;v=(0,1,3,2)");
    let first = p.clone().with("a", 1.0).scene("u∧v");
    let kept = first.keep.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("\n");
    let frame = |s: &Scene| s.lines.iter().find(|l| l.role == Role::Faint).unwrap().points.iter().filter(|x| x.is_finite()).copied().collect::<Vec<_>>();
    let moved = p.with("a", 4.0).set(&kept).scene("u∧v");
    assert_eq!(frame(&first), frame(&moved));
    assert!(moved.keep.is_empty());
}

/// ▶ のある図は、始めのコマが、層に入れておいた絵と同じ
#[test]
fn the_first_frame_is_the_still_picture() {
    let u = page("u=(1,2,0);;v=(0,1,3)");
    for (s, name) in [(u.clone().solid().scene("u∧v"), "影"), (u.clone().set("extpic=table").scene("u∧v"), "表"), (page("A=⟦1,2;3,4;5,6⟧").scene("{Lambda} ^(2)A"), "升")] {
        let f = s.frames.as_ref().unwrap();
        for t in &f.tracks {
            let n = t.data.len() / f.times.len();
            let own = &t.data[f.at * n..(f.at + 1) * n];
            let still = match t.target {
                Target::Fills(k) => &s.fills[k].points,
                Target::Lines(k) => &s.lines[k].points,
                _ => continue,
            };
            assert!(own.iter().zip(still).all(|(a, b)| a == b || a.is_nan() && b.is_nan()), "{name}");
        }
    }
}

// ---- EX7: 3 次の元の札・因子を書いていない元・書いていない 1 の係数 ----

#[test]
fn a_three_vector_in_four_dimensions_has_cards() {
    // e₁∧e₂∧(e₃ + e₄): (1,2,3) と (1,2,4) の係数が 1、ほかの 2 枚は 0。体積 √2
    let s = page("").scene("e_1∧e_2∧e_3+e_1∧e_2∧e_4");
    assert_eq!(choices(&s), "solids,world,none");
    let l = labels(&s);
    for part in ["+1 e₁∧e₂∧e₃", "+1 e₁∧e₂∧e₄", "0 e₁∧e₃∧e₄", "0 e₂∧e₃∧e₄", "体積 √2"] {
        assert!(l.contains(&part), "{part}: {l:?}");
    }
    has(&s.notes.join("/"), "ベクトル 3 本の外積に戻せる");
    // 符号は色と札で。向きを変えると、負の塗りに
    let t = page("V=ℝ^(4)").scene("e_2∧e_1∧e_3");
    assert!(labels(&t).contains(&"−1 e₁∧e₂∧e₃"), "{:?}", labels(&t));
    assert!(area(&t, "負の向き") > 0.0 && area(&t, "正の向き") == 0.0);
    // 5 次元の、戻せない元 e₁∧(e₂∧e₃ + e₄∧e₅)
    let m = page("V=ℝ^(5)").scene("e_1∧e_2∧e_3+e_1∧e_4∧e_5");
    assert_eq!(m.labels.len(), 11);
    assert!(labels(&m).contains(&"ベクトル 3 本の外積には戻せない"));
    // 3 本を書いたもの・スライダーで動く元も、物の数は同じ
    let p = page("V=ℝ^(4);;{xi}=a*e_1∧e_2∧e_3+e_1∧e_2∧e_4");
    let row = "{xi}=a*e_1∧e_2∧e_3+e_1∧e_2∧e_4";
    let all: Vec<[usize; 6]> = [-2.0, 0.0, 3.0].iter().map(|a| count(&p.clone().with("a", *a).scene(row))).collect();
    assert_eq!((all[0], all[1]), (all[1], all[2]));
    let w = page("u=(1,0,0,1);;v=(0,1,0,0);;w=(0,0,2,0)").scene("u∧v∧w");
    // u∧v∧w = 2e₁∧e₂∧e₃ + e₄∧e₂∧(2e₃) = 2e₁₂₃ + 2e₂₃₄（e₄∧e₂∧e₃ は偶置換）
    let l = labels(&w);
    assert!(l.contains(&"+2 e₁∧e₂∧e₃") && l.contains(&"+2 e₂∧e₃∧e₄"), "{l:?}");
    // 3 次元の 3 本は、今までの平行六面体
    assert_eq!(choices(&page("u=(1,0,0);;v=(0,1,0);;w=(0,0,2)").solid().scene("u∧v∧w")), "solid,terms,none");
}

#[test]
fn an_element_of_space_without_factors_is_drawn() {
    // e₁∧e₂ + e₁∧e₃ = e₁∧(e₂ + e₃): 面積 √2、3 枚の影は 1, 1, 0
    let s = page("").solid().scene("e_1∧e_2+e_1∧e_3");
    assert_eq!(choices(&s), "shadows,none");
    near(area(&s, "もとの平行四辺形"), 2f64.sqrt());
    near(area(&s, "壁への射影（正の向き）"), 2.0);
    let l = labels(&s);
    assert!(l.contains(&"+1 e₁∧e₂") && l.contains(&"+1 e₁∧e₃") && l.contains(&"面積 √2"), "{l:?}");
    // どの数で動くか決まらない組なので、つかむ点は無い
    assert!(s.handles.is_empty());
    // 名前の行・符号を変えたもの
    let t = page("").solid().scene("{xi}=2e_1∧e_2-e_2∧e_3");
    near(area(&t, "もとの平行四辺形"), 5f64.sqrt());
    near(area(&t, "壁への射影（負の向き）"), 1.0);
    // 打ち消して 0 になる元に、面は描かない
    let z = page("V=ℝ^(3)").solid().scene("e_1∧e_2+e_2∧e_1");
    assert!(z.fills.is_empty() && z.arrows.is_empty());
}

#[test]
fn a_coefficient_of_one_can_be_grabbed() {
    // 書いていない 1 は、基本のベクトルの番号で言う。同じ行の書いてある係数も、番号がずれないように同じ言い方
    let s = page("u=3e_1+e_2;;v=e_1+2e_2").scene("u∧v");
    assert_eq!(writes(&s, 0), vec![Some(("basis:u:0".into(), 3.0, vec![1.0, 0.0, 0.0])), Some(("basis:u:1".into(), 1.0, vec![0.0, 1.0, 0.0])), None]);
    assert_eq!(writes(&s, 1), vec![Some(("basis:v:0".into(), 1.0, vec![1.0, 0.0, 0.0])), Some(("basis:v:1".into(), 2.0, vec![0.0, 1.0, 0.0])), None]);
    // 引いてある e₂ の係数は −1。書いてある −4 も、符号ごと
    let s = page("u=e_1-e_2;;v=e_1-4e_2").scene("u∧v");
    assert_eq!(writes(&s, 0)[1], Some(("basis:u:1".into(), -1.0, vec![0.0, 1.0, 0.0])));
    assert_eq!(writes(&s, 1)[1], Some(("basis:v:1".into(), -4.0, vec![0.0, 1.0, 0.0])));
    // 図の行に書いてあるもの
    let s = page("").scene("(e_1+2e_2)∧(3e_1+e_2)");
    assert_eq!(keys(&s, 0)[..2], ["basis::0", "basis::1"]);
    assert_eq!(keys(&s, 1)[..2], ["basis::2", "basis::3"]);
    // 係数が全部書いてあれば、今までどおり数の番号
    assert_eq!(keys(&page("u=3e_1+4e_2;;v=(1,2)").scene("u∧v"), 0)[..2], ["row:u:0", "row:u:1"]);
    // 文字の係数の付いた e₂ は、文字のほうを動かす
    let s = page("u=e_1+a e_2;;v=(1,2)").with("a", 2.0).scene("u∧v");
    assert_eq!(keys(&s, 0)[..2], ["basis:u:0", "param:a"]);
}
