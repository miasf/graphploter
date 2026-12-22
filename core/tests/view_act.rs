//! 図形への行列・写像の作用と、その繰り返し（文書 25 の FV6）のテスト。中身は `core/src/views/act.rs`、計算の芯のテストは `core/fieldnum/`。
//! 書き方の見本は `core/tests/view_probe.rs`、図を文の並びで書く道具 `Sheet` は `core/tests/common/view.rs`。流すのは
//! `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(view_act)' < /dev/null`
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Layer, Palette, Part, Scene, P3};
use graph_core::timing;
use view::{points, Sheet};

/// 対称の軸に乗らない小さな円板（中心 (2, 0.7)・半径 1/4）
const DISK: &str = "S=⦃(x,y)∣(x-2)^2+(y-0.7)^2<=1/16⦄";
const TURN: &str = "r(x,y)=(-y,x)";
const FLIP: &str = "s(x,y)=(x,-y)";

/// 図 1 枚の、最後の行の絵
fn last(rows: &[&str]) -> Scene {
    Sheet::new(rows).scene(rows.len() - 1)
}

/// かたまりごとの頂点（切れ目は除く）
fn pieces(layer: &Layer) -> Vec<Vec<P3>> {
    let p = points(layer);
    (0..layer.pieces.len())
        .map(|j| {
            let end = layer.pieces.get(j + 1).map_or(p.len(), |&e| e as usize);
            p[layer.pieces[j] as usize..end].iter().copied().filter(|q| q[0].is_finite()).collect()
        })
        .collect()
}

/// かたまりの範囲の中心（円板なら円の中心）
fn middle(p: &[P3]) -> P3 {
    [0, 1, 2].map(|k| {
        let (a, b) = p.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), q| (a.min(q[k]), b.max(q[k])));
        (a + b) / 2.0
    })
}

fn area(p: &[P3]) -> f64 {
    p.chunks_exact(3).map(|t| ((t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[1][1] - t[0][1]) * (t[2][0] - t[0][0])).abs() / 2.0).sum()
}

/// 点の並びを、順に依らずに比べる
fn same_points(mut a: Vec<P3>, mut b: Vec<P3>, tol: f64) {
    assert_eq!(a.len(), b.len());
    let key = |p: &P3| p.map(|v| (v / 0.01).round() as i64);
    a.sort_by_key(key);
    b.sort_by_key(key);
    for (p, q) in a.iter().zip(&b) {
        assert!((0..3).all(|k| (p[k] - q[k]).abs() <= tol), "{p:?} と {q:?}");
    }
}

fn has(s: &Scene, text: &str) {
    assert!(s.kind.contains(text) || s.notes.iter().any(|n| n.contains(text)), "「{text}」が無い: {} / {:?}", s.kind, s.notes);
}

#[test]
fn a_square_has_eight_symmetries() {
    let s = last(&[DISK, TURN, FLIP, "{act}(S,r,s)"]);
    assert_eq!(s.feature, "act");
    has(&s, "8 個で閉じた（群の大きさ 8）");
    // 1・r, r⁻¹, s・r², rs, r⁻¹s・r²s
    has(&s, "1, 3, 3, 1");
    let disks = pieces(&s.fills[0]);
    let (a, b) = (2.0, 0.7);
    let hand = [[a, b], [-a, b], [a, -b], [-a, -b], [b, a], [-b, a], [b, -a], [-b, -a]].map(|p| [p[0], p[1], 0.0]).to_vec();
    same_points(disks.iter().map(|d| middle(d)).collect(), hand, 2e-3);
    for d in &disks {
        assert!((area(d) - std::f64::consts::PI / 16.0).abs() < 2e-3, "{}", area(d));
    }
    // もとの図形と、道の札（外側の写像から）
    assert_eq!(s.fills[0].tags[0], "もとの図形 S");
    assert!(s.fills[0].tags.iter().any(|t| t == "r⁻¹") && s.fills[0].tags.iter().any(|t| t == "s r r"), "{:?}", s.fills[0].tags);
}

#[test]
fn tags_tell_the_way_from_the_original() {
    let s = last(&["S=(1,0)", "p(x,y)=(x+1,y)", TURN, "{act}(S,p,r)"]);
    // r p S = r(2, 0) = (0, 2)、p r S = p(0, 1) = (1, 1)
    let (at, tags) = (points(&s.points[0]), &s.points[0].tags);
    let find = |t: &str| at[tags.iter().position(|x| x.split(" = ").any(|w| w == t)).unwrap_or_else(|| panic!("{t} が無い"))];
    let near = |p: P3, q: [f64; 2]| assert!((p[0] - q[0]).abs() < 1e-12 && (p[1] - q[1]).abs() < 1e-12, "{p:?} {q:?}");
    near(find("r p"), [0.0, 2.0]);
    near(find("p r"), [1.0, 1.0]);
}

#[test]
fn a_petal_on_the_mirror_is_counted_twice_but_drawn_once() {
    // 60° の回転と裏返しで 12 個。軸に乗った楕円は、裏返しても同じ形なので 6 枚
    let sheet = Sheet::new(&["S=⦃(x,y)∣(x-2)^2+4y^2<=1/4⦄", "r(x,y)=((x-sqrt(3)y)/2,(sqrt(3)x+y)/2)", FLIP, "{act}(S,r,s)"]);
    let s = sheet.scene(3);
    has(&s, "12 個で閉じた（群の大きさ 12）");
    has(&s, "形は 6 個");
    // ▶ の終わりは、新しい形の出ない長さ 4 まで（閉じた 12 個の全部）
    let frames = s.frames.as_ref().unwrap();
    assert_eq!((frames.times.len(), frames.texts[4].as_str()), (5, "語の長さ 4 まで: 写し 12 個"));
    assert_eq!(s.fills[0].pieces.len(), 6);
    assert!(s.fills[0].tags[0].contains("もとの図形 S = s"), "{}", s.fills[0].tags[0]);
}

#[test]
fn two_turns_of_the_cube_make_twenty_four() {
    let ball = "S=⦃(x,y,z)∣(x-3)^2+(y-1)^2+(z-2)^2<=1/9⦄";
    let s = Sheet::new(&[ball, "a(x,y,z)=(x,-z,y)", "b(x,y,z)=(-y,x,z)", "{act}(S,a,b)"]).solid().scene(3);
    has(&s, "24 個で閉じた（群の大きさ 24）");
    let mut hand = Vec::new();
    // 立方体の回転: 符号つきの並べ替えのうち、行列式 1 のもの
    for (perm, sign) in [([0, 1, 2], 1.0), ([1, 2, 0], 1.0), ([2, 0, 1], 1.0), ([0, 2, 1], -1.0), ([2, 1, 0], -1.0), ([1, 0, 2], -1.0)] {
        for bits in 0..8 {
            let e = [0, 1, 2].map(|k| if bits >> k & 1 == 1 { -1.0 } else { 1.0 });
            if e[0] * e[1] * e[2] * sign > 0.0 {
                hand.push([0, 1, 2].map(|k| e[k] * [3.0, 1.0, 2.0][perm[k]]));
            }
        }
    }
    same_points(pieces(&s.fills[0]).iter().map(|p| middle(p)).collect(), hand, 0.02);
}

#[test]
fn shifts_grow_by_four_n() {
    let s = Sheet::new(&["S=(0,0)", "p(x,y)=(x+1,y)", "q(x,y)=(x+1/2,y+1)", "{act}(S,p,q)"]).set("length", 5).scene(3);
    has(&s, "1, 4, 8, 12, 16, 20");
    // 1 + 4(1 + … + 5) = 61
    has(&s, "語の長さ 5 まで 61 個");
    assert_eq!(s.points[0].len(), 61);
    let frames = s.frames.unwrap();
    assert_eq!(frames.times, [0.0, 1.0, 2.0, 3.0, 4.0, 5.0]);
    assert_eq!(frames.at, 5);
    let shown = frames.tracks.iter().find(|t| t.part == Part::Shown).unwrap();
    assert_eq!(shown.data, [0.0, 1.0, 0.0, 5.0, 0.0, 13.0, 0.0, 25.0, 0.0, 41.0, 0.0, 61.0]);
    // 語の長さごとの色
    assert_eq!((s.points[0].palette, s.points[0].values[60]), (Palette::Class, 5.0));
}

/// 整数の 2×2 行列（符号は同一視）で数えた、語の長さごとの新しい写しの数（生成元 T・T⁻¹・S）
fn modular(length: usize) -> Vec<usize> {
    let normal = |m: [i64; 4]| if m.iter().find(|v| **v != 0).is_some_and(|v| *v < 0) { m.map(|v| -v) } else { m };
    let mut seen = std::collections::BTreeSet::from([[1i64, 0, 0, 1]]);
    let (mut level, mut counts) = (vec![[1i64, 0, 0, 1]], vec![1]);
    for _ in 0..length {
        let mut next = Vec::new();
        for m in &level {
            for g in [[1i64, 1, 0, 1], [1, -1, 0, 1], [0, -1, 1, 0]] {
                let p = normal([g[0] * m[0] + g[1] * m[2], g[0] * m[1] + g[1] * m[3], g[2] * m[0] + g[3] * m[2], g[2] * m[1] + g[3] * m[3]]);
                if seen.insert(p) {
                    next.push(p);
                }
            }
        }
        counts.push(next.len());
        level = next;
    }
    counts
}

#[test]
fn the_upper_half_plane_is_tiled_without_overlap() {
    let set = "S=⦃(x,y)∣-1/2<=x<=1/2,x^2+y^2>=1,y>0⦄";
    let mut sheet = Sheet::new(&[set, "f(z)=z+1", "g(z)=-1/z", "{act}(S,f,g)"]).set("length", 9);
    sheet.view = [-2.0, 2.0, -0.5, 2.5, -2.0, 2.0];
    let s = sheet.scene(3);
    let counts = modular(9);
    has(&s, &counts.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(", "));
    has(&s, &format!("語の長さ 9 まで {} 個", counts.iter().sum::<usize>()));
    // 敷き詰め: 点ごとに、覆うタイルはちょうど 1 枚
    let tiles = pieces(&s.fills[0]);
    let inside = |t: &[P3], x: f64, y: f64| {
        t.chunks_exact(3).any(|t| {
            let side = |a: P3, b: P3| (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]);
            let (p, q, r) = (side(t[0], t[1]), side(t[1], t[2]), side(t[2], t[0]));
            (p >= 0.0 && q >= 0.0 && r >= 0.0) || (p <= 0.0 && q <= 0.0 && r <= 0.0)
        })
    };
    for (x, y) in [(0.123, 1.234), (0.123, 0.61), (0.317, 0.83), (-0.71, 0.52), (1.13, 0.77), (0.021, 0.31), (-1.31, 1.9), (0.23, 0.9)] {
        assert_eq!(tiles.iter().filter(|t| inside(t, x, y)).count(), 1, "({x}, {y})");
    }
    // −1/z の写し（長さ 1）の縁は、円 |z| = 1 の下側と、(±1, 0) を通る半径 1 の円の内側に無い: (0, 1) から下で 0 に向かって細くなる
    let g = &tiles[s.fills[0].tags.iter().position(|t| t == "g").unwrap()];
    assert!(g.iter().all(|p| p[0].hypot(p[1]) <= 1.0 + 1e-3 && (p[0] - 1.0).hypot(p[1]) >= 1.0 - 3e-3 && (p[0] + 1.0).hypot(p[1]) >= 1.0 - 3e-3));
}

#[test]
fn names_letters_and_order_do_not_matter() {
    let base = last(&[DISK, TURN, FLIP, "{act}(S,r,s)"]);
    let centers = |s: &Scene| pieces(&s.fills[0]).iter().map(|p| middle(p)).collect::<Vec<_>>();
    for rows in [
        // 並びを替える・名前を替える・変数の文字を替える
        [DISK, TURN, FLIP, "{act}(S,s,r)"],
        ["A=⦃(x,y)∣(x-2)^2+(y-0.7)^2<=1/16⦄", "k(x,y)=(-y,x)", "m(x,y)=(x,-y)", "{act}(A,k,m)"],
        [DISK, "r(u,v)=(-v,u)", "s(p,q)=(p,-q)", "{act}(S,r,s)"],
        // 複素数の関数で書いた同じ写像
        [DISK, "r(z)=i z", "s(w)=conj(w)", "{act}(S,r,s)"],
        // 式をその場で書く
        [DISK, TURN, FLIP, "{act}(S,(-y,x),(x,-y))"],
        [DISK, TURN, FLIP, "{act}(S,i z,s)"],
    ] {
        let s = last(&rows);
        has(&s, "8 個で閉じた（群の大きさ 8）");
        same_points(centers(&s), centers(&base), 5e-3);
    }
}

#[test]
fn matrices_are_maps_too() {
    let s = last(&[DISK, "R=⟦0,-1;1,0⟧", "{act}(S,R)"]);
    has(&s, "4 個で閉じた（群の大きさ 4）");
}

#[test]
fn trivial_and_repeated_maps() {
    // 恒等写像だけ: もとの図形 1 個
    let s = last(&[DISK, "k(x,y)=(x,y)", "{act}(S,k)"]);
    has(&s, "1 個で閉じた（群の大きさ 1）");
    assert_eq!(s.fills[0].pieces.len(), 1);
    // 同じ写像を 2 回渡しても同じ
    let s = last(&[DISK, TURN, "{act}(S,r,r)"]);
    has(&s, "4 個で閉じた（群の大きさ 4）");
    has(&s, "1, 2, 1");
}

#[test]
fn maps_without_an_inverse_go_forward_only() {
    // 横の軸へ潰す写像: S と、その影の 2 個で閉じる。群ではない
    let s = last(&["S=(2,1)", "h(x,y)=(x,0)", "{act}(S,h)"]);
    has(&s, "2 個で閉じた");
    has(&s, "h は逆が求まらないので");
    assert!(!s.kind.contains("群"), "{}", s.kind);
    same_points(points(&s.points[0]), vec![[2.0, 1.0, 0.0], [2.0, 0.0, 0.0]], 1e-12);
    // z² は正の語だけ: 1/2 → 1/4 → 1/16 → 1/256
    let s = Sheet::new(&["S=(1/2,0)", "f(z)=z^2", "{act}(S,f)"]).set("length", 3).scene(2);
    has(&s, "f は逆が求まらないので");
    same_points(points(&s.points[0]), vec![[0.5, 0.0, 0.0], [0.25, 0.0, 0.0], [0.0625, 0.0, 0.0], [1.0 / 256.0, 0.0, 0.0]], 1e-12);
}

#[test]
fn curved_maps_and_their_inverse() {
    // (x, x² − y) は自分が自分の逆、左右の裏返しと合わせて 4 個。(1, 0.25) → (1, 0.75)
    let s = last(&["S=(1,0.25)", "k(x,y)=(x,x^2-y)", "m(x,y)=(-x,y)", "{act}(S,k,m)"]);
    has(&s, "4 個で閉じた（群の大きさ 4）");
    same_points(points(&s.points[0]), vec![[1.0, 0.25, 0.0], [1.0, 0.75, 0.0], [-1.0, 0.25, 0.0], [-1.0, 0.75, 0.0]], 1e-12);
    // エノン写像 (1 − 1.4x² + y, 0.3x) の逆は (Y/0.3, X − 1 + 1.4 (Y/0.3)²)
    let s = Sheet::new(&["S=(0.1,0.2)", "h(x,y)=(1-1.4x^2+y,0.3x)", "{act}(S,h)"]).set("length", 1).scene(2);
    assert!(!s.notes.iter().any(|n| n.contains("逆が求まらない")), "{:?}", s.notes);
    let back = 0.2 / 0.3;
    same_points(points(&s.points[0]), vec![[0.1, 0.2, 0.0], [1.0 - 0.014 + 0.2, 0.03, 0.0], [back, 0.1 - 1.0 + 1.4 * back * back, 0.0]], 1e-6);
    // 反転 p/|p|²: 円の外の円板が中へ。中心 (2, 0)・半径 1/2 の円は、直径の両端 1.5・2.5 → 2/3・2/5
    // 描く細かさは画面の幅で決まるので、近くで見る
    let mut near = Sheet::new(&["S=⦃(x,y)∣(x-2)^2+y^2<=1/4⦄", "j(x,y)=(x/(x^2+y^2),y/(x^2+y^2))", "{act}(S,j)"]);
    near.view = [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0];
    let s = near.scene(2);
    has(&s, "2 個で閉じた（群の大きさ 2）");
    let disks = pieces(&s.fills[0]);
    assert!((middle(&disks[1])[0] - 8.0 / 15.0).abs() < 1e-3);
    assert!((area(&disks[1]) - std::f64::consts::PI * (2.0f64 / 15.0).powi(2)).abs() < 2e-3);
}

#[test]
fn irrational_turns_stop_by_length_or_time() {
    let rows = ["S=(1,0)", "r(x,y)=(x cos(1)-y sin(1),x sin(1)+y cos(1))", "{act}(S,r)"];
    let s = Sheet::new(&rows).set("length", 50).scene(2);
    has(&s, "語の長さ 50 まで 101 個");
    has(&s, "閉じていません");
    // 既定（長さを決めない）でも止まる
    has(&last(&rows), "閉じていません");
    // とても長い指定は、時間で区切って、どこまで描いたかを知らせる
    timing::forget_all();
    timing::set_work_slice(30.0);
    let long = Sheet::new(&rows).set("length", 1_000_000_000);
    let first = {
        let _slice = timing::begin_slice();
        let s = long.scene(2);
        assert!(timing::take_unfinished().contains("語の長さ"));
        s.points[0].len()
    };
    let second = {
        let _slice = timing::begin_slice();
        long.scene(2).points[0].len()
    };
    timing::set_work_slice(timing::DEFAULT_WORK_SLICE_MS);
    assert!(first > 1 && second > first, "{first} → {second}");
}

#[test]
fn sliders_are_noticed() {
    let sheet = Sheet::new(&["S=(1,0)", "r(x,y)=(x cos(2 pi/n)-y sin(2 pi/n),x sin(2 pi/n)+y cos(2 pi/n))", "{act}(S,r)"]);
    for n in [3.0, 7.0, 12.0] {
        has(&sheet.clone().param("n", n).scene(2), &format!("{n} 個で閉じた"));
    }
    let l = sheet.param("n", 5.0).read(2).unwrap();
    assert!(l.used_params.iter().any(|p| p == "n"), "{:?}", l.used_params);
    assert!(l.used.iter().any(|p| p == "S") && l.used.iter().any(|p| p == "r"), "{:?}", l.used);
}

#[test]
fn curves_keep_their_shape() {
    // 曲線 (t, t²)（0 ≤ t ≤ 2π の既定の範囲）を裏返す
    let s = last(&["c(t)=(cos(t)+3,sin(t))", "m(x,y)=(-x,y)", "{act}(c,m)"]);
    has(&s, "2 個で閉じた（群の大きさ 2）");
    let circles = pieces(&s.lines[0]);
    assert_eq!(circles.len(), 2);
    assert!(circles[1].iter().all(|p| ((p[0] + 3.0).hypot(p[1]) - 1.0).abs() < 1e-3));
    // 曲がる写像でも、線の間の点まで合う（ずれは画面の幅 20 の 0.04 % ほど。もとの線を減らす分と合わせて）: 1/z で、中心 3・半径 1 の円は中心 3/8・半径 1/8 の円
    let s = last(&["c(t)=(cos(t)+3,sin(t))", "g(z)=1/z", "{act}(c,g)"]);
    let circles = pieces(&s.lines[0]);
    assert!(circles[1].iter().all(|p| ((p[0] - 0.375).hypot(p[1]) - 0.125).abs() < 0.01));
}

#[test]
fn colors_by_the_last_map_and_by_the_side() {
    let sheet = Sheet::new(&["S=(2,1)", TURN, FLIP, "{act}(S,r,s)"]);
    // 裏返った写しは 8 個のうち 4 個
    let s = sheet.clone().set("color", "flip").scene(3);
    assert_eq!(s.points[0].values.iter().filter(|v| **v == 1.0).count(), 4);
    let s = sheet.clone().set("color", "last").scene(3);
    assert_eq!((s.points[0].values[0], s.points[0].palette), (0.0, Palette::Class));
    assert!(s.points[0].values.iter().any(|v| *v == 1.0) && s.points[0].values.iter().any(|v| *v == 2.0));
    assert!(sheet.set("color", "none").scene(3).points[0].values.is_empty());
}

#[test]
fn copies_off_the_screen_are_counted_only() {
    let s = Sheet::new(&["S=(0,0)", "p(x,y)=(x+4,y)", "{act}(S,p)"]).set("length", 10).scene(2);
    // −40, …, 40 の 21 個のうち、画面 ±10 の中は −8, −4, 0, 4, 8
    has(&s, "語の長さ 10 まで 21 個");
    has(&s, "16 個は描いていません");
    assert_eq!(s.points[0].len(), 5);
    // 画面を遠くへ動かしても、もとの図形は欠けない
    let mut far = Sheet::new(&[DISK, "p(x,y)=(x+4,y)", "{act}(S,p)"]).set("length", 30);
    far.view = [95.0, 105.0, -5.0, 5.0, -5.0, 5.0];
    let s = far.scene(2);
    same_points(pieces(&s.fills[0]).iter().map(|p| middle(p)).collect(), vec![[98.0, 0.7, 0.0], [102.0, 0.7, 0.0]], 5e-3);
}

#[test]
fn clear_messages_for_mistakes() {
    let e = |rows: &[&str]| Sheet::new(rows).error(rows.len() - 1);
    let of = |text: String, part: &str| assert!(text.contains(part), "「{part}」が無い: {text}");
    of(e(&[TURN, "{act}(S,r)"]), "図形 S がありません");
    of(e(&[DISK, "{act}(S,q)"]), "写像 q がありません");
    of(e(&[DISK, "{act}(S)"]), "写像を 1 つ以上");
    of(e(&[TURN, "{act}()"]), "act(S, f, g)");
    of(e(&[DISK, "c(t)=(t,t^2)", "{act}(S,c)"]), "c は曲線");
    of(e(&[DISK, "k(x,y)=x+y", "{act}(S,k)"]), "k は");
    of(e(&[DISK, "S_2=⦃(x,y)∣x<=1⦄", "{act}(S,S_2)"]), "写像");
}

#[test]
fn unused_drawing_is_not_computed() {
    // 利用者が act という名前の関数を持っていれば、そちらが勝つ
    let l = Sheet::new(&["{act}(x)=x^2", "y={act}(3)"]).read(1).unwrap();
    assert!(!l.kind.contains("写した"), "{}", l.kind);
}
