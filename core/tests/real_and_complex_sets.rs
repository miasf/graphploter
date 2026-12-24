//! 数の集合の別の書き方（文書 34 の NS1）: 実数の集合に虚数が入らないこと・ℂ に名前を付けても ℂ のままなこと

#[path = "common/sets.rs"]
mod sets;
use sets::Sets;

fn new() -> Sets {
    Sets::new().set("line=true")
}

fn truth(s: &Sets, row: &str, want: bool) {
    let got = s.read(row).unwrap_or_else(|e| format!("誤り: {e}"));
    assert!(got.contains(if want { "（真）" } else { "（偽）" }), "{row} → {got}（期待: {want}）");
}

/// 数直線の全体の書き方
const REAL_LINES: [&str; 10] = [
    "ℝ",
    "(-∞,∞)",
    "⦃x∣@bigcup(n; 1<=n<=∞) (-n<=x<=n)⦄",
    "⦃x∣@bigcup(m; 1<=m<=∞) (-m<x<m)⦄",
    "⦃x∣@bigcup(k; k∈ℤ) (k<=x<k+1)⦄",
    "⦃x∣@bigcup(n; 1<=n<=∞) (-∞<x<=n)⦄",
    "⦃x∣(x∈ℝ)∧(x<0∨x=0∨x>0)⦄",
    "((-∞,0)∪[0,∞))",
    "⦃t∣(t∈ℝ)∧(@exists(n∈ℕ) abs(t)<n)⦄",
    "ℝ∪∅",
];

#[test]
fn imaginary_numbers_are_not_on_the_real_line() {
    for set in REAL_LINES {
        let s = new().def(&format!("A={set}"));
        for (p, want) in [("i", false), ("-i", false), ("1+i", false), ("2-3i", false), ("i^(2)", true), ("(1+i)(1-i)", true), ("sqrt(2)", true), ("-7", true)] {
            // 丸括弧の組は、名前の定義では点とも読めるので、直に書いた形だけ
            if set != "(-∞,∞)" {
                truth(&s, &format!("{p}∈A"), want);
            }
            truth(&s, &format!("{p}∈{set}"), want);
        }
    }
    let s = new();
    for (row, want) in [
        ("i∈(-∞,3]", false),
        ("i∈[0,∞)", false),
        ("i∉(-∞,∞)", true),
        ("i∈(-∞,∞)∪⦃i⦄", true),
        ("3<∞", true),
    ] {
        truth(&s, row, want);
    }
}

/// 集合に付けた名前を写した B = A も、A と同じ集合（何段でも。B を別の行が決めていれば、B = A は主張）
#[test]
fn a_copied_name_is_the_same_set() {
    for a in ["⦃x∣x>0⦄", "(⦃1,2⦄)", "ℕ", "ℝ∖⦃0⦄", "⦃x∣x∈([0,3])⦄"] {
        let s = new().def(&format!("A={a}")).def("C=B").def("B=A");
        for (row, want) in [("1∈B", true), ("1∈C", true), ("-1∈(C∩⦃x∣x>=0⦄)", false), ("B⊆A", true), ("A⊆C", true)] {
            truth(&s, row, want);
        }
    }
    let s = new().def("A=⦃x∣x>0⦄").def("B=⦃x∣x>=0⦄");
    truth(&s, "B=A", false);
    // 行列の名前は、行列のまま
    truth(&new().def("M=⟦1,2;3,4⟧").def("N=M"), "@det(N)=-2", true);
}

#[test]
fn a_name_for_the_complex_plane_is_the_whole_plane() {
    for def in ["A=ℂ", "A=ℂ∪ℝ", "A=ℂ∩ℂ"] {
        let s = new().def(def);
        for p in ["1", "i", "2-3i", "-pi +sqrt(2)i", "e^(i)", "0"] {
            truth(&s, &format!("{p}∈A"), true);
            truth(&s, &format!("{p}∉A"), false);
        }
        for row in ["ℂ⊆A", "A⊆ℂ", "ℝ⊆A", "ℕ⊆A", "⦃i,1+i⦄⊆A"] {
            truth(&s, row, true);
        }
        for row in ["A⊆ℝ"] {
            truth(&s, row, false);
        }
    }
    // 名前をもう 1 段
    let s = new().def("A=ℂ").def("B=A");
    truth(&s, "1-i∈B", true);
    truth(&s, "ℂ⊆B", true);
    // 実軸だけの集合は、今までどおり
    let s = new().def("A=ℂ").def("R=ℝ");
    truth(&s, "i∈A∖R", true);
    truth(&s, "2∈A∖R", false);
    truth(&s, "A⊆R", false);
    truth(&s, "R⊆A", true);
}

/// 積分の下付きの所属 `t ∈ [0, x]` は、0 ≤ t ≤ x と書いたのと同じ（端に座標が入ってもよい）
#[test]
fn a_membership_under_the_integral_is_a_pair_of_ends() {
    let s = new();
    s.same("y=@intset((t),t∈[0,x]; {d_t})(t^(2))", "y=@intset((t),0<=t<=x; {d_t})(t^(2))");
    s.same("y=@intset((t),t∈[x,x+1]; {d_t})(2t)", "y=2x+1");
    s.same("y=@intset((s),s∈(0,2); {d_s})(s+x)", "y=2+2x");
    // 端が変数でない条件・「または」は、今までの道
    let value = |t: &str| graph_core::equation::eval_constant(t).unwrap();
    assert!((value("@intset((t),t∈[0,1]∪[2,3])(t)") - 3.0).abs() < 1e-9);
    assert!((value("@intset((x,y),x∈[0,1],y∈[0,x])(xy)") - 0.125).abs() < 1e-9);
}

/// 閉包を定義のまま書いた集合 {p ∣ ∀r > 0, ∃s ∈ S, |s − p| < r}。引く順・係数によらない（−1 倍を −0.9999999999999999 倍と測って {0} と言っていた）
#[test]
fn a_closure_written_out_keeps_its_ends() {
    for (s, point, closed) in [
        ("s∈([0,1])", "s", "[0,1]"),
        ("s∈((0,2))", "s", "[0,2]"),
        ("s∈((0,1))", "3s", "[0,3]"),
        ("s∈((0,1))", "0.7s+0.1", "[0.1,0.8]"),
        ("s∈((0,1))", "s/3", "[0,1/3]"),
        ("s∈((-1,1))", "-2s", "[-2,2]"),
    ] {
        for gap in [format!("{point}-p"), format!("p-({point})")] {
            let set = format!("⦃p∣(p∈ℝ)∧(@forall(r∈(0,∞)) @exists({s}) abs({gap})<r)⦄");
            truth(&new(), &format!("{set}={closed}"), true);
            truth(&new(), &format!("{set}=⦃0,1⦄"), false);
        }
    }
}
