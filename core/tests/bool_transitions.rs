//! 0・1 の状態の動き（文書 32 `docs/plan-boolean-algebra.md` の BA8）。答えは手計算（状態は、先頭の文字が左の桁）。
//! 短い名前 `transitions(G)` と、定義のままの行（写像・定義の行・連立の漸化式）が同じ図になるかを見る。

#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Role, Scene};
use view::Sheet;

/// 図から読んだ動き: 矢印（始点の状態 → 終点の状態）を、点の置き場所から逆に読む
fn dots(s: &Scene) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = Vec::new();
    for l in s.points.iter().filter(|l| matches!(l.role, Role::Open | Role::Closed)) {
        for (p, tag) in l.points.chunks(3).zip(&l.tags).filter(|(p, _)| p[0].is_finite()) {
            assert!(p.iter().all(|v| v.is_finite()));
            // 札「(x, y) = 10 → 11・…」
            out.push((tag.split(" = ").nth(1).unwrap().split('・').next().unwrap().to_string(), l.role == Role::Closed));
        }
    }
    out.sort();
    out
}

/// 状態の行き先（`10→11`。周期の上なら ●）
fn moves(s: &Scene) -> String {
    dots(s).iter().map(|(t, on)| format!("{}{}", t.replace(" → ", "→"), if *on { "●" } else { "○" })).collect::<Vec<_>>().join(" ")
}

/// 2 つの図が同じか（文と、点・線・矢印の全部）
fn same(a: &Scene, b: &Scene, what: &str) {
    assert_eq!(a.kind, b.kind, "{what}");
    assert_eq!(moves(a), moves(b), "{what}");
    let flat = |s: &Scene| -> Vec<u64> {
        let arrows = s.arrows.iter().flat_map(|a| a.from.into_iter().chain(a.to));
        s.lines.iter().chain(&s.points).flat_map(|l| l.points.clone()).chain(arrows).map(f64::to_bits).collect()
    };
    assert_eq!(flat(a), flat(b), "{what}");
}

fn alone(row: &str) -> Scene {
    Sheet::new(&[row]).scene(0)
}

/// どの書き方でも、⚙ はこの機能のもの（更新の順番など）
#[test]
fn settings_belong_to_this_picture() {
    for row in ["{mapping}((x,y),(x⊕y,x))", "G(x,y)=(x⊕y,x)", "{transitions} ((x,y)↦(x⊕y,x))", "x_(n+1)=x_(n)⊕y_(n),y_(n+1)=x_(n)", "Q'=T⊕Q"] {
        assert_eq!(alone(row).feature, "transitions", "{row}");
    }
    let kind = Sheet::new(&["{mapping}((x,y),(x∧y+x,y))"]).kind(0);
    assert!(kind.starts_with("写像"), "{kind}");
}

fn command(rows: &[&str]) -> Scene {
    Sheet::new(rows).scene(rows.len() - 1)
}

/// 注のどれかに、この文がある
fn says(s: &Scene, part: &str) {
    assert!(s.notes.iter().any(|n| n.contains(part)), "「{part}」が無い: {:#?}", s.notes);
}

/// 文書の期待の値: 同じ写像を、命令・名前の無い写像・定義の行・1 行の連立で
#[test]
fn four_ways_to_write_one_map() {
    for (body, want, kind) in [
        ("(x⊕y,x)", "00→00● 01→10● 10→11● 11→01●", "固定点 1 個・3 周期 1 個"),
        ("(x∧y,x∨y)", "00→00● 01→01● 10→01○ 11→11●", "固定点 3 個"),
        ("(y,¬x)", "00→01● 01→11● 10→00● 11→10●", "4 周期 1 個"),
        ("(x⇒y,x⊕1)", "00→11● 01→11○ 10→00● 11→10●", "3 周期 1 個"),
        ("(x∧¬x,y∨¬y)", "00→01○ 01→01● 10→01○ 11→01○", "固定点 1 個"),
    ] {
        let short = command(&[&format!("G(x,y)={body}"), "{transitions} (G)"]);
        assert_eq!(moves(&short), want, "{body}");
        assert!(short.kind.contains(kind), "{}", short.kind);
        same(&short, &alone(&format!("{{mapping}}((x,y),{body})")), body);
        same(&short, &Sheet::new(&[&format!("G(x,y)={body}")]).scene(0), body);
        same(&short, &alone(&format!("{{transitions}} ((x,y)↦{body})")), body);
        // 引数の名前は自由（決めていない文字 a, b でも。同名のスライダーがあっても）
        let named = body.replace('x', "a").replace('y', "b");
        for s in [Sheet::new(&[&format!("{{mapping}}((a,b),{named})")]), Sheet::new(&[&format!("{{mapping}}((a,b),{named})")]).param("a", 0.5).param("b", 3.0)] {
            assert_eq!(moves(&s.scene(0)), want, "{named}");
        }
        // 1 行の連立（座標の文字でも、決めていない文字でも）
        let inner = &body[1..body.len() - 1];
        let (f, g) = inner.split_once(',').unwrap();
        for (p, q) in [("x", "y"), ("p", "q")] {
            let put = |t: &str| t.replace('x', "#").replace('y', &format!("{q}_(n)")).replace('#', &format!("{p}_(n)"));
            let line = format!("{p}_(n+1)={},{q}_(n+1)={}", put(f), put(g));
            assert_eq!(moves(&alone(&line)), want, "{line}");
            let pair = format!("({p}_(n+1),{q}_(n+1))=({},{})", put(f), put(g));
            same(&alone(&line), &alone(&pair), &pair);
        }
    }
}

/// 論理の記号を使わない式は、命令で頼めば同じ図。頼まなければ今までの図
#[test]
fn ordinary_formulas() {
    let want = command(&["G(x,y)=(x⊕y,x)", "{transitions} (G)"]);
    same(&want, &command(&["G(x,y)=(mod (x+y,2),x)", "{transitions} (G)"]), "mod");
    same(&want, &command(&["G(x,y)=(abs(x-y),x)", "{transitions} (G)"]), "差の絶対値");
    same(&want, &command(&["G(x,y)=((x-y)^(2),x)", "{transitions} (G)"]), "2 乗");
    same(&want, &alone("{transitions} ((x,y)↦(x+y-2x y,x))"), "多項式");
    for row in ["G(x,y)=(y,x)", "G(x,y)=(mod (x+y,2),x)", "{mapping}((x,y),(x+y,x))", "{mapping}((x,y),(mod (x+y,2),x))", "G(x,y)=(y,-x)"] {
        let k = Sheet::new(&[row]).kind(0);
        assert!(!k.contains("状態の動き"), "{row}: {k}");
    }
}

#[test]
fn values_other_than_bits_are_errors() {
    for (rows, part) in [
        (vec!["G(x,y)=(x+y,x)", "{transitions} (G)"], "x = 1、y = 1 のとき、次の 1 番目の成分が 2"),
        (vec!["G(x,y)=(x,y/x)", "{transitions} (G)"], "2 番目の成分に値がありません"),
        (vec!["G(x,y)=(y,-x)", "{transitions} (G)"], "x = 1、y = 0 のとき、次の 2 番目の成分が −1"),
        (vec!["{transitions} (G)"], "G は、写像でも漸化式でもありません"),
        (vec!["G(x)=(x,x^(2))", "{transitions} (G)"], "引数は 1 個"),
        (vec!["{transitions} ((x,y)↦(x⊕y,x,y))"], "3 成分ですが、状態の文字は 2 個"),
        (vec!["x_(n+1)=1-x_(n)", "{transitions} (x,y)"], "y の漸化式がありません"),
        (vec!["x_(n+1)=2x_(n)", "{transitions} (x)"], "次のが 2"),
    ] {
        let e = Sheet::new(&rows).error(rows.len() - 1);
        if part == "次のが 2" {
            assert!(e.contains("x = 1 のとき、次の値が 2"), "{e}");
        } else {
            assert!(e.contains(part), "{rows:?}: {e}");
        }
    }
    // 論理の記号があっても、値が 0・1 でなければ、今までの図
    let k = Sheet::new(&["G(x,y)=((x∧y)+x,y)"]).kind(0);
    assert!(!k.contains("状態の動き"), "{k}");
}

#[test]
fn reversible_or_not() {
    let s = alone("{mapping}((x,y),(x⊕y,x))");
    says(&s, "可逆（1 対 1）。3 回で全部の状態が元に戻る");
    says(&s, "固定点: 00");
    says(&s, "周期: 01 → 10 → 11 → 01");
    let s = alone("{mapping}((x,y),(x∧y,x∨y))");
    says(&s, "可逆でない: 01 と 10 が、どちらも 01 へ行く（行き先になる状態は 3 個）");
    says(&s, "固定点: 00、01、11");
    // (y, 0): 全部が 2 歩以内に 00、像は 2 個
    let s = alone("{mapping}((x,y),(y,x∧¬x))");
    assert_eq!(moves(&s), "00→00● 01→10○ 10→00○ 11→10○");
    says(&s, "行き先になる状態は 2 個");
    says(&s, "いちばん遠い 01 からは 2 歩");
    // a = 1 のとき b と c を入れ替える
    let s = command(&["F(a,b,c)=(a,(¬a∧b)∨(a∧c),(¬a∧c)∨(a∧b))", "{transitions} (F)"]);
    says(&s, "2 回で全部の状態が元に戻る");
    says(&s, "周期: 101 → 110 → 101");
    assert!(s.kind.contains("8 状態。固定点 6 個・2 周期 1 個"), "{}", s.kind);
    // 恒等写像
    says(&alone("{mapping}((x,y),(x∧x,y))"), "どの状態も動かない");
}

#[test]
fn three_letters() {
    for (body, kind, note) in [
        ("(¬c,a,b)", "2 周期 1 個・6 周期 1 個", "周期: 000 → 100 → 110 → 111 → 011 → 001 → 000、010 → 101 → 010"),
        ("(a,b,c⊕(a∧b))", "固定点 6 個・2 周期 1 個", "2 回で全部の状態が元に戻る"),
        ("(b⊕c,a,b)", "固定点 1 個・7 周期 1 個", "7 回で全部の状態が元に戻る"),
        ("(b∧c,a∨c,a⊕b)", "固定点 1 個・2 周期 1 個", "行き先になる状態は 6 個"),
    ] {
        let s = alone(&format!("{{mapping}}((a,b,c),{body})"));
        assert!(s.kind.contains(kind), "{body}: {}", s.kind);
        says(&s, note);
        same(&s, &command(&[&format!("C(a,b,c)={body}"), "{transitions} (C)"]), body);
    }
    says(&alone("{mapping}((a,b,c),(b∧c,a∨c,a⊕b))"), "からは 4 歩で周期に入る");
    // 3D では本当の座標: 110 は点 (1, 1, 0)
    let s = Sheet::new(&["{mapping}((a,b,c),(¬c,a,b))"]).solid().scene(0);
    let layer = s.points.iter().find(|l| l.points[3 * 0b110].is_finite()).unwrap();
    assert_eq!(&layer.points[18..21], &[1.0, 1.0, 0.0]);
}

/// 1 つの文字だけの写像
#[test]
fn one_letter() {
    let s = command(&["f(x)=¬x", "{transitions} (f)"]);
    assert_eq!(moves(&s), "0→1● 1→0●");
    says(&s, "固定点は無い");
    same(&s, &command(&["f(x)=1-x", "{transitions} (f)"]), "1 − x");
    assert_eq!(moves(&alone("x_(n+1)=x_(n)⊕1")), "0→1● 1→0●");
    // 1 文字の関数の定義の行は、状態の図にしない（立方体の図の担当）
    assert!(!Sheet::new(&["f(x)=¬x"]).kind(0).contains("状態の動き"));
}

/// 更新の順番: 順に替えるときは、替えた後の値で計算する
#[test]
fn order_of_updates() {
    let swap = |order: &str| Sheet::new(&["{mapping}((x,y),(y∧y,x))"]).set("order", order).scene(0);
    assert_eq!(moves(&swap("")), "00→00● 01→10● 10→01● 11→11●");
    assert_eq!(moves(&swap("first")), "00→00● 01→11○ 10→00○ 11→11●");
    assert_eq!(moves(&swap("last")), "00→00● 01→00○ 10→11○ 11→11●");
    // 順に替える書き方を、式で書いた行: y の式に x_(n+1)
    let written = alone("x_(n+1)=y_(n)∧y_(n),y_(n+1)=x_(n+1)");
    assert_eq!(moves(&written), moves(&swap("first")));
    let e = Sheet::new(&["x_(n+1)=¬y_(n+1),y_(n+1)=x_(n+1)"]).error(0);
    assert!(e.contains("互いを使っています"), "{e}");
}

/// どれか 1 つずつ: 矢印が枝分かれする
#[test]
fn one_at_a_time() {
    let s = Sheet::new(&["{mapping}((x,y),(x∧y,x∨y))"]).set("order", "single").scene(0);
    // 10 から 00（x を替える）と 11（y を替える）の 2 本、ほかは動かない輪 3 つ
    assert_eq!(s.arrows.len(), 5);
    let straight: Vec<_> = s.arrows.iter().filter(|a| a.from[0] > 0.9 && a.from[1] < 0.95 && (a.to[0] < 0.1 || a.to[1] > 0.9) && a.from[1] > -0.05).collect();
    assert!(straight.iter().any(|a| a.to[0] < 0.1 && a.to[1].abs() < 0.01), "{:?}", s.arrows);
    assert!(straight.iter().any(|a| a.to[1] > 0.9 && (a.to[0] - 1.0).abs() < 0.01), "{:?}", s.arrows);
    says(&s, "どう動かしても動かない状態: 00、01、11");
    assert!(s.kind.contains("動かない状態 3 個"));
    // (y, x) の 01 と 10 からは、00 か 11 へ
    says(&Sheet::new(&["{mapping}((x,y),(y∧y,x))"]).set("order", "single").scene(0), "動かない状態: 00、11");
    // (¬y, x): 4 つの状態を回り続ける
    says(&Sheet::new(&["{mapping}((x,y),(¬y,x))"]).set("order", "single").scene(0), "どの状態からでも、どの状態へも行ける");
}

/// 決めていない文字・番号つきの項は入力。矢印の字が、入力の値
#[test]
fn inputs_label_the_arrows() {
    let labels = |s: &Scene| {
        let mut v: Vec<String> = s.labels.iter().filter(|l| l.role == Role::Aux).map(|l| l.text.clone()).collect();
        v.sort();
        v
    };
    for row in ["Q'=T⊕Q", "Q^(+)=T⊕Q", "Q_(n+1)=T⊕Q_(n)", "Q_(n+1)=T_(n)⊕Q_(n)", "Q_(n+1)=T_(n+1)⊕Q_(n)"] {
        let s = alone(row);
        assert!(s.kind.contains("2 状態・入力 T"), "{row}: {}", s.kind);
        assert_eq!(labels(&s), ["0", "0", "1", "1"], "{row}");
        says(&s, "T = 0 のまま: 固定点 2 個（可逆）");
        says(&s, "T = 1 のまま: 2 周期 1 個（可逆）");
    }
    // Q′ = (J ∧ ¬Q) ∨ (¬K ∧ Q): Q = 0 から 1 へは J = 1、Q = 1 から 0 へは K = 1
    let s = alone("Q'=(J∧¬Q)∨(¬K∧Q)");
    assert_eq!(labels(&s), ["00, 01", "00, 10", "01, 11", "10, 11"]);
    assert!(s.kind.contains("入力 J, K"), "{}", s.kind);
    // 否定を上の線で書いても同じ（文書 32 の D5）
    same(&s, &alone("Q'=(J∧ conj(Q) )∨( conj(K) ∧Q)"), "上の線");
    same(&s, &alone("Q_(t+1)=(J_(t)∧¬Q_(t))∨(¬K_(t)∧Q_(t))"), "番号つき");
    says(&s, "(J, K) = 01 のまま: 固定点 1 個（可逆でない）");
    says(&s, "(J, K) = 11 のまま: 2 周期 1 個（可逆）");
    // 関数の後ろの引数も入力
    let s = command(&["F(q,j,k)=(j∧¬q)∨(¬k∧q)", "{transitions} (F)"]);
    assert_eq!(labels(&s), ["00, 01", "00, 10", "01, 11", "10, 11"]);
    // 同じ文字の 2 つの番号は、別の入力
    assert!(alone("Q_(n+1)=T_(n+1)⊕T_(n)⊕Q_(n)").kind.contains("入力 T_(n+1), T_(n)"));
    // Q を使わない式: どの状態からも、入力の値へ
    assert_eq!(labels(&alone("Q'=¬D")), ["0", "0", "1", "1"]);
}

/// 入力の値が決まっている動き
#[test]
fn driven_by_a_known_input() {
    for (list, period, want, laps) in [
        ("(1,1,0)", 3, "0, 1, 0, 0, 1, 0, 0", 3),
        ("[1,0,0]", 3, "0, 1, 1, 1, 0, 0, 0, 1", 6),
        ("[1,0]", 2, "0, 1, 1, 0, 0", 4),
    ] {
        let rows = [format!("L={list}"), format!("x_(t+1)=x_(t)⊕L_(mod (t,{period})+1)"), "x_0=0".into(), "{transitions} (x)".into()];
        let s = command(&rows.each_ref().map(String::as_str));
        says(&s, want);
        says(&s, &format!("調べた 24 歩では、{laps} 歩ごとに同じ"));
        let f = s.frames.as_ref().unwrap();
        assert_eq!((f.times[0], *f.times.last().unwrap()), (0.0, 24.0));
    }
    // 数列の入力 u_n = mod(n + 1, 2) = 1, 0, 1, 0, …
    says(&command(&["u_(n)=mod (n+1,2)", "x_(n+1)=x_(n)⊕u_(n)", "x_0=0", "{transitions} (x)"]), "0, 1, 1, 0, 0");
    // T = 1, 1, 0, 1 → Q: 0, 1, 0, 0, 1
    let s = Sheet::new(&["T=[1,1,0,1]", "Q_(n+1)=T_(n+1)⊕Q_(n)", "Q_0=0", "{transitions} (Q)"]).set("steps", 4).scene(3);
    says(&s, "での動き: 0, 1, 0, 0, 1");
    assert!(!s.notes.iter().any(|n| n.contains("ごとに同じ")), "4 歩では言わない");
    // 値を 1 つずつ書いた形（画面ではスライダーの行）。決めた所まで動く
    let each = Sheet::new(&["Q_(n+1)=T_(n+1)⊕Q_(n)", "{transitions} (Q)"]).param("Q0", 0.0).param("T1", 1.0).param("T2", 1.0).param("T3", 0.0).param("T4", 1.0);
    says(&each.scene(1), "決めてある入力 1, 1, 0, 1 での動き: 0, 1, 0, 0, 1");
    // 0・1 でない入力
    let e = Sheet::new(&["L=[1,2]", "x_(t+1)=x_(t)⊕L_(mod (t,2)+1)", "x_0=0", "{transitions} (x)"]).error(3);
    assert!(e.contains("番号 1 の値は 2"), "{e}");
}

/// 漸化式の行を、行を分けて書いた形・1 行に並べた形で
#[test]
fn recurrences() {
    let want = alone("{mapping}((x,y),(x⊕y,x))");
    // 初めの値の無い 2 行: 上の行が描く
    let two = Sheet::new(&["x_(n+1)=x_(n)⊕y_(n)", "y_(n+1)=x_(n)"]);
    same(&want, &two.scene(0), "2 行");
    says(&two.scene(1), "図は、x の行に描いています");
    // 初めの値のある 2 行は、今までどおり数列。命令で図に
    let rows = ["x_(n+1)=x_(n)⊕y_(n)", "y_(n+1)=x_(n)", "{transitions} (x,y)", "(x_3,y_3)"];
    let four = Sheet::new(&rows).param("x0", 1.0).param("y0", 0.0);
    assert!(!four.kind(0).contains("状態の動き"), "{}", four.kind(0));
    let s = four.scene(2);
    assert_eq!(moves(&s), moves(&want));
    says(&s, "▶ は 10 から（行で決めた初めの値）");
    // 1 行に並べた形: 図と、ほかの行からの値
    let one = Sheet::new(&["x_(n+1)=x_(n)⊕y_(n),y_(n+1)=x_(n),x_0=1,y_0=0", "(x_3,y_3)", "(x_2,y_2)", "p_(n+1)=p_(n)⊕q_(n),q_(n+1)=p_(n),p_0=1,q_0=0", "p_2+10q_2"]);
    assert_eq!(moves(&one.scene(0)), moves(&want));
    says(&one.scene(0), "▶ は 10 から");
    for k in [1, 2, 4] {
        one.read(k).unwrap_or_else(|e| panic!("{k}: {e}"));
    }
    let value = |k: usize| one.mesh(k).values();
    assert_eq!(value(4).get(5), Some(&10.0), "p₂ = 0、q₂ = 1");
    let pair = Sheet::new(&["(p_(n+1),q_(n+1))=(p_(n)⊕q_(n),p_(n)),(p_0,q_0)=(1,0)", "p_2+10q_2", "p_3+10q_3"]);
    assert_eq!([1, 2].map(|k| pair.mesh(k).values()[5]), [10.0, 1.0]);
    // 0・1 でない初めの値・そろっていない番号
    assert!(Sheet::new(&["x_(n+1)=x_(n)⊕y_(n),y_(n+1)=x_(n),x_0=2,y_0=0"]).error(0).contains("x_0 は 2 です"));
    assert!(Sheet::new(&["x_(n+1)=x_(n)⊕y_(n),y_(n+1)=x_(n),x_0=1,y_1=0"]).error(0).contains("番号をそろえて"));
    // 2 つ前の値
    assert!(Sheet::new(&["x_(n+1)=x_(n)⊕y_(n-1),y_(n+1)=x_(n)"]).error(0).contains("1 つ前の値だけ"));
    // 論理の記号の無い連立は、今までどおり
    assert!(Sheet::new(&["x_(n+1)=x_(n)+y_(n),y_(n+1)=x_(n)"]).read(0).is_err());
}

/// ▶ の点は、選んだ状態から矢印に沿って動く
#[test]
fn playing_from_a_state() {
    let sheet = Sheet::new(&["{mapping}((a,b,c),(b∧c,a∨c,a⊕b))"]);
    // 既定は、いちばん長く見られる所（周期まで 4 歩）
    let f = sheet.scene(0).frames.unwrap();
    assert!(f.texts[0].starts_with("0 歩目 "), "{}", f.texts[0]);
    assert_eq!(*f.times.last().unwrap(), 6.0, "4 歩と 2 周期");
    // 001 からは 2 周期を 1 周
    let s = sheet.clone().set("from", 0b001).scene(0);
    let f = s.frames.as_ref().unwrap();
    assert!(f.texts[0].contains("001 → 010") && *f.times.last().unwrap() == 2.0, "{:?}", f.texts);
    // 点を押すと、その番号が入る
    let layer = s.points.iter().find(|l| l.role == Role::Open).unwrap();
    assert_eq!((layer.pick.as_str(), layer.pieces.len()), ("from", 8));
    // 範囲の外の番号は、既定に戻る
    assert_eq!(sheet.clone().set("from", 99).scene(0).frames.unwrap().texts, sheet.scene(0).frames.unwrap().texts);
}

#[test]
fn many_letters() {
    // 4 文字の巡回: 固定点 2・2 周期 1・4 周期 3
    let s = alone("{mapping}((a,b,c,d),(b∧b,c,d,a))");
    assert!(s.kind.contains("16 状態。固定点 2 個・2 周期 1 個・4 周期 3 個"), "{}", s.kind);
    // 6 文字の、最後の 2 つの ⊕ を頭に戻す: 固定点と 63 周期
    let s = command(&["F(a,b,c,d,p,q)=(p⊕q,a,b,c,d,p)", "{transitions} (F)"]);
    assert!(s.kind.contains("64 状態。固定点 1 個・63 周期 1 個"), "{}", s.kind);
    // 13 文字: 全部は描かないが、数は全部を調べる
    let letters = ["a", "b", "c", "d", "g", "h", "k", "l", "m", "p", "q", "s", "o"];
    let next: Vec<&str> = letters[1..].iter().chain(&letters[..1]).copied().collect();
    let s = command(&[&format!("F({})=({})", letters.join(","), next.join(",")), "{transitions} (F)"]);
    // 素数 13 の巡回: (2¹³ − 2)/13 = 630 本と、固定点 2 個
    assert!(s.kind.contains("8192 状態。固定点 2 個・13 周期 630 個"), "{}", s.kind);
    says(&s, "状態が 8192 個ある");
    // 置き場所を頂点にする
    let cube = Sheet::new(&["{mapping}((a,b,c,d),(b∧b,c,d,a))"]).set("layout", "cube").scene(0);
    let at = |s: &Scene, k: usize| s.points.iter().find_map(|l| l.points.get(3 * k).filter(|v| v.is_finite()).copied()).unwrap();
    assert!((at(&cube, 0b1000) - at(&cube, 0) - 1.0).abs() < 1e-9);
}

/// スライダー: 0・1 なら式の一部。使ったと数える
#[test]
fn sliders() {
    let rows = ["G(x,y)=(x⊕(a∧y),x)", "{transitions} (G)"];
    let at = |a: f64| Sheet::new(&rows).param("a", a);
    assert_eq!(moves(&at(1.0).scene(1)), "00→00● 01→10● 10→11● 11→01●");
    assert_eq!(moves(&at(0.0).scene(1)), "00→00● 01→00○ 10→11○ 11→11●");
    assert!(at(0.5).error(1).contains("値がありません"));
    // 初めの値がスライダー
    let s = Sheet::new(&["x_(n+1)=x_(n)⊕y_(n)", "y_(n+1)=x_(n)", "{transitions} (x,y)"]).param("x0", 1.0).param("y0", 1.0).scene(2);
    says(&s, "▶ は 11 から");
}

/// 1 つずつの更新の印・大きさの違う範囲・図に合わせるボタン
#[test]
fn fits_the_window() {
    let far = alone("{mapping}((x,y),(x⊕y,x))");
    assert!(far.actions.iter().any(|a| a.label.contains("拡大")));
    let mut near = Sheet::new(&["{mapping}((x,y),(x⊕y,x))"]);
    near.view = [-0.6, 1.6, -0.6, 1.6, -1.0, 1.0];
    assert!(near.scene(0).actions.is_empty());
}

/// 格子の規則（文書 25 の格子の漸化式）の中の ⊕・∨: 1 点から 0〜7 段目の 1 の数。左⊕自分 は mod で書いても同じ
#[test]
fn cell_rules() {
    let count = |rule: &str| -> Vec<f64> {
        let mut rows = vec![format!("a_(n+1)(i)={rule}"), "a_0(i)=0^(abs(i))".to_string()];
        rows.extend((0..8).map(|k| (-8..=8).map(|i| format!("a_({k})({i})")).collect::<Vec<_>>().join("+")));
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        let sheet = Sheet::new(&rows).set("@a i0", -8).set("@a i1", 8);
        (2..10).map(|k| sheet.mesh(k).values()[5]).collect()
    };
    for (rule, want) in [
        ("a_(n)(i-1)⊕a_(n)(i)", [1.0, 2.0, 2.0, 4.0, 2.0, 4.0, 4.0, 8.0]),
        ("mod (a_(n)(i-1)+a_(n)(i),2)", [1.0, 2.0, 2.0, 4.0, 2.0, 4.0, 4.0, 8.0]),
        ("a_(n)(i-1)⊕a_(n)(i+1)", [1.0, 2.0, 2.0, 4.0, 2.0, 4.0, 4.0, 8.0]),
        ("a_(n)(i-1)⊕(a_(n)(i)∨a_(n)(i+1))", [1.0, 3.0, 3.0, 6.0, 4.0, 9.0, 5.0, 12.0]),
        ("a_(n)(i-1)⊕a_(n)(i)⊕a_(n)(i+1)", [1.0, 3.0, 3.0, 5.0, 3.0, 9.0, 5.0, 11.0]),
    ] {
        assert_eq!(count(rule), want, "{rule}");
    }
}

/// 図で見える事と、教科書の文（固定点の集合・周期・1 対 1）の答えが合う
#[test]
fn statements_agree_with_the_picture() {
    let kind = |rows: &[&str]| Sheet::new(rows).kind(rows.len() - 1);
    let g = "G(x,y)=(x⊕y,x)";
    let h = "G(x,y)=(x∧y,x∨y)";
    let all = "@forall(a∈⦃0,1⦄) @forall(b∈⦃0,1⦄) ";
    for (map, text, want) in [
        (g, format!("{all}G(G(G(a,b)))=(a,b)"), true),
        (g, format!("{all}G(G(a,b))=(a,b)"), false),
        (h, format!("{all}G(G(a,b))=G(a,b)"), true),
        (h, format!("{all}G(a,b)=(a,b)"), false),
        (g, format!("{all}@forall(c∈⦃0,1⦄) @forall(d∈⦃0,1⦄) G(a,b)=G(c,d)⇒(a,b)=(c,d)"), true),
        (h, format!("{all}@forall(c∈⦃0,1⦄) @forall(d∈⦃0,1⦄) G(a,b)=G(c,d)⇒(a,b)=(c,d)"), false),
    ] {
        let k = kind(&[map, &text]);
        assert!(k.contains(if want { "（真）" } else { "（偽）" }), "{map} ; {text}: {k}");
    }
    assert!(kind(&[g, "⦃(x,y)∣((x,y)∈⦃0,1⦄^(2))∧(G(x,y)=(x,y))⦄"]).contains("点 1 個"));
    assert!(kind(&[h, "⦃(x,y)∣((x,y)∈⦃0,1⦄^(2))∧(G(x,y)=(x,y))⦄"]).contains("点 3 個"));
}
