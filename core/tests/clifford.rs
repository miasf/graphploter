//! クリフォード代数の積の行（文書 40 の EA6。`core/src/exterior/clifford.rs`）。答えは手計算。式は計算エンジンの文（latexToText の出力）
//!
//! 流すのは `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(clifford)' < /dev/null`

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::scene::Scene;
use graph_core::views::{look, Look};
use num_complex::Complex64;

/// 行の集まり（`;;` 区切り）と、スライダー（`$t=1`）
#[derive(Clone)]
struct Page {
    rows: Vec<String>,
    params: Params,
}

fn page(rows: &str) -> Page {
    let mut out = Page { rows: Vec::new(), params: Params::new() };
    for r in rows.split(";;").map(str::trim).filter(|r| !r.is_empty()) {
        match r.strip_prefix('$').and_then(|r| r.split_once('=')) {
            Some((n, v)) => {
                out.params.insert(n.into(), Complex64::new(v.parse().unwrap(), 0.0));
            }
            None => out.rows.push(r.into()),
        }
    }
    out
}

impl Page {
    fn and(&self, rows: &str) -> Page {
        let more = page(rows);
        let mut out = self.clone();
        out.rows.extend(more.rows);
        out.params.extend(more.params);
        out
    }

    /// 画面と同じ入口で読む
    fn try_look(&self, row: &str) -> Result<(Look, Vec<String>), String> {
        let mut r = [row.to_string()];
        let mut rows = self.rows.clone();
        rows.push(row.to_string());
        let _d = graph_core::generic::install(&rows.join("\n"), &mut r, &self.params)?;
        let l = look(&r[0], &self.params, &Space::standard(), [-6.0, 6.0, -6.0, 6.0, -6.0, 6.0], true, "")?;
        Ok((l, graph_core::expand::notes()))
    }

    #[track_caller]
    fn kind(&self, row: &str) -> String {
        self.try_look(row).unwrap_or_else(|e| panic!("{row}（{:?}）: {e}", self.rows)).0.kind
    }

    #[track_caller]
    fn scene(&self, row: &str) -> Scene {
        match self.try_look(row).unwrap_or_else(|e| panic!("{row}: {e}")).0.plot {
            Plot::Scene(s) => *s,
            _ => panic!("{row} は絵でない"),
        }
    }

    /// 種類の文と注の全部
    #[track_caller]
    fn all(&self, row: &str) -> String {
        let (l, notes) = self.try_look(row).unwrap_or_else(|e| panic!("{row}（{:?}）: {e}", self.rows));
        let more = if let Plot::Scene(s) = &l.plot { s.notes.join(" / ") } else { String::new() };
        format!("{} / {more} / {}", l.kind, notes.join(" / "))
    }

    /// 元の値（種類の文の、名前の後ろ）
    #[track_caller]
    fn is(&self, row: &str, want: &str) {
        let k = self.all(row);
        let head = k.split(" / ").next().unwrap_or("");
        assert!(head.ends_with(&format!(" {want}")) || k.contains(&format!("計算した値: {want} /")) || k.contains(&format!("計算した値: {want}）")), "{row}（{:?}）: 「{k}」が {want} でない", self.rows);
    }

    /// `真 ;; 偽` の組
    #[track_caller]
    fn holds(&self, row: &str) {
        let k = self.kind(row);
        assert!(k.starts_with("成り立つ（真）"), "{row}（{:?}）が真でない: {k}", self.rows);
    }

    #[track_caller]
    fn fails(&self, row: &str) {
        let k = self.kind(row);
        assert!(k.starts_with("成り立たない（偽）"), "{row}（{:?}）が偽でない: {k}", self.rows);
    }

    #[track_caller]
    fn refused(&self, row: &str, part: &str) {
        match self.try_look(row) {
            Ok(l) => panic!("{row} は断るはず: {}", l.0.kind),
            Err(e) => has(&e, part),
        }
    }

    /// ベクトルの行の矢印の先
    #[track_caller]
    fn tip(&self, row: &str) -> [f64; 2] {
        let s = self.scene(row);
        assert_eq!(s.arrows.len(), 1, "{row} の矢印");
        [s.arrows[0].to[0], s.arrows[0].to[1]]
    }
}

#[track_caller]
fn has(text: &str, part: &str) {
    assert!(text.contains(part), "「{text}」に「{part}」が無い");
}

#[track_caller]
fn near(a: [f64; 2], b: [f64; 2]) {
    assert!((a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9, "{a:?} と {b:?}");
}

/// 標準の計量の平面を、3 通りの始め方で
const PLANE: [&str; 7] = [
    "e_1^(2)=1;;e_2^(2)=1;;e_1e_2=-e_2e_1",
    "e_1^(2)=1, e_2^(2)=1, e_1e_2+e_2e_1=0",
    "V=ℝ^(2);;e_(i)e_(j)+e_(j)e_(i)=2 @cdiff(ij)",
    "V=ℝ^(2);;@forall(v∈V) v^(2)=g(v,v)",
    "g(u,v)=u_1v_1+u_2v_2;;v^(2)=g(v,v)",
    "V=ℝ^(2);;g=⟦1,0;0,1⟧;;@cl (V,g)=T(V)/{ideal}(v⊗v-g(v,v))",
    "V=ℝ^(2);;C=T(V)/{ideal}(v⊗v-g(v,v)1∣v∈V)",
];

/// 計量 (+, −) の平面
const SPLIT: [&str; 6] = [
    "e_1^(2)=1;;e_2^(2)=-1;;e_1e_2=-e_2e_1",
    "g=⟦1,0;0,-1⟧;;e_(i)e_(j)+e_(j)e_(i)=2g_(ij)",
    "g(u,v)=u_1v_1-u_2v_2;;v^(2)=g(v,v)",
    "q(v)=v_1^(2)-v_2^(2);;v^(2)=q(v)",
    "g= {diag} (-1,1);;v^(2)=-g(v,v)",
    "V=ℝ^(2);;g(u,v)=u_1v_1-u_2v_2;;C=T(V)/{ideal}(v⊗v-g(v,v)∣v∈V)",
];

// ---- 1. 始め方 ----

#[test]
fn every_start_gives_the_same_products() {
    for (pages, rows) in [
        (&PLANE[..], [("(2+e_1)(e_1+3e_2)", "1 + 2 e₁ + 6 e₂ + 3 e₁e₂"), ("e_2e_1", "−e₁e₂"), ("e_1e_2e_1", "−e₂"), ("(e_1+e_2)^(2)", "2"), ("(e_1e_2)^(2)", "−1")]),
        (&SPLIT[..], [("(2+e_1)(e_1+3e_2)", "1 + 2 e₁ + 6 e₂ + 3 e₁e₂"), ("(e_1+3e_2)(2+e_2)", "−3 + 2 e₁ + 6 e₂ + e₁e₂"), ("e_1e_2e_1", "−e₂"), ("(e_1+e_2)^(2)", "0"), ("(e_1e_2)^(2)", "1")]),
    ] {
        for p in pages {
            for (row, want) in rows {
                page(p).is(row, want);
            }
        }
    }
}

#[test]
fn the_rows_say_the_metric_and_the_sign() {
    let p = page(PLANE[0]);
    has(&p.all("e_1e_2=-e_2e_1"), "e₁² = 1、e₂² = 1、e₁e₂ = −e₂e₁");
    has(&p.all("e_1e_2=-e_2e_1"), "4 次元");
    has(&page(SPLIT[4]).all("v^(2)=-g(v,v)"), "v² = −g(v,v)");
    has(&page(SPLIT[2]).all("v^(2)=g(v,v)"), "v² = +g(v,v)");
    has(&page(PLANE[3]).all("@forall(v∈V) v^(2)=g(v,v)"), "標準の内積としました");
    // 決めた v があれば、その値も
    has(&page("v=(1,2)").all("v^(2)=g(v,v)"), "v² = 5");
    has(&page("w=(1,-2);;g=⟦2,1;1,3⟧").all("w^(2)=g(w,w)"), "w² = 10");
    let one = page("");
    has(&one.all("e_1^(2)=-1"), "e₁² = −1");
}

#[test]
fn missing_rules_are_named() {
    let p = page("e_1^(2)=1;;e_2^(2)=1");
    has(&p.all("e_2^(2)=1"), "e₁e₂ と e₂e₁ の関係");
    p.refused("(e_1e_2)^(2)=-1", "e₁e₂ と e₂e₁ の関係");
    page("e_1^(2)=1;;e_1e_2=-e_2e_1").refused("e_1e_2e_1", "e₂² の値");
    page(PLANE[0]).refused("e_1e_3", "e₃ の積の決まりがありません");
    page("").try_look("@cl (V,g)=T(V)/{ideal}(v⊗v-g(v,v))").map(|l| has(&format!("{:?}", if let Plot::Scene(s) = l.0.plot { s.notes.clone() } else { Vec::new() }), "V=ℝ^2")).unwrap();
    let g = "{gamma_mu} {gamma_nu} + {gamma_nu} {gamma_mu} =2g_(mu nu)";
    has(&page("").all(g), "g が決まっていません");
    has(&page("").all("{gamma}_1 {gamma}_2+ {gamma}_2 {gamma}_1=0"), "γ₁² の値");
    // 対称でない計量・大きさの違う計量
    page("V=ℝ^(3);;g=⟦2,1;1,3⟧;;@forall(v∈V) v^(2)=g(v,v)").refused("e_1e_2", "3 次元");
}

/// 決まりがそろった後の行は、確かめる等式
#[test]
fn later_rules_are_checked() {
    let p = page("V=ℝ^(3);;@forall(v∈V) v^(2)=g(v,v)");
    p.holds("e_1^(2)=1");
    p.fails("e_1^(2)=-1");
    p.holds("e_(i)e_(j)+e_(j)e_(i)=2 @cdiff(ij)");
    p.fails("e_(i)e_(j)+e_(j)e_(i)=-2 @cdiff(ij)");
    p.holds("e_(i)e_(j)=-e_(j)e_(i)");
    p.fails("e_(i)e_(j)=e_(j)e_(i)");
    p.holds("e_1^(2)=1, e_2^(2)=1, e_1e_2=-e_2e_1");
    p.fails("e_1^(2)=1, e_2^(2)=-1, e_1e_2=-e_2e_1");
    page(PLANE[0]).fails("e_1e_2=e_2e_1");
    // 次元を決めていないとき、番号が全部ちがう場合まで調べる（2 次元だけなら真になる）
    let q = page("e_(i)^(2)=1;;e_(i)e_(j)=-e_(j)e_(i)");
    q.fails("e_(i)e_(j)e_(k)=e_(k)e_(j)e_(i)");
    page("V=ℝ^(2);;e_(i)^(2)=1;;e_(i)e_(j)=-e_(j)e_(i)").holds("e_(i)e_(j)e_(k)=e_(k)e_(j)e_(i)");
    page("v=(1,2);;v^(2)=g(v,v)").fails("e_1^(2)=-1");
}

// ---- 2. 積の計算 ----

#[test]
fn vectors_multiply() {
    let p = page("u=(3,1);;v=(1,2);;v^(2)=g(v,v)");
    p.is("uv", "5 + 5 e₁e₂");
    p.is("vu", "5 − 5 e₁e₂");
    p.is("v^(2)", "5");
    p.is("uvu", "20 e₁ − 10 e₂");
    p.is("(u∧v)^(2)", "−25");
    p.is("v^(-1)", "1/5 e₁ + 2/5 e₂");
    p.holds("uv=u*v+u∧v");
    p.fails("uv=u*v-u∧v");
    p.holds("uv=g(u,v)+u∧v");
    p.fails("uv=2g(u,v)+u∧v");
    p.holds("uv+vu=2g(u,v)");
    p.fails("uv+vu=g(u,v)");
    p.holds("v v^(-1)=1");
    p.fails("v v^(-1)=2");
    let q = page("a=(1,0,2);;b=(0,1,1);;c=(1,1,0);;g(u,v)=u*v;;v^(2)=g(v,v)");
    // abc の 3 次の部分は det[a b c] = 1(0−1) − 0 + 2(0−1) = −3
    q.is("a∧b∧c", "−3 e₁∧e₂∧e₃");
    // abc = (a·b)c − (a·c)b + (b·c)a + a∧b∧c = 2c − b + a + …
    q.is("abc", "3 e₁ + e₂ + e₃ − 3 e₁e₂e₃");
}

#[test]
fn a_slanted_metric() {
    // e₁²=2・e₂²=3・g₁₂=1
    let p = page("g=⟦2,1;1,3⟧;;v^(2)=g(v,v)");
    p.is("e_2e_1", "2 − e₁e₂");
    p.is("(e_1e_2)^(2)", "−6 + 2 e₁e₂");
    p.is("(e_1+e_2)^(2)", "7");
    p.is("e_1∧e_2", "−1 + e₁e₂");
    has(&p.all("e_1e_2"), "1 + e₁∧e₂");
    p.holds("e_1e_2+e_2e_1=2");
    p.fails("e_1e_2+e_2e_1=0");
    p.holds("uv=g(u,v)+u∧v");
    p.fails("uv=g(u,v)-u∧v");
    p.holds("e_1^(-1)=(1/2)e_1");
    p.fails("e_1^(-1)=e_1");
    p.holds("(e_1e_2)^(-1)=e_2^(-1)e_1^(-1)");
    p.fails("(e_1e_2)^(-1)=e_1^(-1)e_2^(-1)");
    p.refused("uv=u*v+u∧v", "g(u,v) と書く");
    // 同じ計量を、生成元の決まりで
    let r = page("e_1^(2)=2;;e_2^(2)=3;;e_1e_2+e_2e_1=2");
    r.is("(e_1e_2)^(2)", "−6 + 2 e₁e₂");
    r.is("e_2e_1", "2 − e₁e₂");
}

#[test]
fn inverses() {
    let p = page(SPLIT[2]);
    p.refused("(e_1+e_2)^(-1)", "逆元 v⁻¹ はありません");
    p.refused("(1+e_1)^(-1)", "逆元はありません");
    p.is("(2+e_1)^(-1)", "2/3 − 1/3 e₁");
    p.is("(2e_1+e_2)^(-1)", "2/3 e₁ + 1/3 e₂");
    p.holds("v^(-1)=((v)/(g(v,v)))");
    p.fails("v^(-1)=((v)/(2g(v,v)))");
    p.fails("v^(-1)=((-v)/(g(v,v)))");
    has(&p.all("v^(-1)=((v)/(g(v,v)))"), "0 でないとき");
    // 3 次元の、ベクトルの積でない元: x x̃ が数でない
    let q = page("V=ℝ^(3);;@forall(v∈V) v^(2)=g(v,v);;x_1=2+e_1+e_2e_3");
    q.holds("(2+e_1+e_2e_3)(2+e_1+e_2e_3)^(-1)=1");
    q.fails("(2+e_1+e_2e_3)(2-e_1+e_2e_3)^(-1)=1");
}

#[test]
fn dimensions() {
    let p = page("");
    p.holds("@dim @cl (ℝ^(3))=8");
    p.fails("@dim @cl (ℝ^(3))=9");
    p.holds("@dim @cl (ℝ^(5))=2^(5)");
    p.is("@dim @cl (ℝ^(4))", "16");
    page("V=ℝ^(n)").holds("@dim @cl (V,g)=2^(n)");
    page("V=ℝ^(n)").fails("@dim @cl (V,g)=2n");
    let c = page(PLANE[6]);
    c.holds("@dim C=4");
    c.fails("@dim C=3");
    c.holds("1+e_1e_2∈C");
    has(&c.kind("C=T(V)/{ideal}(v⊗v-g(v,v)1∣v∈V)"), "クリフォード代数");
}

// ---- 3. 等式 ----

#[test]
fn letters_stay_letters() {
    let p = page("u=(a,b);;v=(c,d);;g=⟦1,0;0,1⟧;;w^(2)=g(w,w)");
    p.holds("u^(2)=a^(2)+b^(2)");
    p.holds("uv=ac+bd+(ad-bc)e_1e_2");
    p.fails("uv=ac+bd+(ad-bc)e_1e_2+1");
    has(&p.kind("uv=ac+bd+(ad+bc)e_1e_2"), "だけ成り立つ");
    has(&p.kind("u^(2)=a^(2)-b^(2)"), "だけ成り立つ");
    let s = page("$a=1;;$b=2").and("u=(a,b);;v^(2)=g(v,v)");
    s.holds("u^(2)=a^(2)+b^(2)");
    has(&s.kind("u^(2)=a^(2)-b^(2)"), "今の値（b = 2）では偽");
    // 文字の入った計量
    let q = page("e_1^(2)=a;;e_2^(2)=b;;e_1e_2=-e_2e_1");
    q.holds("(e_1e_2)^(2)=-ab");
    has(&q.kind("(e_1e_2)^(2)=ab"), "だけ成り立つ");
}

#[test]
fn quantified_identities() {
    let p = page("V=ℝ^(3);;g(u,v)=u_1v_1+2u_2v_2-u_3v_3;;@forall(v∈V) v^(2)=g(v,v)");
    for (good, bad) in [
        ("@forall(u∈V) @forall(v∈V) uv+vu=2g(u,v)", "@forall(u∈V) @forall(v∈V) uv-vu=2g(u,v)"),
        ("@forall(u∈V) @forall(v∈V) uv=g(u,v)+u∧v", "@forall(u∈V) @forall(v∈V) uv=-g(u,v)+u∧v"),
        ("u∧v=((uv-vu)/(2))", "u∧v=uv-vu"),
        ("g(u,v)=((uv+vu)/(2))", "g(u,v)=((uv+vu)/(3))"),
        ("@forall(u∈V) @forall(v∈V) uvu=2g(u,v)u-g(u,u)v", "@forall(u∈V) @forall(v∈V) uvu=2g(u,v)u+g(u,u)v"),
        ("(e_1e_2e_3)e_1=e_1(e_1e_2e_3)", "(e_1e_2)e_1=e_1(e_1e_2)"),
    ] {
        p.holds(good);
        p.fails(bad);
    }
}

// ---- 4. 回転と鏡映 ----

const TURN: &str = "v^(2)=g(v,v);;R= cos ((t)/(2))- sin ((t)/(2))e_1e_2";

#[test]
fn a_rotor_turns_vectors() {
    for t in ["0", "1", "-2.5", "4"] {
        let p = page(&format!("$t={t};;{TURN};;v=(2,1);;M=⟦cos(t),-sin(t);sin(t),cos(t)⟧"));
        let a: f64 = t.parse().unwrap();
        near(p.tip("Rv {tilde_R}"), [2.0 * a.cos() - a.sin(), 2.0 * a.sin() + a.cos()]);
        p.holds("Rv {tilde_R}=Mv");
        p.holds("R {tilde_R}=1");
        p.holds("R^(-1)= {tilde_R}");
        p.holds("(-R)v {tilde_R}(-1)=Mv");
        // 名前を付ければ、ほかの行からも使える矢印
        has(&p.kind("w=Rv {tilde_R}"), "w の定義。ベクトル");
        near(p.tip("w=Rv {tilde_R}"), [2.0 * a.cos() - a.sin(), 2.0 * a.sin() + a.cos()]);
        has(&p.and("w=Rv {tilde_R}").kind("w*w"), "z = f(x, y)");
        p.and("w=Rv {tilde_R}").holds("w^(2)=5");
    }
    let p = page(&format!("$t=1;;{TURN};;v=(2,1);;M=⟦cos(t),sin(t);-sin(t),cos(t)⟧"));
    p.fails("Rv {tilde_R}=Mv");
    p.fails("RvR=Mv");
    p.fails("R {tilde_R}=2");
}

#[test]
fn a_full_turn_of_the_rotor_is_minus_one() {
    let p = page("V=ℝ^(3);;v^(2)=g(v,v);;R(t)= cos ((t)/(2))- sin ((t)/(2))e_1e_2");
    p.holds("R(2pi)=-1");
    p.fails("R(2pi)=1");
    p.holds("R(4pi)=1");
    p.holds("R(pi)=-e_1e_2");
    p.fails("R(pi)=e_1e_2");
    has(&p.kind("R(t)= cos ((t)/(2))- sin ((t)/(2))e_1e_2"), "R(t) の定義");
}

#[test]
fn reflections() {
    let p = page("n=(1,1);;v=(1,0);;v^(2)=g(v,v)");
    near(p.tip("-nvn^(-1)"), [0.0, -1.0]);
    p.holds("-nvn^(-1)=v-((2n*v)/(n*n))n");
    p.fails("nvn^(-1)=v-((2n*v)/(n*n))n");
    has(&page("n=(1,1);;v^(2)=g(v,v)").kind("f(v)=-nvn^(-1)"), "[0, −1; −1, 0]");
    // 2 回の鏡は回転: e₁ と e₁+e₂ の間は 45°、回るのは 90°
    let q = p.and("m=(1,0);;v=(1,0)");
    near(q.tip("nmvm^(-1)n^(-1)"), [0.0, 1.0]);
    // 長さの √ があっても
    let r = page("n=((1)/(sqrt(2)))(e_1+e_2);;v^(2)=g(v,v);;V=ℝ^(2)");
    r.holds("n^(2)=1");
    r.fails("n^(2)=2");
    r.holds("-ne_1n=-e_2");
    r.fails("-ne_1n=e_2");
}

#[test]
fn exponentials() {
    let p = page("$t=1;;v^(2)=g(v,v);;V=ℝ^(3)");
    p.holds("e^(-((t)/(2))e_1e_2)= cos ((t)/(2))- sin ((t)/(2))e_1e_2");
    p.fails("e^(((t)/(2))e_1e_2)= cos ((t)/(2))- sin ((t)/(2))e_1e_2");
    p.holds("e^(t e_1)= cosh (t)+ sinh (t)e_1");
    p.holds("exp(pi e_2e_3)=-1");
    p.fails("exp(pi e_2e_3)=1");
    page("V=ℝ^(3);;g(u,v)=0;;@forall(v∈V) v^(2)=g(v,v)").holds("e^(e_1e_2)=1+e_1e_2");
}

// ---- 5. 複素数・四元数・時空 ----

#[test]
fn quaternions() {
    let h = page("i^(2)=j^(2)=k^(2)=ijk=-1");
    has(&h.all("i^(2)=j^(2)=k^(2)=ijk=-1"), "k = ij");
    for (good, bad) in [("ij=k", "ji=k"), ("jk=i", "kj=i"), ("ki=j", "ik=j"), ("(ij)k=i(jk)", "(ij)k=-i(jk)"), ("i^(-1)=-i", "i^(-1)=i")] {
        h.holds(good);
        h.fails(bad);
    }
    h.is("(1+2i)(3+j)", "3 + 6 i + j + 2 k");
    let q = h.and("q=1+2i+3j-k");
    q.is("q^(-1)", "1/15 − 2/15 i − 1/5 j + 1/15 k");
    q.is("conj(q)", "1 − 2 i − 3 j + k");
    q.holds("abs(q)^(2)=15");
    q.fails("abs(q)^(2)=14");
    // ほかの文字でも
    page("a^(2)=b^(2)=c^(2)=abc=-1").holds("ab=c");
    // クリフォード代数の中の 3 つ
    let c = page("V=ℝ^(3);;e_(i)^(2)=1;;e_(i)e_(j)=-e_(j)e_(i);;i=e_2e_3;;j=e_1e_3;;k=e_1e_2");
    c.holds("i^(2)=j^(2)=k^(2)=ijk=-1");
    c.holds("ij=k");
    c.fails("ij=-k");
    // j の向きを変えると、ijk = +1
    let d = page("V=ℝ^(3);;e_(i)^(2)=1;;e_(i)e_(j)=-e_(j)e_(i);;i=e_2e_3;;j=e_3e_1;;k=e_1e_2");
    d.holds("ijk=1");
    d.fails("ijk=-1");
    // 平面の i = e₁e₂
    let z = page("e_1^(2)=1;;e_2^(2)=1;;e_1e_2=-e_2e_1;;i=e_1e_2");
    z.holds("i^(2)=-1");
    z.fails("i^(2)=1");
    z.holds("(1+2i)(3-i)=5+5i");
}

#[test]
fn spacetime() {
    let rule = "{gamma_mu} {gamma_nu} + {gamma_nu} {gamma_mu} =2g_(mu nu)";
    let p = page(&format!("g= {{diag}} (1,-1,-1,-1);;{rule}"));
    has(&p.all(rule), "番号は 0 から 3 まで");
    has(&p.kind("g= {diag} (1,-1,-1,-1)"), "計量");
    p.holds("{gamma}_1 {gamma}_2+ {gamma}_2 {gamma}_1=0");
    p.fails("{gamma}_1 {gamma}_2- {gamma}_2 {gamma}_1=0");
    p.holds("{gamma}_0^(2)=1");
    p.fails("{gamma}_1^(2)=1");
    p.holds("({gamma}_0{gamma}_1{gamma}_2{gamma}_3)^(2)=-1");
    p.is("{gamma}_3{gamma}_0", "−γ₀γ₃");
    p.is("({gamma}_0+{gamma}_1)^(2)", "0");
    // 符号を逆に決めれば、逆になる
    let q = page(&format!("g= {{diag}} (-1,1,1,1);;{rule}I"));
    q.holds("{gamma}_1^(2)=1");
    q.fails("{gamma}_0^(2)=1");
}

/// 自分で決めた行列の積で、同じ決まりを確かめる
#[test]
fn matrices_that_satisfy_the_rules() {
    let rule = "{gamma_mu} {gamma_nu} + {gamma_nu} {gamma_mu} =2g_(mu nu)I";
    let real = "{gamma}_0=⟦1,0;0,-1⟧;;{gamma}_1=⟦0,1;-1,0⟧";
    page(&format!("{real};;g=⟦1,0;0,-1⟧")).holds(rule);
    page(&format!("{real};;g=⟦1,0;0,1⟧")).fails(rule);
    let pauli = page("{sigma}_1=⟦0,1;1,0⟧;;{sigma}_2=⟦0,-i;i,0⟧;;{sigma}_3=⟦1,0;0,-1⟧");
    pauli.holds("{sigma}_(i) {sigma}_(j)+ {sigma}_(j) {sigma}_(i)=2 @cdiff(ij)");
    pauli.fails("{sigma}_(i) {sigma}_(j)+ {sigma}_(j) {sigma}_(i)=@cdiff(ij)");
    pauli.holds("{sigma}_(i) {sigma}_(j)=- {sigma}_(j) {sigma}_(i)");
    pauli.fails("{sigma}_(i) {sigma}_(j)= {sigma}_(j) {sigma}_(i)");
    let dirac = "{gamma}_0=⟦1,0,0,0;0,1,0,0;0,0,-1,0;0,0,0,-1⟧;;{gamma}_1=⟦0,0,0,1;0,0,1,0;0,-1,0,0;-1,0,0,0⟧;;{gamma}_2=⟦0,0,0,-i;0,0,i,0;0,i,0,0;-i,0,0,0⟧;;{gamma}_3=⟦0,0,1,0;0,0,0,-1;-1,0,0,0;0,1,0,0⟧";
    page(&format!("{dirac};;g= {{diag}} (1,-1,-1,-1)")).holds(rule);
    page(&format!("{dirac};;g= {{diag}} (-1,1,1,1)")).fails(rule);
}

// ---- 6. 計量が 0 なら外積 ----

#[test]
fn with_no_metric_it_is_the_wedge() {
    let c = page("V=ℝ^(3);;g(u,v)=0;;@forall(v∈V) v^(2)=g(v,v)");
    let w = page("V=ℝ^(3)");
    for (a, b) in [("2e_1-e_3", "e_2+e_3"), ("1+e_1", "e_2-3e_3"), ("e_1+e_2", "e_1+e_2"), ("e_3", "e_1+4e_2")] {
        let x = c.kind(&format!("({a})({b})"));
        let y = w.kind(&format!("({a})∧({b})"));
        // 値の式だけを比べる（∧ の印を外す）
        let tail = |s: &str| s.replace('∧', "").split_once("元 ").map_or("0".to_string(), |x| x.1.to_string());
        assert_eq!(tail(&x), tail(&y), "{a} {b}: {x} / {y}");
        c.holds(&format!("({a})({b})=({a})∧({b})"));
    }
    page("V=ℝ^(3);;@forall(v∈V) v^(2)=g(v,v)").fails("(e_1+e_2)(e_1+e_2)=(e_1+e_2)∧(e_1+e_2)");
    has(&c.all("@forall(v∈V) v^(2)=g(v,v)"), "外積 ∧ と同じ");
}

// ---- 変えてはいけない読み ----

/// 決まりの行が無い一覧の答えは、前の版で出たもの
#[test]
fn rows_without_the_rules_stay() {
    let p = page("u=(3,1);;v=(1,2)");
    assert_eq!(p.kind("uv"), "z = f(x, y)");
    has(&p.kind("uv=u*v+u∧v"), "左 5、右 10");
    p.refused("v^(2)=5", "ベクトルのべき");
    assert_eq!(page("").kind("e_1e_2=-e_2e_1"), "2 個の文字 e₁, …, e₂ の積の決まり");
    page("e_(i)^(2)=0;;e_(i)e_(j)=-e_(j)e_(i)").holds("e_1e_2=-e_2e_1");
    page("").holds("i^(2)=-1");
    assert_eq!(page("g(x,y)=x+y").kind("g(x,y)=x+y"), "g の定義（z = g(x, y)）");
    page("g(x,y)=x+y").refused("v^(2)=g(v,v)", "座標");
    page("").refused("{gamma}_1{gamma}_2", "gamma1");
    // 数を動く文は、数の文のまま
    page("").fails("@forall(z∈ℂ) z^(2)=abs(z)^(2)");
    page("v=(1,2)").holds("@forall(a∈ℝ) a^(2)=abs(a)^(2)");
    let e = page("E={freealgebra}(e_1,e_2)/{ideal}(e_1^(2),e_1e_2+e_2e_1)");
    has(&e.kind("E={freealgebra}(e_1,e_2)/{ideal}(e_1^(2),e_1e_2+e_2e_1)"), "外積代数ではない");
}

/// 決まりの行があっても、クリフォードの積を使わない行は変わらない
#[test]
fn other_rows_on_the_page_stay() {
    let with = page("$a=2;;u=(3,1);;v=(1,2);;v^(2)=g(v,v)");
    let without = page("$a=2;;u=(3,1);;v=(1,2)");
    for row in ["u=(3,1)", "u*v", "u∧v", "2u+v", "y=ax^(2)", "x^(2)+y^(2)=a", "z=xy", "abs(v)", "p∧q", "y=e^(x)", "f(x)=x^(2)", "w=u-v", "x>0∧y>0", "1+2i"] {
        assert_eq!(with.kind(row), without.kind(row), "{row}");
    }
}

/// 積が数になれば、グラフの行にも使える
#[test]
fn numbers_go_on_to_the_other_rows() {
    let p = page("v=(1,2);;v^(2)=g(v,v);;c=v^(2);;a=3");
    let same = page("v=(1,2);;a=3");
    for (row, plain) in [("y=v^(2)x", "y=5x"), ("y=cx", "y=5x"), ("x^(2)+y^(2)=v^(2)", "x^(2)+y^(2)=5"), ("x^(2)+y^(2)<v^(2)", "x^(2)+y^(2)<5"), ("2v^(2)+1", "11")] {
        let (k, w) = (p.kind(row), same.kind(plain));
        assert!(k.starts_with(w.split('（').next().unwrap()), "{row}: {k} / {w}");
    }
    p.holds("c=5");
    p.fails("c=6");
}

/// 有限体の上でも（割り算をしない）
#[test]
fn over_a_finite_field() {
    let p = page("V={vec_F}_3^(2);;@forall(v∈V) v^(2)=g(v,v)");
    p.holds("(e_1+e_2)^(2)=5");
    p.fails("(e_1+e_2)^(2)=1");
    p.holds("(e_1e_2)^(2)=2");
}

#[test]
fn unreadable_rows_say_so() {
    let p = page("u=(3,1);;v=(1,2);;v^(2)=g(v,v)");
    p.refused("uv<3", "まだ読めません");
    p.refused("iuv", "虚数単位");
    p.refused("e_1e_2=i", "虚数単位");
    assert_eq!(p.kind("@sum(i,1,3)i"), page("").kind("@sum(i,1,3)i"));
    p.holds("@sum(i,1,2)e_(i)^(2)=2");
    page("v^(2)=g(v,v);;V=ℝ^(12)").refused("e_1e_2", "大きすぎ");
    page("a=(1,2,3)").and("e_1^(2)=1;;e_2^(2)=1;;e_1e_2=-e_2e_1").refused("a e_1", "3 次元の空間の元と 2 次元");
}
