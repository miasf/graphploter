//! 複素数の集合の所属・包含・量化（文書 34 の NS4）。答えはどれも手計算。文は画面から届く形（`latexToSetText`）で、
//! 単独の行（集合を式に書いたまま）と、`A=…` と名前を付けた行の両方で確かめる。

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

/// 答え: 真・偽・決められない・誤り
#[derive(Debug, PartialEq, Clone, Copy)]
enum T {
    Yes,
    No,
    Open,
    Error,
}

fn kind(s: &Sets, row: &str) -> (T, String) {
    match s.read(row) {
        Ok(k) if k.contains("証明ではない") => (T::Open, k),
        Ok(k) if k.starts_with("成り立つ（真）") => (T::Yes, k),
        Ok(k) if k.starts_with("成り立たない（偽）") => (T::No, k),
        Ok(k) if k.contains("決められません") => (T::Open, k),
        Ok(k) => (T::Error, format!("主張の行でない: {k}")),
        Err(e) => (T::Error, e),
    }
}

/// `rows`（A を使う行と、正しい答え）を、名前と、式に書いたままの両方で
#[track_caller]
fn check(set: &str, rows: &[(&str, bool)]) {
    let mut wrong = Vec::new();
    let named = Sets::new().def(&format!("A={set}"));
    for (row, want) in rows {
        let want = if *want { T::Yes } else { T::No };
        // 画面は、調べる行も定義の行と一緒に渡す。新しく打った行には印が付く
        for s in [named.clone(), named.clone().def(row), named.clone().def(row).set("line=true")] {
            let got = kind(&s, row);
            if got.0 != want {
                wrong.push(format!("A={set} のとき {row}: {got:?}、正しくは {want:?}"));
            }
        }
        for s in [Sets::new(), Sets::new().set("line=true")] {
            let got = kind(&s, &row.replace('A', &format!("({set})")));
            if got.0 != want {
                wrong.push(format!("{}: {got:?}、正しくは {want:?}", row.replace('A', set)));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// 1 行だけの文
#[track_caller]
fn rows(s: &Sets, rows: &[(&str, bool)]) {
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|(row, want)| {
            let got = kind(s, row);
            (got.0 != if *want { T::Yes } else { T::No }).then(|| format!("{row}: {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

const WHOLE: [(&str, bool); 12] = [
    ("2-5i∈A", true),
    ("i∈A", true),
    ("pi∈A", true),
    ("0∈A", true),
    ("sqrt(2)-i∈A", true),
    ("ℝ⊆A", true),
    ("ℂ⊆A", true),
    ("A⊆ℂ", true),
    ("A=ℂ", true),
    ("A≠ℂ", false),
    ("@forall(z∈A) conj(z)∈A", true),
    ("@exists(z∈A) z^(2)=-1", true),
];

// ---------------------------------------------------------------------------
// A: ℂ のいろいろな書き方
// ---------------------------------------------------------------------------

#[test]
fn linear_images_are_the_whole_plane() {
    for set in [
        "⦃a+bi∣a,b∈ℝ⦄",
        "⦃a-bi∣a,b∈ℝ⦄",
        "⦃x+iy∣(x,y)∈[-∞,∞]×[-∞,∞]⦄",
        "⦃a+b(1+i)∣a,b∈ℝ⦄",
        // 名前・向き・係数を変えて
        "⦃s*(2-i)+t*(1+3i)∣s,t∈ℝ⦄",
        "⦃3+2i-p+q*i∣p∈ℝ,q∈ℝ⦄",
        "⦃conj(z)∣z∈ℂ⦄",
        "⦃i*z+1∣z∈ℂ⦄",
        "⦃a+bi+c∣a,b,c∈ℝ⦄",
    ] {
        check(set, &WHOLE);
    }
}

#[test]
fn polar_images_are_the_whole_plane() {
    for set in [
        "⦃re^(i{theta})∣r>=0,0<={theta}<2pi⦄",
        "⦃r(cos{theta}+i sin{theta})∣r>=0,{theta}∈ℝ⦄",
        "⦃e^(w)∣w∈ℂ⦄∪⦃0⦄",
        // 負の大きさ・2 倍の角・ちょうど 1 周の別の始まり
        "⦃re^(it)∣r∈ℝ,0<=t<pi⦄",
        "⦃re^(2i t)∣r>=0,0<t<=pi⦄",
        "⦃re^(it)∣r<=0,-pi<t<=pi⦄",
        "⦃1+i+re^(it)∣r>=0,t∈ℝ⦄",
        "⦃r cos t+i r sin t∣r>=0,t∈[0,2pi)⦄",
    ] {
        check(set, &WHOLE);
    }
}

#[test]
fn functions_onto_the_whole_plane() {
    for set in [
        "⦃z^(2)∣z∈ℂ⦄",
        "⦃z∣(z∈ℂ)∧(z=conj(conj(z)))⦄",
        "@bigcup(n; n>=1) ⦃z∣(z∈ℂ)∧(abs(z)<=n)⦄",
        "ℝ+iℝ",
        "⦃z^(3)-z+i∣z∈ℂ⦄",
        "⦃sin(z)∣z∈ℂ⦄",
        "⦃2cos(z)-1∣z∈ℂ⦄",
        "⦃r^(2)e^(it)∣r∈ℝ,t∈ℝ⦄",
        "⦃1-2^(w)∣w∈ℂ⦄∪⦃1⦄",
        "ℝ-2iℝ",
        "@bigcup(n; n>=0) ⦃z∣(z∈ℂ)∧(abs(z)<n^(2))⦄",
    ] {
        check(set, &WHOLE);
    }
}

// ---------------------------------------------------------------------------
// B: 少し足りないもの
// ---------------------------------------------------------------------------

/// A = ℂ が偽で、説明に反例 `point` がある
#[track_caller]
fn lacks(set: &str, point: &str) {
    for (s, row) in [(Sets::new().def(&format!("A={set}")), "A=ℂ".to_string()), (Sets::new(), format!("{set}=ℂ")), (Sets::new(), format!("ℂ⊆{set}"))] {
        let (t, k) = kind(&s, &row);
        assert!(t == T::No && k.contains(&format!(": {point} は")), "{set} / {row}: {t:?} {k}（反例 {point}）");
    }
}

#[test]
fn sets_with_missing_points() {
    lacks("⦃e^(w)∣w∈ℂ⦄", "0");
    lacks("⦃re^(i{theta})∣r>0,{theta}∈ℝ⦄", "0");
    lacks("⦃re^(i{theta})∣r>=0,0<={theta}<=pi⦄", "−i");
    lacks("⦃a+bi∣a,b∈ℚ⦄", "√2");
    lacks("⦃a+bi∣a∈ℝ,b>0⦄", "0");
    lacks("⦃z∣(z∈ℂ)∧(abs(z)≠1)⦄", "1");
    // 1 周に足りない扇・大きさの上限・整数・抜けた 1 点
    lacks("⦃re^(it)∣r>=0,0<t<2pi⦄", "1");
    lacks("⦃re^(it)∣r>=0,0<=t<=(3pi)/(2)⦄", "1−i");
    lacks("⦃re^(it)∣0<=r<=1,t∈ℝ⦄", "1+i");
    lacks("⦃a+bi∣a,b∈ℤ⦄", "1/2");
    lacks("⦃(1)/(z)∣z∈ℂ∖⦃0⦄⦄", "0");
    lacks("⦃a+2bi∣a∈ℝ,b∈ℤ⦄", "i");
    lacks("⦃t+t i∣t∈ℝ⦄", "1");
    lacks("⦃tan(z)∣z∈ℂ⦄", "i");
    lacks("@bigcup(n; n>=1) ⦃z∣(z∈ℂ)∧(abs(z)<=1-(1)/(n))⦄", "1");
    lacks("ℝ+iℤ", "(1/2)i");
}

#[test]
fn membership_in_images() {
    check("⦃re^(it)∣r>=0,0<=t<=pi⦄", &[("2+5i∈A", true), ("2-5i∈A", false), ("-3∈A", true), ("0∈A", true), ("-i∈A", false), ("ℝ⊆A", true)]);
    check("⦃re^(it)∣r>=0,0<t<pi⦄", &[("-3∈A", false), ("0∈A", true), ("i∈A", true), ("ℝ⊆A", false)]);
    check("⦃re^(it)∣1<r<=2,t∈ℝ⦄", &[("2i∈A", true), ("1∈A", false), ("1+i∈A", true), ("2+i∈A", false)]);
    check("⦃e^(it)∣0<=t<=pi⦄", &[("i∈A", true), ("-i∈A", false), ("(3+4i)/(5)∈A", true), ("(3-4i)/(5)∈A", false), ("1+i∈A", false)]);
    check("⦃e^(w)∣w∈ℂ⦄", &[("0∈A", false), ("-1∈A", true), ("10^(9)i∈A", true)]);
    check("⦃a+bi∣a,b∈ℚ⦄", &[("(1)/(2)-3i∈A", true), ("sqrt(2)∈A", false), ("1+sqrt(3)i∈A", false)]);
    check("⦃a+bi∣a,b∈ℤ⦄", &[("(1)/(2)-3i∈A", false), ("4-3i∈A", true), ("(1+i)^(2)∈A", true)]);
    check("⦃(1)/(z)∣(z∈ℂ)∧(0<abs(z)<1)⦄", &[("2∈A", true), ("1∈A", false), ("1+i∈A", true), ("0∈A", false)]);
}

// ---------------------------------------------------------------------------
// C: 集合を動く量化
// ---------------------------------------------------------------------------

#[test]
fn quantifiers_over_the_plane() {
    rows(
        &Sets::new(),
        &[
            ("@forall(z∈ℂ) abs(z)>=0", true),
            ("@forall(z∈ℂ) abs(z)>0", false),
            ("@forall(z∈ℂ) z conj(z)=abs(z)^(2)", true),
            ("@forall(z∈ℂ) z^(2)=abs(z)^(2)", false),
            ("@forall(z∈ℂ∖⦃0⦄) ((1)/(z))∈ℂ", true),
            ("@forall(z∈ℂ) ((1)/(z))∈ℂ", false),
            ("@exists(x∈ℝ) x^(2)=-1", false),
            ("@exists(z∈ℂ) z^(2)=-1", true),
            ("@exists(z∈ℂ) abs(z)<0", false),
            ("@forall(z∈ℂ) Re(z)<=abs(z)", true),
            ("@forall(z∈ℂ) Re(z)<abs(z)", false),
            ("@forall(z∈ℂ) z+conj(z)=2Re(z)", true),
            ("@forall(z∈ℂ) z-conj(z)=2Im(z)", false),
            ("@forall(z∈ℂ) @forall(w∈ℂ) abs(zw)=abs(z)abs(w)", true),
            ("@forall(z∈ℂ) @forall(w∈ℂ) abs(z+w)=abs(z)+abs(w)", false),
            ("@forall(z∈ℂ) @forall(w∈ℂ) conj(zw)=conj(z)conj(w)", true),
            ("@exists(z∈ℂ) (z^(2)=2i∧Re(z)<0)", true),
            ("@exists(z∈ℂ) (z^(2)=2i∧abs(z)<1)", false),
            ("@forall(z∈ℂ) (z^(4)=1⇒abs(z)=1)", true),
            ("@forall(z∈ℂ) (z=conj(z)⇔z∈ℝ)", true),
            ("@forall(z∈ℂ) z∈ℝ", false),
            ("@forall(z∈ℂ) @forall(w∈ℂ) (zw=0⇒z=0∨w=0)", true),
            ("@forall(z∈ℂ) @forall(w∈ℂ) abs(z+w)<=abs(z)+abs(w)", true),
            ("@forall(z∈ℂ) z^(2)>=0", false),
            ("@exists(z) (z∈ℂ∧z^(2)=-1)", true),
            ("@forall(z) (z∈ℂ⇒abs(z)>=0)", true),
            ("¬(@exists(z∈ℂ) abs(z)<0)", true),
            ("@unique(z∈ℂ) z^(2)=0", true),
            ("@unique(z∈ℂ) z^(2)=1", false),
        ],
    );
}

/// ∀ と ∃ を重ねた文: 逆元・単位元・方程式の解
#[test]
fn alternating_quantifiers() {
    rows(
        &Sets::new(),
        &[
            ("@forall(z∈ℂ∖⦃0⦄) @exists(w∈ℂ) zw=1", true),
            ("@forall(z∈ℂ) @exists(w∈ℂ) zw=1", false),
            ("@forall(z∈ℂ) @exists(w∈ℂ) z+w=0", true),
            ("@exists(w∈ℂ) @forall(z∈ℂ) zw=z", true),
            ("@exists(w∈ℂ) @forall(z∈ℂ) zw=1", false),
            ("@forall(z∈ℂ) @exists(w∈ℂ) w^(2)=z", true),
            ("@forall(z∈ℂ) @exists(w∈ℂ) w^(2)+z w+1=0", true),
            // z = 0 なら w = −1、z ≠ 0 なら 2 次方程式。0·w² + 0·w + 1 = 0 には解が無い
            ("@forall(z∈ℂ) @exists(w∈ℂ) z w^(2)+w+1=0", true),
            ("@forall(z∈ℂ) @exists(w∈ℂ) z w^(2)+z w+1=0", false),
            ("@forall(z∈ℂ) @exists(w∈ℂ) e^(w)=z", false),
            ("@forall(z∈ℂ∖⦃0⦄) @exists(w∈ℂ) e^(w)=z", true),
            ("@exists(z∈ℂ) e^(z)=0", false),
            ("@forall(z∈ℂ) e^(z)≠0", true),
            ("@forall(z∈ℂ) e^(z)≠2", false),
            ("@forall(z∈ℂ) z^(2)+1≠0", false),
            ("@forall(t∈ℝ) abs(e^(it))=1", true),
            ("@forall(t∈ℝ) e^(it)=1", false),
            ("@exists(z∈ℂ) e^(z)=-1", true),
            ("@exists(z∈ℂ) sin(z)=2", true),
            ("@forall(x∈ℝ) x+i∈⦃z∣(z∈ℂ)∧(Im z>0)⦄", true),
            ("@forall(x∈ℝ) x-i∈⦃z∣(z∈ℂ)∧(Im z>0)⦄", false),
            ("@forall(t∈ℝ) e^(it)∈⦃z∣(z∈ℂ)∧(abs(z)=1)⦄", true),
        ],
    );
}

#[test]
fn quantifiers_over_named_sets() {
    check(
        "⦃z∣(z∈ℂ)∧(abs(z)=1)⦄",
        &[
            ("@forall(z∈A) @forall(w∈A) zw∈A", true),
            ("@forall(z∈A) @forall(w∈A) z+w∈A", false),
            ("@forall(z∈A) conj(z)∈A", true),
            ("@forall(z∈A) (1)/(z)∈A", true),
            ("@forall(z∈A) 2z∈A", false),
            ("@exists(z∈A) z^(2)=-1", true),
            ("@exists(z∈A) z^(2)+z+1=0", true),
            ("@exists(z∈A) z^(2)=2", false),
            ("0∈A", false),
        ],
    );
    check(
        "⦃z∣(z∈ℂ)∧(Re z>0)⦄",
        &[
            ("@forall(z∈A) @forall(w∈A) z+w∈A", true),
            ("@forall(z∈A) @forall(w∈A) zw∈A", false),
            ("@forall(z∈A) conj(z)∈A", true),
            ("@forall(z∈A) -z∈A", false),
            ("@exists(z∈A) z^(2)=-1", false),
            ("@exists(z∈A) z^(2)=-1+i", true),
        ],
    );
    check(
        "⦃z∣(z∈ℂ)∧(z^(4)=1)⦄",
        &[
            ("@forall(z∈A) @forall(w∈A) zw∈A", true),
            ("@forall(z∈A) @forall(w∈A) z+w∈A", false),
            ("@forall(z∈A) z^(4)=1", true),
            ("@forall(z∈A) z^(2)=1", false),
            ("@exists(z∈A) z^(2)=-1", true),
            ("@exists(z∈A) z^(2)+z+1=0", false),
            ("A⊆⦃z∣(z∈ℂ)∧(abs(z)=1)⦄", true),
            ("A⊆ℝ", false),
        ],
    );
}

#[test]
fn quantifiers_over_images() {
    check(
        "⦃a+bi∣a,b∈ℚ⦄",
        &[
            ("@forall(z∈A) @forall(w∈A) zw∈A", true),
            ("@forall(z∈A) @forall(w∈A) z+w∈A", true),
            ("@forall(z∈A) conj(z)∈A", true),
            ("@forall(z∈A) sqrt(2)z∈A", false),
            ("@exists(z∈A) z^(2)=-1", true),
            ("@exists(z∈A) z^(2)+z+1=0", false),
            ("@exists(z∈A) z^(2)=2", false),
        ],
    );
    check(
        "⦃a+bi∣a,b∈ℤ⦄",
        &[
            ("@forall(z∈A) @forall(w∈A) zw∈A", true),
            ("@forall(z∈A) z/2∈A", false),
            ("@forall(z∈A) (1+i)z∈A", true),
            ("A⊆⦃a+bi∣a,b∈ℚ⦄", true),
            ("⦃a+bi∣a,b∈ℚ⦄⊆A", false),
        ],
    );
    check(
        "⦃e^(it)∣t∈ℝ⦄",
        &[
            ("@forall(z∈A) @forall(w∈A) zw∈A", true),
            ("@forall(z∈A) @forall(w∈A) z+w∈A", false),
            ("⦃z∣(z∈ℂ)∧(abs(z)=1)⦄=A", true),
            ("⦃z∣(z∈ℂ)∧(abs(z)<=1)⦄=A", false),
        ],
    );
}

#[test]
fn different_ways_to_write_the_same_set() {
    rows(
        &Sets::new(),
        &[
            ("⦃re^(it)∣0<=r<=1,t∈ℝ⦄=⦃z∣(z∈ℂ)∧(abs(z)<=1)⦄", true),
            ("⦃re^(it)∣0<=r<1,t∈ℝ⦄=⦃z∣(z∈ℂ)∧(abs(z)<=1)⦄", false),
            ("⦃re^(it)∣r>0,-(pi)/(2)<t<(pi)/(2)⦄=⦃z∣(z∈ℂ)∧(Re z>0)⦄", true),
            ("⦃re^(it)∣r>=0,-(pi)/(2)<t<(pi)/(2)⦄=⦃z∣(z∈ℂ)∧(Re z>0)⦄", false),
            ("⦃a+bi∣a∈ℝ,b>0⦄=⦃z∣(z∈ℂ)∧(Im z>0)⦄", true),
            ("⦃e^(w)∣w∈ℂ⦄=ℂ∖⦃0⦄", true),
            ("⦃2^(w)∣w∈ℂ⦄=ℂ∖⦃0⦄", true),
            ("⦃1^(w)∣w∈ℂ⦄=ℂ∖⦃0⦄", false),
            ("⦃a+bi∣a^(2)+b^(2)<=1⦄=⦃z∣(z∈ℂ)∧(abs(z)<=1)⦄", true),
            ("⦃a+bi∣a^(2)+b^(2)<1⦄=⦃z∣(z∈ℂ)∧(abs(z)<=1)⦄", false),
            ("⦃e^(w)∣(w∈ℂ)∧(Re w<0)⦄=⦃z∣(z∈ℂ)∧(0<abs(z)<1)⦄", true),
            ("⦃e^(w)∣(w∈ℂ)∧(Re w<=0)⦄=⦃z∣(z∈ℂ)∧(0<abs(z)<1)⦄", false),
            ("⦃2z+i∣(z∈ℂ)∧(abs(z)<1)⦄=⦃z∣(z∈ℂ)∧(abs(z-i)<2)⦄", true),
            ("⦃2z+i∣(z∈ℂ)∧(abs(z)<1)⦄=⦃z∣(z∈ℂ)∧(abs(z-i)<1)⦄", false),
            ("⦃(1)/(z)∣(z∈ℂ)∧(abs(z)>1)⦄=⦃z∣(z∈ℂ)∧(0<abs(z)<1)⦄", true),
            ("ℝ+iℝ=⦃a+bi∣a,b∈ℝ⦄", true),
            ("⦃z∣(z∈ℂ)∧(0<arg z<(pi)/(4))⦄=⦃z∣(z∈ℂ)∧(0<Im z<Re z)⦄", true),
            ("⦃z∣(z∈ℂ)∧(0<=arg z<(pi)/(4))⦄=⦃z∣(z∈ℂ)∧(0<Im z<Re z)⦄", false),
            ("⦃re^(it)∣r>0,0<t<(pi)/(3)⦄=⦃z∣(z∈ℂ)∧(0<arg z<(pi)/(3))⦄", true),
            ("ℝ+iℤ⊆⦃a+bi∣a,b∈ℤ⦄", false),
            ("⦃t+ti∣t∈ℝ⦄⊆⦃z∣(z∈ℂ)∧(Re z=Im z)⦄", true),
            ("⦃t+t^(2)i∣t∈ℝ⦄⊆⦃z∣(z∈ℂ)∧(Im z>=0)⦄", true),
            ("⦃t+t^(2)i∣t∈ℝ⦄⊆⦃z∣(z∈ℂ)∧(Im z>0)⦄", false),
            ("@bigcup(n; n>=1) ⦃z∣(z∈ℂ)∧(abs(z)<=1-(1)/(n))⦄=⦃z∣(z∈ℂ)∧(abs(z)<1)⦄", true),
            ("@bigcap(n; n>=1) ⦃z∣(z∈ℂ)∧(abs(z)<1+(1)/(n))⦄=⦃z∣(z∈ℂ)∧(abs(z)<=1)⦄", true),
        ],
    );
}

/// 条件の中で複素数を動く ∃・∀
#[test]
fn quantifiers_in_the_condition() {
    check("⦃w∣(w∈ℂ)∧(@exists(z∈ℂ) w=z^(2))⦄", &[("-1∈A", true), ("A=ℂ", true)]);
    // 1 次の方程式で決まる変数・決まらない変数
    check("⦃z∣(z∈ℂ)∧(@forall(w∈ℂ) (w=iz⇒Re w>0))⦄", &[("-i∈A", true), ("i∈A", false), ("⦃w∣(w∈ℂ)∧(Im w<0)⦄=A", true)]);
    // 名前の重なり: 集合の点と、中の ∃ の変数が同じ名前・内と外を入れ替えた名前
    check("⦃z∣(z∈ℂ)∧(@exists(w∈ℂ) z=w^(2)+1)⦄", &[("i∈A", true), ("@forall(w∈ℂ) w∈A", true), ("@forall(z∈A) @exists(w∈A) z=w^(2)", true)]);
    check("⦃z∣(z∈ℂ)∧(@forall(w∈ℂ) abs(zw)=abs(w))⦄", &[("i∈A", true), ("2∈A", false)]);
    check("⦃z∣(z∈ℂ)∧(@exists(w∈ℂ) (z=2w∧abs(w)<1))⦄", &[("i∈A", true), ("2∈A", false), ("(3)/(2)∈A", true), ("A⊆⦃w∣(w∈ℂ)∧(abs(w)<2)⦄", true), ("⦃w∣(w∈ℂ)∧(abs(w)<=2)⦄⊆A", false)]);
    check("⦃w∣(w∈ℂ)∧(@exists(z∈ℂ) zw=1)⦄", &[("0∈A", false), ("i∈A", true), ("A=ℂ", false), ("A⊆ℂ∖⦃0⦄", true)]);
}

/// ℂ と、数直線の集合
#[test]
fn the_plane_and_sets_on_the_real_line() {
    check("⦃x∣0<=x<=1⦄", &[("A=ℂ", false), ("A⊆ℂ", true), ("ℂ⊆A", false)]);
    check("⦃x∣x∈ℝ,x^(2)<2⦄", &[("A=ℂ", false), ("A⊆ℂ", true)]);
    rows(&Sets::new(), &[("ℝ⊆ℂ", true), ("ℂ⊆ℝ", false), ("(ℝ∪ℂ)=ℂ", true), ("ℂ∖ℝ⊆ℂ", true), ("ℂ⊆ℂ∖ℝ", false)]);
}

/// 例と反例は、複素数で書く
#[test]
fn examples_and_counterexamples() {
    let s = Sets::new().def("A=⦃z∣(z∈ℂ)∧(abs(z)=1)⦄").def("B=⦃z∣(z∈ℂ)∧(Re z>0)⦄");
    for (row, want) in [
        ("@exists(z∈A) z^(2)=-1", "例: z = i"),
        ("@exists(z∈A) z^(2)+z+1=0", "例: z = −1/2+(√3/2)i"),
        ("@forall(z∈A) @forall(w∈A) z+w∈A", "反例: z = 1、w = 1"),
        ("@forall(z∈ℂ) ((1)/(z))∈ℂ", "反例: z = 0"),
        ("@exists(z∈B) z^(2)=2i", "例: z = 1+i"),
    ] {
        let k = s.read(row).unwrap();
        assert!(k.ends_with(want), "{row}: {k}");
    }
}

/// 決められない文は、分かる言葉で言う（真・偽と言わない）
#[test]
fn undecided_statements_say_what_is_missing() {
    let s = Sets::new();
    let (t, k) = kind(&s, "@forall(z∈ℂ) abs(zeta(z))<10^(30)");
    assert!(t != T::Yes, "{k}");
    assert!(!k.contains("Σ") && !k.contains("Re z"), "{k}");
}

/// スライダーの値で答えが変わる
#[test]
fn sliders_in_the_set() {
    let def = "A=⦃re^(it)∣r>=0,0<=t<=a⦄";
    for (a, i, minus) in [(1.0, false, false), (2.0, true, false), (6.5, true, true)] {
        let s = Sets::new().slider("a", a).def(def);
        assert_eq!(kind(&s, "i∈A").0 == T::Yes, i, "a = {a}");
        assert_eq!(kind(&s, "-i∈A").0 == T::Yes, minus, "a = {a}");
    }
}

// ---------------------------------------------------------------------------
// D: 図（箱は ±5 なので、平面の全部の面積は 100）
// ---------------------------------------------------------------------------

/// 単独の行・定義の行・名前だけの行の図: 塗りの面積、○、破線（入らない縁）と実線（入る縁）の長さ
#[track_caller]
fn drawn(set: &str, area: f64, holes: &[(f64, f64)], dashed: f64, solid: f64) {
    let near = |a: f64, b: f64| (a - b).abs() <= 0.01 * b.abs().max(1.0);
    let given = Sets::new().def(&format!("A={set}"));
    let typed = |s: &Sets| s.clone().set("line=true");
    let rows = [(Sets::new(), set.to_string()), (Sets::new(), format!("A={set}")), (given.clone(), "A".to_string())];
    for (s, row) in rows.iter().flat_map(|(s, row)| [(s.clone(), row), (typed(s), row)]) {
        let g = s.shape(row);
        // 領域と点の和に分けない（濃い塗りになって、抜けた線が見えない）
        assert!(!g.kind.contains("曲線・点の和") || set.contains('∪'), "{row}（A は {set}）: {}", g.kind);
        let at: Vec<[f64; 3]> = holes.iter().map(|p| [p.0, p.1, 0.0]).collect();
        assert!(near(g.area, area) && near(g.dashed, dashed) && near(g.solid, solid) && sets::same_points(&g.holes, &at), "{row}（A は {set}）: 面積 {}・○ {:?}・破線 {}・実線 {} {}", g.area, g.holes, g.dashed, g.solid, g.kind);
    }
}

#[test]
fn drawings_of_the_whole_plane() {
    for set in [
        "⦃a+bi∣a,b∈ℝ⦄",
        "⦃a+b(1+i)∣a,b∈ℝ⦄",
        "⦃re^(i{theta})∣r>=0,0<={theta}<2pi⦄",
        "⦃r(cos{theta}+i sin{theta})∣r>=0,{theta}∈ℝ⦄",
        "⦃e^(w)∣w∈ℂ⦄∪⦃0⦄",
        "⦃z^(2)∣z∈ℂ⦄",
        "@bigcup(n; n>=1) ⦃z∣(z∈ℂ)∧(abs(z)<=n)⦄",
        "ℝ+iℝ",
    ] {
        drawn(set, 100.0, &[], 0.0, 0.0);
    }
}

#[test]
fn drawings_with_missing_parts() {
    use std::f64::consts::PI;
    drawn("⦃e^(w)∣w∈ℂ⦄", 100.0, &[(0.0, 0.0)], 0.0, 0.0);
    drawn("⦃re^(it)∣r>0,t∈ℝ⦄", 100.0, &[(0.0, 0.0)], 0.0, 0.0);
    drawn("⦃re^(it)∣r>=0,0<=t<=pi⦄", 50.0, &[], 0.0, 10.0);
    drawn("⦃a+bi∣a∈ℝ,b>0⦄", 50.0, &[], 10.0, 0.0);
    drawn("⦃z∣(z∈ℂ)∧(abs(z)≠1)⦄", 100.0, &[], 2.0 * PI, 0.0);
    // 抜けた半直線は破線
    drawn("⦃re^(it)∣r>=0,0<t<2pi⦄", 100.0, &[], 5.0, 0.0);
    drawn("⦃re^(it)∣r>=0,0<=t<=(3pi)/(2)⦄", 75.0, &[], 0.0, 10.0);
    drawn("⦃1+i+2re^(it)∣r>1,t∈ℝ⦄", 100.0 - 4.0 * PI, &[], 4.0 * PI, 0.0);
    drawn("⦃(1)/(z)∣(z∈ℂ)∧(abs(z)>1)⦄", PI, &[(0.0, 0.0)], 2.0 * PI, 0.0);
    drawn("⦃e^(w)∣(w∈ℂ)∧(Re w<0)⦄", PI, &[(0.0, 0.0)], 2.0 * PI, 0.0);
    drawn("⦃tan(z)∣z∈ℂ⦄", 100.0, &[(0.0, 1.0), (0.0, -1.0)], 0.0, 0.0);
}

/// 有理数の点は、点の図と、詰まっていることの説明
#[test]
fn drawings_of_rational_points() {
    for (s, row) in [(Sets::new(), "⦃a+bi∣a,b∈ℚ⦄"), (Sets::new(), "A=⦃a+bi∣a,b∈ℚ⦄"), (Sets::new().def("A=⦃a+bi∣a,b∈ℚ⦄"), "A"), (Sets::new(), "ℚ+iℚ")] {
        let g = s.shape(row);
        assert!(g.points.len() > 1000 && g.kind.contains("有理数") && g.kind.contains("y 軸が虚部"), "{row}: {} 点 {}", g.points.len(), g.kind);
    }
}

/// 文字が有界な式の集合・曲線は、今までの図のまま
#[test]
fn bounded_images_are_drawn_as_before() {
    let s = Sets::new();
    for (row, area) in [("⦃x+iy∣x^(2)+y^(2)<1⦄", std::f64::consts::PI), ("⦃e^(it)∣0<=t<=pi⦄", 0.0), ("⦃t+ti∣t∈ℝ⦄", 0.0)] {
        let g = s.shape(row);
        assert!(g.kind.starts_with("像集合") && (g.area - area).abs() < 0.02, "{row}: {} {}", g.area, g.kind);
    }
}

/// 動かす文字と同じ名前のスライダーがあっても、答えは同じ
#[test]
fn sliders_with_the_same_name() {
    for v in [-1.0, 0.0, 2.0] {
        let s = Sets::new().slider("a", v).slider("b", v).slider("t", v).slider("s", v);
        rows(
            &s,
            &[
                ("⦃a+bi∣a,b∈ℝ⦄=ℂ", true),
                ("⦃a+bi∣a∈ℝ,b>0⦄=ℂ", false),
                ("⦃se^(it)∣s>=0,0<=t<=pi⦄=⦃z∣(z∈ℂ)∧(Im z>=0)⦄", true),
                ("⦃se^(it)∣s>0,0<=t<=pi⦄=⦃z∣(z∈ℂ)∧(Im z>=0)⦄", false),
                ("@forall(a∈ℝ) a+i∈⦃z∣(z∈ℂ)∧(Im z>0)⦄", true),
                ("@forall(a∈ℝ) a+i∈⦃z∣(z∈ℂ)∧(Re z>0)⦄", false),
                ("@forall(a∈ℝ) @exists(z∈ℂ) az=1", false),
                ("@forall(a∈ℝ) (a≠0⇒@exists(z∈ℂ) az=1)", true),
                ("@forall(a∈ℂ) @exists(b∈ℂ) ab=1", false),
                ("@forall(a∈ℂ) @exists(b∈ℂ) a+b=1", true),
            ],
        );
        let k = s.read("@forall(a∈ℂ) @exists(b∈ℂ) ab=1").unwrap();
        assert!(k.contains("反例: a = 0"), "{k}");
    }
}
