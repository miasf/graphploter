//! 性質だけで決めた写像（文書 35 の DT3。`core/src/axioms.rs`）。答えは手計算。式は計算エンジンの文（latexToText の出力）
//!
//! 流すのは `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(axiom_maps)' < /dev/null`

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::scene::{Act, Scene, Target};
use graph_core::views::{look, Look};
use num_complex::Complex64;

/// 行の集まり（` ; ` 区切り）と、スライダー
struct Page {
    rows: Vec<String>,
    params: Params,
}

fn page(rows: &str) -> Page {
    Page { rows: rows.split(" ; ").map(|r| r.trim().to_string()).collect(), params: Params::new() }
}

impl Page {
    fn with(mut self, name: &str, v: f64) -> Page {
        self.params.insert(name.into(), Complex64::new(v, 0.0));
        self
    }

    /// 画面と同じ入口で読む
    fn try_look(&self, row: &str) -> Result<Look, String> {
        let mut r = [row.to_string()];
        let _d = graph_core::generic::install(&self.rows.join("\n"), &mut r, &self.params)?;
        look(&r[0], &self.params, &Space::standard(), [-6.0, 6.0, -6.0, 6.0, -6.0, 6.0], true, "")
    }

    #[track_caller]
    fn look(&self, row: &str) -> Look {
        self.try_look(row).unwrap_or_else(|e| panic!("{row}: {e}"))
    }

    fn kind(&self, row: &str) -> String {
        self.look(row).kind
    }

    #[track_caller]
    fn scene(&self, row: &str) -> Scene {
        match self.look(row).plot {
            Plot::Scene(s) => *s,
            _ => panic!("{row} は絵でない"),
        }
    }

    /// 厳密値（LaTeX）
    #[track_caller]
    fn exact(&self, row: &str) -> String {
        let names: Vec<String> = self.params.keys().cloned().collect();
        let values: Vec<f64> = names.iter().flat_map(|n| [self.params[n].re, 0.0]).collect();
        let r = graph_core::exact_eval(row, &self.rows.join("\n"), &names.join(","), &values, "", 0.0);
        assert!(r.status() == 1, "{row} の厳密値が出ない: {}", r.reason());
        // 描く道でも読める
        self.look(row);
        r.latex().replace("\\left", "").replace("\\right", "")
    }

    /// 性質の最後の行のまとめ
    fn summary(&self) -> String {
        self.scene(self.rows.last().unwrap()).notes.join(" / ")
    }
}

#[track_caller]
fn has(text: &str, part: &str) {
    assert!(text.contains(part), "「{text}」に「{part}」が無い");
}

#[track_caller]
fn lacks(text: &str, part: &str) {
    assert!(!text.contains(part), "「{text}」に「{part}」がある");
}

const LINE: &str = "D(au+bv,w)=aD(u,w)+bD(v,w)";
const SWAP: &str = "D(u,v)=-D(v,u)";
const LINE3: &str = "D(au+bv,w,p)=aD(u,w,p)+bD(v,w,p)";
const SWAP12: &str = "D(u,v,w)=-D(v,u,w)";
const SWAP23: &str = "D(u,v,w)=-D(u,w,v)";

/// 決めつけない例（「線型」は、行から出たときだけ）
#[test]
fn linear_is_said_only_when_it_follows() {
    // 1 つ目だけ線型・同じものを入れると 0
    let p = page(&format!("{LINE} ; D(e_1,e_2)=1 ; D(u,u)=0"));
    has(&p.summary(), "2 つ目の引数で線型かが決まりません");
    has(&p.kind("D((1,2),(3,4))"), "まだ決まりません");
    // 和だけ
    let p = page(&format!("D(u+v,w)=D(u,w)+D(v,w) ; {SWAP} ; D(e_1,e_2)=1"));
    has(&p.kind("D(u+v,w)=D(u,w)+D(v,w)"), "1 つ目の引数で和を保つ");
    lacks(&p.kind("D(u+v,w)=D(u,w)+D(v,w)"), "線型");
    has(&p.summary(), "定数倍の行がありません");
    lacks(&p.summary(), "決まります");
    // 定数倍だけ（2 次元以上）
    let p = page(&format!("D(cu,w)=cD(u,w) ; {SWAP} ; D(e_1,e_2)=1"));
    has(&p.summary(), "和の行がありません");
    // 2 乗倍・2 倍だけ
    has(&page(&format!("D(cu,w)=c^(2)D(u,w) ; {SWAP}")).summary(), "線型かが決まりません");
    has(&page(&format!("D(2u,w)=2D(u,w) ; {SWAP}")).summary(), "線型かが決まりません");
    // 入れ替えだけ
    has(&page(&format!("{SWAP} ; D(e_1,e_2)=1")).summary(), "1 つ目と 2 つ目の引数で線型かが決まりません");
}

#[test]
fn functions_of_numbers_are_not_forced() {
    for row in ["f(x+y)=f(x)+f(y)", "f(xy)=f(x)+f(y)", "f(x+y)=f(x)f(y)", "g(s+t)=g(s)g(t)", "@forall(x) @forall(y) f(x+y)=f(x)+f(y)"] {
        let p = page(row);
        has(&p.summary(), "連続などが要ります");
        lacks(&p.kind(row), "線型");
        let f = if row.contains('g') { "g(3)" } else { "f(3)" };
        has(&p.kind(f), "決まりません");
    }
    // 値を 1 つ足しても、和だけでは決まらない
    has(&page("f(x+y)=f(x)+f(y) ; f(1)=2").kind("f(3)"), "決まりません");
    // 定数倍を保てば、1 次元では決まる
    let p = page("f(cx)=cf(x) ; f(1)=3");
    has(&p.summary(), "f(x)=3 x");
    assert_eq!(p.exact("f(5)"), "15");
    assert_eq!(p.exact("f(-2)+1"), "-5");
}

#[test]
fn two_dimensions() {
    let p = page(&format!("{LINE} ; {SWAP} ; D(e_1,e_2)=1"));
    assert_eq!(p.exact("D((1,2),(3,4))"), "-2");
    has(&p.kind(LINE), "1 つ目の引数で線型");
    has(&p.kind(SWAP), "入れ替えると符号が変わる");
    has(&p.summary(), "D(u,v)=u_1 v_2-u_2 v_1");
    // まとめは、決めている最後の行だけ（性質から出る文を下に足しても動かない）
    let more = page(&format!("{LINE} ; {SWAP} ; D(e_1,e_2)=1 ; D(Au,Av)= @det (A)D(u,v)"));
    has(&more.scene("D(e_1,e_2)=1").notes.join(""), "1 つに決まります");
    assert!(more.scene("D(Au,Av)= @det (A)D(u,v)").notes.is_empty());
    assert!(p.scene(LINE).notes.is_empty() && p.scene(SWAP).notes.is_empty());
    // 使う行は、ふつうの定義と同じに動く
    has(&p.kind("y=D((1,0),(x,x^2))"), "y = f(x");
    has(&p.kind("D((x,y),(1,2))=1"), "陰関数");
    assert_eq!(p.exact("2D(e_1,e_2)+D(e_2,e_1)"), "1");
    let named = Page { rows: [p.rows.clone(), vec!["A=(2,1)".into(), "B=(-1,3)".into()]].concat(), ..p };
    assert_eq!(named.exact("D(A,B)"), "7");
    assert_eq!(named.exact("D(A+B,2B)"), "14");
}

/// 同じことを言う、ほかの書き方・名前
#[test]
fn other_ways_to_write_the_same_map() {
    let ways = [
        "D(u+v,w)=D(u,w)+D(v,w) ; D(cu,v)=cD(u,v) ; D(u,v)=-D(v,u) ; D((1,0),(0,1))=1",
        "D(u,av+bw)=aD(u,v)+bD(u,w) ; D(u,v)=-D(v,u) ; D(e_1,e_2)=1",
        "D(u+cv,w)=D(u,w)+cD(v,w) ; D(u,v)+D(v,u)=0 ; D(e_2,e_1)=-1",
        "D(au+bv,w)=aD(u,w)+bD(v,w) ; D(u,av+bw)=aD(u,v)+bD(u,w) ; D(u,u)=0 ; D(e_1,e_2)=1",
        "D(xu+yv,w)=xD(u,w)+yD(v,w) ; D(v,w)=-D(w,v) ; 2D(e_1,e_2)=2",
        "D( {lambda} u+ {mu} v,w)= {lambda} D(u,w)+ {mu} D(v,w) ; D(u,v)=-D(v,u) ; D((1,1),(0,1))=1",
        "D( {vec_u} + {vec_v} , {vec_w} )=D( {vec_u} , {vec_w} )+D( {vec_v} , {vec_w} ) ; D(c {vec_u} , {vec_v} )=cD( {vec_u} , {vec_v} ) ; D( {vec_u} , {vec_v} )=-D( {vec_v} , {vec_u} ) ; D( {vec_e}_1, {vec_e}_2)=1",
        "@forall(a) @forall(b) @forall(u∈[-∞,∞]×[-∞,∞]) @forall(v∈[-∞,∞]×[-∞,∞]) @forall(w∈[-∞,∞]×[-∞,∞]) D(au+bv,w)=aD(u,w)+bD(v,w) ; @forall(u∈[-∞,∞]×[-∞,∞]) @forall(v∈[-∞,∞]×[-∞,∞]) D(u,v)=-D(v,u) ; D(e_1,e_2)=1",
        "@mapdecl(D;2,2;1) ; D(au+bv,w)=aD(u,w)+bD(v,w) ; D(u,v)=-D(v,u) ; D( ⟦1;0⟧ , ⟦0;1⟧ )=1",
    ];
    for w in ways {
        let p = page(w);
        assert_eq!(p.exact("D((1,2),(3,4))"), "-2", "{w}");
        assert_eq!(p.exact("D((5,-1),(2,3))"), "17", "{w}");
        has(&p.summary(), "u_1 v_2-u_2 v_1");
        // 名前を変えても同じ
        let q = page(&w.replace('D', "F").replace("@mapFecl", "@mapdecl").replace("@mapdecl(D", "@mapdecl(F"));
        assert_eq!(q.exact("F((1,2),(3,4))"), "-2", "{w}");
    }
}

#[test]
fn three_dimensions() {
    let p = page(&format!("{LINE3} ; {SWAP12} ; {SWAP23} ; D(e_1,e_2,e_3)=1"));
    assert_eq!(p.exact("D((2,0,1),(1,3,-1),(0,5,4))"), "39");
    assert_eq!(p.exact("D((1,2,3),(4,5,6),(7,8,9))"), "0");
    assert_eq!(p.exact("D(e_3,e_1,e_2)"), "1");
    assert_eq!(p.exact("D(e_2,e_1,e_3)"), "-1");
    // 1 つ目と 2 つ目の入れ替えだけでは、3 つ目が線型とは言えない
    has(&page(&format!("{LINE3} ; {SWAP12} ; D(e_1,e_2,e_3)=1")).summary(), "3 つ目の引数で線型かが決まりません");
    // 巡回で線型は移るが、符号の変わる入れ替えが無ければ 1 つに決まらない
    lacks(&page(&format!("{LINE3} ; D(u,v,w)=D(v,w,u) ; D(e_1,e_2,e_3)=1")).summary(), "1 つに決まります: ");
}

/// 値の行が無ければ、定数が 1 つ残る。定数によらない文は、真・偽を言う
#[test]
fn one_constant_left() {
    let p = page(&format!("{LINE} ; {SWAP}"));
    has(&p.summary(), "定数を除いて決まります: $D(u,v)=c\\,(u_1 v_2-u_2 v_1)$");
    has(&p.summary(), "D(e₁, e₂) の値を 1 つ決めれば");
    assert_eq!(p.scene("D((1,2),(3,4))").notes, ["$=-2 c$"]);
    assert_eq!(p.scene("D(e_1,e_1)+3").notes, ["$=3$"]);
    // e₁ だけを使う行があっても、1 次元と読まない
    assert_eq!(p.scene("D(e_1,(3,4))").notes, ["$=4 c$"]);
    // 図の行・式で答えられない文は、c を待つ（誤りにしない）
    has(&p.kind("y=D((1,0),(x,x^2))"), "c の値を決めると");
    has(&p.kind("@forall(u∈[-∞,∞]×[-∞,∞]) D(u,(1,0))>=0"), "c の値を決めると");
    for row in ["D(u,u)=0", "@forall(u∈[-∞,∞]×[-∞,∞]) D(u,u)=0"] {
        let q = page(&format!("{LINE} ; {SWAP} ; {row}"));
        has(&q.kind(row), "ほかの性質からも出る");
    }
    for row in ["D(Au,Av)= @det (A)D(u,v)", "D(u+kv,v)=D(u,v)", "D(u,v+ku)=D(u,v)", "D((1,2),(2,4))=0", "D((1,2),(3,4))=-2D(e_1,e_2)"] {
        has(&page(&format!("{LINE} ; {SWAP} ; {row}")).kind(row), "成り立つ（真）");
    }
    // D(e₁,e₂) = 1 は、決まっていなかったことを足す行（真とも偽とも言わない）
    let q = page(&format!("{LINE} ; {SWAP} ; D(e_1,e_2)=1"));
    let k = q.kind("D(e_1,e_2)=1");
    has(&k, "値を 1 つ決める");
    lacks(&k, "成り立");
}

/// 値を決めた後の、成り立つ文と成り立たない文（同じ数）
#[test]
fn statements_after_it_is_determined() {
    let base = format!("{LINE} ; {SWAP} ; D(e_1,e_2)=1");
    let pairs = [
        ("D((1,2),(3,4))=-2", "D((1,2),(3,4))=2"),
        ("D(Au,Av)= @det (A)D(u,v)", "D(Au,v)= @det (A)D(u,v)"),
        ("D(u+kv,v)=D(u,v)", "D(u+kv,v)=D(u,v)+k"),
        ("D(cu,cv)=c^(2)D(u,v)", "D(cu,cv)=cD(u,v)"),
        ("D(u+v,u-v)=-2D(u,v)", "D(u+v,u-v)=2D(u,v)"),
        ("D((a,0),(p,q))=aq", "D((a,0),(p,q))=ap"),
        ("D(u,v)+D(v,u)=0", "D(u,v)-D(v,u)=0"),
        ("@forall(u∈[-∞,∞]×[-∞,∞]) D(u,u)=0", "@forall(u∈[-∞,∞]×[-∞,∞]) D(u,u)=1"),
    ];
    for (yes, no) in pairs {
        let k = page(&format!("{base} ; {yes}")).kind(yes);
        assert!(k.contains("成り立つ") || k.contains("からも出る"), "{yes}: {k}");
        has(&page(&format!("{base} ; {no}")).kind(no), "成り立たない");
    }
}

#[test]
fn no_such_map() {
    let p = page(&format!("{LINE} ; {SWAP} ; D(e_1,e_2)=1 ; D((1,2),(3,4))=5"));
    let s = p.scene("D((1,2),(3,4))=5");
    has(&s.kind, "成り立たない");
    // ぶつかる行だけを言う
    has(&s.notes[0], "D(e_1,e_2)=1");
    has(&s.notes[0], "D(u,v)=-D(v,u)");
    // 使う行は、違う値を出さない
    has(&p.kind("D((1,0),(0,1))"), "ありません");
    // e₁ と e₁ で 1 は、入れ替えとだけぶつかる
    let p = page(&format!("{LINE} ; {SWAP} ; D(e_1,e_2)=1 ; D(e_1,e_1)=1"));
    let n = p.scene("D(e_1,e_1)=1").notes[0].clone();
    has(&n, "D(u,v)=-D(v,u)");
    lacks(&n, "D(e_1,e_2)=1");
}

#[test]
fn more_arguments_than_dimensions() {
    let base = format!("@mapdecl(D;2,2,2;1) ; {LINE3} ; {SWAP12} ; {SWAP23}");
    let p = page(&base);
    assert_eq!(p.exact("D((1,2),(3,4),(5,6))"), "0");
    has(&p.summary(), "D(u,v,w)=0");
    has(&page(&format!("{base} ; D(e_1,e_2,e_1)=1")).kind("D(e_1,e_2,e_1)=1"), "成り立たない");
}

#[test]
fn symmetric_maps() {
    let line = "B(au+bv,w)=aB(u,w)+bB(v,w) ; B(u,v)=B(v,u)";
    for values in ["B(e_1,e_1)=1 ; B(e_1,e_2)=0 ; B(e_2,e_2)=1", "B(e_(i),e_(j))= @cdiff(ij)"] {
        // 番号の文字だけでは次元が決まらないので、引数の数（2）と読む
        let p = page(&format!("{line} ; {values}"));
        assert_eq!(p.exact("B((1,2),(3,4))"), "11", "{values}");
        has(&p.summary(), "u_1 v_1+u_2 v_2");
        has(&p.kind("@forall(u∈[-∞,∞]×[-∞,∞]) B(u,u)>=0"), "成り立つ（真）");
        has(&p.kind("@forall(u∈[-∞,∞]×[-∞,∞]) B(u,u)>=1"), "成り立たない");
    }
    // 対称で、同じものを入れると 0 なら、いつも 0
    let p = page(&format!("{line} ; B(u,u)=0"));
    assert_eq!(p.exact("B((1,2),(3,4))"), "0");
    // 斜めの内積
    let p = page(&format!("{line} ; B(e_1,e_1)=2 ; B(e_1,e_2)=1 ; B(e_2,e_2)=3"));
    assert_eq!(p.exact("B((1,2),(3,4))"), "40");
}

#[test]
fn one_argument() {
    let p = page("T(au+bv)=aT(u)+bT(v) ; T(1,0)=(2,0) ; T(0,1)=(1,1)");
    assert_eq!(p.exact("T(2,3)"), "(7,3)");
    assert_eq!(p.exact("T((2,3))"), "(7,3)");
    assert_eq!(p.exact("T(e_1)+T(e_2)"), "(3,1)");
    has(&p.summary(), "T(u)=(2 u_1+u_2,\\ u_2)");
    has(&p.kind("T(x,y)"), "ベクトル場");
    // 基本のベクトルでの値を、基本のベクトルで
    assert_eq!(page("T(au+bv)=aT(u)+bT(v) ; T(e_1)=2e_1+e_2 ; T(e_2)=-e_1").exact("T(3,5)"), "(1,3)");
    // 斜めのベクトルでの値からでも決まる: T(1,1) = (3,1), T(1,−1) = (1,−1) → T(e₁) = (2,0), T(e₂) = (1,1)
    assert_eq!(page("T(au+bv)=aT(u)+bT(v) ; T(1,1)=(3,1) ; T(1,-1)=(1,-1)").exact("T(2,3)"), "(7,3)");
    // 平面から数へ
    assert_eq!(page("h(au+bv)=ah(u)+bh(v) ; h(1,0)=5 ; h(0,1)=-1").exact("h(2,3)"), "7");
    // 値が足りない・値が無い
    has(&page("T(au+bv)=aT(u)+bT(v) ; T(1,0)=(2,0)").summary(), "定数を除いて");
    has(&page("T(au+bv)=aT(u)+bT(v)").summary(), "値の行がまだありません");
    // 2 回動かす: 90° の回転は T(T(u)) = −u
    let turn = "T(au+bv)=aT(u)+bT(v) ; T(1,0)=(0,1) ; T(0,1)=(-1,0)";
    has(&page(&format!("{turn} ; T(T(u))=-u")).kind("T(T(u))=-u"), "成り立つ（真）");
    has(&page(&format!("{turn} ; T(T(u))=u")).kind("T(T(u))=u"), "成り立たない");
}

#[test]
fn vector_values() {
    let p = page("C(au+bv,w)=aC(u,w)+bC(v,w) ; C(u,v)=-C(v,u) ; C(e_1,e_2)=e_3 ; C(e_2,e_3)=e_1 ; C(e_3,e_1)=e_2");
    assert_eq!(p.exact("C((1,2,3),(4,5,6))"), "(-3,6,-3)");
    assert_eq!(p.exact("C(e_2,e_1)"), "(0,0,-1)");
    let q = |row: &str| page(&format!("{} ; {row}", p.rows.join(" ; "))).kind(row);
    has(&q("@forall(u∈[-∞,∞]×[-∞,∞]×[-∞,∞]) @forall(v∈[-∞,∞]×[-∞,∞]×[-∞,∞]) C(u,v)=u×v"), "成り立つ（真）");
    has(&q("@forall(u∈[-∞,∞]×[-∞,∞]×[-∞,∞]) @forall(v∈[-∞,∞]×[-∞,∞]×[-∞,∞]) C(u,v)=v×u"), "成り立たない");
}

#[test]
fn functions_of_matrices() {
    let base = "f(A+B)=f(A)+f(B) ; f(cA)=cf(A) ; f(AB)=f(BA)";
    let p = page(&format!("{base} ; f(I_2)=2"));
    has(&p.kind("f(AB)=f(BA)"), "f の性質");
    has(&p.summary(), "f(A)=A_{1,1}+A_{2,2}");
    assert_eq!(p.exact("f( ⟦1,2;3,4⟧ )"), "5");
    // f(AB) = f(BA) が無ければ決まらない
    has(&page("f(A+B)=f(A)+f(B) ; f(cA)=cf(A) ; f(I_2)=2").summary(), "定数を除いて");
    // f(AB) = f(A)f(B) も満たす線型の f は、2 次では無い（f(I) = 2 とぶつかる）
    has(&page(&format!("{base} ; f(I_2)=2 ; f(AB)=f(A)f(B)")).kind("f(AB)=f(A)f(B)"), "成り立たない");
}

#[test]
fn sliders() {
    let base = format!("{LINE} ; {SWAP}");
    // 残った定数 c のスライダー
    let p = page(&base).with("c", 3.0);
    assert_eq!(p.exact("D((1,2),(3,4))"), "-6");
    // 定数のスライダーを動かすと、性質の行の図の値も変わる（前の値の答えを使い回さない）
    let picture = |c: f64| format!("{:?}", page(&base).with("c", c).scene(SWAP));
    let shown = [2.0, 1.5, 2.0].map(picture);
    assert!(shown[0] != shown[1] && shown[0] == shown[2] && shown[0].contains("= 10") && shown[1].contains("= 7.5"), "{}", shown[1]);
    // 値の行の右辺のスライダー
    let p = page(&format!("{base} ; D(e_1,e_2)=q")).with("q", 2.0);
    assert_eq!(p.exact("D((1,2),(3,4))"), "-4");
    has(&p.summary(), "D(u,v)=q\\,(u_1 v_2-u_2 v_1)");
    // 引数の中のスライダー: D((a,0),(0,1)) = a は、a = 0 なら何も決めない
    let row = "D((a,0),(0,1))=a";
    assert_eq!(page(&format!("{base} ; {row}")).with("a", 2.0).exact("D((1,2),(3,4))"), "-2");
    has(&page(&format!("{base} ; {row}")).with("a", 0.0).scene(SWAP).notes.join(""), "定数を除いて");
    // 性質の行の a・b・u がスライダーでも、「どんな数でも」
    let p = page(&format!("{base} ; D(e_1,e_2)=1")).with("a", 2.0).with("b", 0.5).with("u", 1.0);
    assert_eq!(p.exact("D((1,2),(3,4))"), "-2");
    // 今の値のときだけ合う
    let two = format!("{base} ; D(e_1,e_2)=q ; D(e_2,e_1)=-2");
    has(&page(&two).with("q", 2.0).kind("D(e_2,e_1)=-2"), "今の値では成り立つ");
    has(&page(&two).with("q", 3.0).kind("D(e_2,e_1)=-2"), "成り立たない");
    // ぶつかっても、まとめの行の絵と説明の数は変わらない（スライダーを動かしている間に、下の行がずれない）
    let scenes = [2.0, 3.0].map(|q| page(&two).with("q", q).scene("D(e_1,e_2)=q"));
    assert!(scenes.iter().all(|s| s.frames.is_some() && s.notes.len() == scenes[0].notes.len()));
    // 使う行も、性質の行のスライダーを使ったと数える（戻したときに計算し直される）
    for q in [2.0, 3.0] {
        let names = page(&two).with("q", q).look("D((1,2),(3,4))").used_params;
        assert!(names.contains(&"q".to_string()), "{names:?}");
    }
}

/// 今までの読みを奪わない
#[test]
fn other_readings_stay() {
    let same = |rows: &str, row: &str| {
        let p = page(rows);
        let mut r = [row.to_string()];
        let _d = graph_core::generic::install(rows.replace(" ; ", "\n").as_str(), &mut r, &p.params);
        assert!(!r[0].contains("@axiom"), "{row} を性質の行と読んだ");
    };
    same("f(x)=x^2", "f(x+y)=f(x)+f(y)");
    same("a_(n+1)=2a_(n),a_1=1", "a_(n+1)=2a_(n),a_1=1");
    same("f'(x)=f(x) ; f(0)=1", "f(0)=1");
    same("f(x,y)=0", "f(x,y)=0");
    same("D(u,v)=u_1v_2-u_2v_1", "D(u,v)=u_1v_2-u_2v_1");
    same("f(x+1)=f(x)+2", "f(x+1)=f(x)+2");
    same("f(n)=nf(n-1) ; f(0)=1", "f(n)=nf(n-1)");
    same("T_4(x)+T_4(y)+T_4(z)=0", "T_4(x)+T_4(y)+T_4(z)=0");
    same("J_0(u+v)=J_0(u)+J_0(v)", "J_0(u+v)=J_0(u)+J_0(v)");
    same("g(x)+g(y)+g(z)=0", "g(x)+g(y)+g(z)=0");
    // スライダーなら積
    let p = page("a(x+y)=a(x)+a(y)").with("a", 2.0);
    has(&p.kind("a(x+y)=a(x)+a(y)"), "陰関数");
    // 性質の行があっても、図の行は図のまま
    let p = page(&format!("{LINE} ; {SWAP} ; D(e_1,e_2)=1"));
    has(&p.kind("D((x,1),(2,y))=0"), "陰関数");
}

/// 書いている途中（どの行までを書いても）、性質の行に誤りを出さない
#[test]
fn no_errors_on_the_way() {
    let all = [LINE3, SWAP12, SWAP23, "D(e_1,e_2,e_3)=1"];
    for n in 1..=all.len() {
        let p = page(&all[..n].join(" ; "));
        let structural = all[..n].iter().any(|r| r.contains('w'));
        for r in all[..n].iter().filter(|_| structural) {
            p.look(r);
        }
        p.look("D((2,0,1),(1,3,-1),(0,5,4))");
    }
    // 順番を変えても、答えは同じ
    let p = page(&format!("D(e_1,e_2)=1 ; {SWAP} ; {LINE}"));
    assert_eq!(p.exact("D((1,2),(3,4))"), "-2");
    has(&p.summary(), "これで 1 つに決まります");
}

#[test]
fn declarations() {
    let p = page("@mapdecl(D;2,2;1)");
    has(&p.kind("@mapdecl(D;2,2;1)"), "ℝ² × ℝ² → ℝ");
    // 宣言の成分の数と、値の行の成分の数が違う
    let p = page(&format!("@mapdecl(D;3,3;1) ; {LINE} ; {SWAP}"));
    has(&p.summary(), "\\mathbb{R}^3\\times \\mathbb{R}^3");
    has(&p.summary(), "D(e₁, e₂)");
}

#[test]
fn pictures() {
    let p = page(&format!("{LINE} ; {SWAP}"));
    let s = p.scene(SWAP);
    assert_eq!(s.handles.len(), 2);
    assert!(matches!(&s.actions[0].what, Act::AddRows(v) if v == &["c=1".to_string()]));
    let p0 = s.actions.clone();
    let f = s.frames.as_ref().unwrap();
    assert_eq!(f.texts.len(), f.times.len());
    // 初めの絵: u = (3,1)・v = (1,2) の平行四辺形の面積 5。どのコマでも、正の側 − 負の側は 5
    let signed = |data: &[f64]| -> f64 {
        data.chunks(9).map(|t| 0.5 * ((t[3] - t[0]) * (t[7] - t[1]) - (t[4] - t[1]) * (t[6] - t[0]))).sum()
    };
    let track = |k: usize| f.tracks.iter().find(|t| t.target == Target::Fills(k)).unwrap();
    let n = f.times.len();
    for k in [0, 22, 44, 66, 88, n - 1] {
        let sum: f64 = [0, 1].iter().map(|j| { let d = &track(*j).data; let w = d.len() / n; signed(&d[k * w..(k + 1) * w]) }).sum();
        assert!((sum - 5.0).abs() < 1e-9, "コマ {k}: {sum}");
    }
    has(&s.labels[0].text, "5 c");
    // 値が決まれば、定数のボタンは無く、値が出る。ほかの行に絵は無い
    let p = page(&format!("{LINE} ; {SWAP} ; D(e_1,e_2)=2"));
    let s = p.scene("D(e_1,e_2)=2");
    assert!(s.actions.is_empty());
    has(&s.labels[0].text, "= 10");
    assert!(p.scene(LINE).fills.is_empty());
    // ボタンは、c のスライダーを足す前も後も 1 つ（式の下の高さが同じ）
    assert_eq!(p0.len(), 1);
    let s = page(&format!("{LINE} ; {SWAP}")).with("c", 1.0).scene(SWAP);
    assert_eq!(s.actions.len(), 1);
}
