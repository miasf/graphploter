//! 数の集合の商・位数・生成を、短い書き方と、教科書の定義の式のまま（∀・∃・min・個数）の両方で書いた行（担当 nq1）。
//! どちらも同じ答えになること。真の行と偽の行を対で。文は画面から届く形（`web/src/lib/latex.ts` の `latexToSetText` の出力）。答えは手計算

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

/// 行の並び（` ; ` で区切り、最後の行を読む）と真偽
#[track_caller]
fn check(rows: &[(bool, &str)]) {
    let mut wrong = Vec::new();
    for (want, line) in rows {
        let all: Vec<&str> = line.split(" ; ").collect();
        let (row, defs) = all.split_last().expect("行");
        let got = defs.iter().fold(Sets::new(), |s, d| s.def(d)).read(row).unwrap_or_else(|e| format!("誤り: {e}"));
        if got.contains("（真）") == got.contains("（偽）") || got.contains("（真）") != *want {
            wrong.push(format!("{line}（{want}）: {got}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// 類の上の写像: 宣言の行・合同式・類の等式・差が整数か
#[test]
fn maps_between_classes() {
    check(&[
        (true, "@quotmap(f;ℤ/7ℤ;ℤ/7ℤ;[a];[5a])"),
        (false, "@quotmap(f;ℤ/6ℤ;ℤ/4ℤ;[a];[a])"),
        (true, "@forall(a∈ℤ) @forall(b∈ℤ) mod(( a)-(b),7)=0⇒mod((5a)-(5b),7)=0"),
        (false, "@forall(a∈ℤ) @forall(b∈ℤ) mod(( a)-(b),6)=0⇒mod((a)-(b),4)=0"),
        (true, "@forall(a∈ℤ) @forall(b∈ℤ) [a]_(7) = [b]_(7) ⇒ [5a]_(7) = [5b]_(7)"),
        (false, "@forall(a∈ℤ) @forall(b∈ℤ) [a]_(6) = [b]_(6) ⇒ [a]_(4) = [b]_(4)"),
        (true, "@forall(m∈ℤ) @forall(n∈ℤ) [m]_(12) = [n]_(12) ⇒ [6m]_(8) = [6n]_(8)"),
        (false, "@forall(m∈ℤ) @forall(n∈ℤ) [m]_(12) = [n]_(12) ⇒ [3m]_(8) = [3n]_(8)"),
        (true, "@forall(a∈ℤ) @forall(b∈ℤ) [5a]_(7) = [5b]_(7) ⇒ [a]_(7) = [b]_(7)"),
        (false, "@forall(a∈ℤ) @forall(b∈ℤ) [2a]_(8) = [2b]_(8) ⇒ [a]_(8) = [b]_(8)"),
        (true, "@forall(b∈ℤ) @exists(a∈ℤ) [5a]_(7)=[b]_(7)"),
        (false, "@forall(b∈ℤ) @exists(a∈ℤ) [2a]_(8)=[b]_(8)"),
        (true, "@forall(x∈ℤ) @forall(y∈ℤ) [5(x+y)]_(7)=[5x]_(7) + [5y]_(7)"),
        (false, "@forall(x∈ℤ) @forall(y∈ℤ) [(x+y)^(2)]_(5)=[x^(2)]_(5) + [y^(2)]_(5)"),
        (true, "@forall(x) @forall(y) x-y∈ℤ⇒5x-5y∈ℤ"),
        (false, "@forall(x) @forall(y) x-y∈ℤ⇒((x)/(2))-((y)/(2))∈ℤ"),
        (true, "@forall(x) @forall(n∈ℤ) 5(x+n)-5x∈ℤ"),
        (false, "@forall(x) @forall(n∈ℤ) ((x+n)/(2))-((x)/(2))∈ℤ"),
        (true, "@forall(a∈ℤ) mod(( 5^(6)a)-(a),7)=0"),
        (false, "@forall(a∈ℤ) mod(( 5^(3)a)-(a),7)=0"),
    ]);
}

/// 位数: ord・最小の番号・分母を払う番号
#[test]
fn orders() {
    check(&[
        (true, "{ord} ( [((3)/(8))]_(ℚ/ℤ) )=8"),
        (false, "{ord} ( [((3)/(8))]_(ℚ/ℤ) )=4"),
        (true, "min ⦃n∣(n∈ℕ)∧(n>=1, ((3n)/(8))∈ℤ)⦄=8"),
        (false, "min ⦃n∣(n∈ℕ)∧(n>=1, ((3n)/(8))∈ℤ)⦄=4"),
        (true, "min ⦃k∣(k∈ℕ)∧(k>=1, k*((5)/(12))∈ℤ)⦄=12"),
        (false, "min ⦃k∣(k∈ℕ)∧(k>=1, k*((5)/(12))∈ℤ)⦄=6"),
        (true, "@exists(k∈ℕ) 2^(k)*((3)/(8))∈ℤ"),
        (false, "@exists(k∈ℕ) 2^(k)*((1)/(3))∈ℤ"),
        (true, "@exists(k∈ℕ) 6^(k)*((5)/(12))∈ℤ"),
        (false, "@exists(k∈ℕ) 6^(k)*((5)/(14))∈ℤ"),
        (true, "@forall(x∈ℚ) @exists(n∈ℕ) n>=1∧nx∈ℤ"),
        (false, "@forall(x) @exists(n∈ℕ) n>=1∧nx∈ℤ"),
        (false, "@exists(n∈ℕ) n>=1∧n sqrt(2)∈ℤ"),
        (true, "((3)/(8))+((3)/(4))-((1)/(8))∈ℤ"),
        (false, "((3)/(8))+((3)/(4))-((1)/(4))∈ℤ"),
    ]);
}

/// 平面の商: 類の等式・何倍かの番号・値の等しさ・格子
#[test]
fn planes() {
    check(&[
        (true, "[2]_(ℂ^(×)/(z∼3z))=[6]_(ℂ^(×)/(z∼3z))"),
        (false, "[2]_(ℂ^(×)/(z∼3z))=[7]_(ℂ^(×)/(z∼3z))"),
        (true, "@exists(n∈ℤ) 6=3^(n)*2"),
        (false, "@exists(n∈ℤ) 7=3^(n)*2"),
        (true, "@exists(k∈ℤ) -20=(2i)^(k)*5"),
        (false, "@exists(k∈ℤ) 20=(2i)^(k)*5"),
        (true, "@forall(z∈ℂ) @forall(w∈ℂ) (w=z∨w=-z)⇒w^(2)=z^(2)"),
        (false, "@forall(z∈ℂ) @forall(w∈ℂ) (w=z∨w=-z)⇒w^(3)=z^(3)"),
        (true, "@forall(z∈ℂ) (-z)^(2)=z^(2)"),
        (false, "@forall(z∈ℂ) (-z)^(3)=z^(3)"),
        (true, "@forall(z∈ℂ) @forall(w∈ℂ) z^(2)=w^(2)⇒(w=z∨w=-z)"),
        (false, "@forall(z∈ℂ) @forall(w∈ℂ) z^(4)=w^(4)⇒(w=z∨w=-z)"),
        (true, "@forall(w∈ℂ) @exists(z∈ℂ) z^(2)=w"),
        (true, "@forall(z∈ℂ) (iz)^(4)=z^(4)"),
        (false, "@forall(z∈ℂ) (iz)^(2)=z^(2)"),
        (true, "@exists(m∈ℤ) @exists(n∈ℤ) ((1)/(2))+i-((1)/(2))=m+ni"),
        (false, "@exists(m∈ℤ) @exists(n∈ℤ) ((i)/(2))-((1)/(2))=m+ni"),
        (true, "((1)/(2))+i-((1)/(2))∈ℤ+iℤ"),
        (false, "((i)/(2))-((1)/(2))∈ℤ+iℤ"),
    ]);
}

/// 斉次座標: [1:i] と、λ 倍
#[test]
fn homogeneous_coordinates() {
    check(&[
        (true, "[1:i]=[i:-1]"),
        (false, "[1:i]=[i:1]"),
        (true, "@exists({lambda}∈ℂ∖⦃0⦄) (i,-1)= {lambda} (1,i)"),
        (false, "@exists({lambda}∈ℂ∖⦃0⦄) (i,1)= {lambda} (1,i)"),
        (true, "@exists(mu∈ℂ^(×)) (2,4)= mu (1,2)"),
        (false, "@exists(mu∈ℂ^(×)) (2,5)= mu (1,2)"),
        (true, "@exists(t∈ℂ∖⦃0⦄) (2,4,6)=t(1,2,3)"),
        (false, "@exists(t∈ℂ∖⦃0⦄) (2,4,7)=t(1,2,3)"),
    ]);
}

/// 小数部分: 類の個数・切り捨てた残りの個数・重なり
#[test]
fn fractional_parts() {
    check(&[
        (true, "abs( ⦃ [((3n)/(7))]_(ℝ/ℤ) ∣n∈ℕ⦄ )=7"),
        (false, "abs( ⦃ [((3n)/(7))]_(ℝ/ℤ) ∣n∈ℕ⦄ )=3"),
        (true, "abs( ⦃((3n)/(7))- floor(((3n)/(7)))∣n∈ℕ⦄ )=7"),
        (false, "abs( ⦃((3n)/(7))- floor(((3n)/(7)))∣n∈ℕ⦄ )=3"),
        (true, "abs( ⦃((5k)/(12))- floor(((5k)/(12)))∣k∈ℤ⦄ )=12"),
        (false, "abs( ⦃((5k)/(12))- floor(((5k)/(12)))∣k∈ℤ⦄ )=5"),
        (false, "@forall(m∈ℕ) @forall(n∈ℕ) ((3m)/(7))-((3n)/(7))∈ℤ⇒m=n"),
        (true, "@forall(m∈ℕ) @forall(n∈ℕ) m sqrt(2)-n sqrt(2)∈ℤ⇒m=n"),
        (true, "@forall(m∈ℕ) @forall(n∈ℕ) mod(( m)-(n),7)=0⇔((3m)/(7))-((3n)/(7))∈ℤ"),
    ]);
}

/// 生成: ⟨ ⟩・1 次結合の集合・係数の存在
#[test]
fn spans() {
    check(&[
        (true, "@zspan(6,10,15)=ℤ"),
        (false, "@zspan(4,6)=ℤ"),
        (true, "⦃6a+10b+15c∣a,b,c∈ℤ⦄=ℤ"),
        (false, "⦃4a+6b∣a,b∈ℤ⦄=ℤ"),
        (true, "@exists(a∈ℤ) @exists(b∈ℤ) @exists(c∈ℤ) 6a+10b+15c=1"),
        (false, "@exists(a∈ℤ) @exists(b∈ℤ) 4a+6b=1"),
        (true, "@forall(n∈ℤ) @exists(a∈ℤ) @exists(b∈ℤ) 4a+6b=2n"),
        (false, "@forall(n∈ℤ) @exists(a∈ℤ) @exists(b∈ℤ) 4a+6b=n"),
        (true, "⦃9s+12t∣s,t∈ℤ⦄=3ℤ"),
        (false, "⦃9s+12t∣s,t∈ℤ⦄=6ℤ"),
        (true, "@exists(m∈ℤ) @exists(n∈ℤ) m(2,1)+n(1,3)=(3,4)"),
        (false, "@exists(m∈ℤ) @exists(n∈ℤ) m(2,1)+n(1,3)=(1,1)"),
        (true, "(3,4)∈ ⦃m(2,1)+n(1,3)∣m,n∈ℤ⦄"),
        (false, "(1,1)∈ ⦃m(2,1)+n(1,3)∣m,n∈ℤ⦄"),
    ]);
}

/// 組から作る数: 類の演算と、代表によらないことの定義
#[test]
fn pairs() {
    check(&[
        (true, "(a,b)∼(c,d)⇔a+d=b+c ; @gauss((a,b)) + @gauss((c,d)) = @gauss((a+c,b+d))"),
        (false, "(a,b)∼(c,d)⇔a+d=b+c ; @gauss((a,b)) * @gauss((c,d)) = @gauss((ac,bd))"),
        (true, "@forall(a∈ℕ) @forall(b∈ℕ) @forall(c∈ℕ) @forall(d∈ℕ) @forall(p∈ℕ) @forall(q∈ℕ) @forall(r∈ℕ) @forall(s∈ℕ) (a+q=b+p∧c+s=d+r)⇒(a+c)+(q+s)=(b+d)+(p+r)"),
        (false, "@forall(a∈ℕ) @forall(b∈ℕ) @forall(c∈ℕ) @forall(d∈ℕ) @forall(p∈ℕ) @forall(q∈ℕ) @forall(r∈ℕ) @forall(s∈ℕ) (a+q=b+p∧c+s=d+r)⇒ac+qs=bd+pr"),
        (true, "@forall(a∈ℕ) @forall(b∈ℕ) @forall(c∈ℕ) @forall(d∈ℕ) @forall(p∈ℕ) @forall(q∈ℕ) @forall(r∈ℕ) @forall(s∈ℕ) (a+q=b+p∧c+s=d+r)⇒(ac+bd)+(ps+qr)=(ad+bc)+(pr+qs)"),
        (true, "(a,b)∼(c,d)⇔a+d=b+c ; @forall(a∈ℕ) @forall(b∈ℕ) @forall(c∈ℕ) @forall(d∈ℕ) (a,b)∼(c,d)⇒(b,a)∼(d,c)"),
        (false, "(a,b)∼(c,d)⇔a+d=b+c ; @forall(a∈ℕ) @forall(b∈ℕ) @forall(c∈ℕ) @forall(d∈ℕ) (a,b)∼(c,d)⇒(a,b)∼(d,c)"),
        (true, "(a,b)∼(c,d)⇔a+d=b+c ; (1,3)∼(4,6)"),
        (false, "(a,b)∼(c,d)⇔a+d=b+c ; (1,3)∼(4,7)"),
        (true, "(p,q)∼(r,s)⇔ps=qr ; (1,2)∼(2,4)"),
        (false, "(p,q)∼(r,s)⇔ps=qr ; (1,2)∼(2,5)"),
        (true, "(p,q)∼(r,s)⇔ps=qr ; @gauss((1,2)) + @gauss((1,3)) = @gauss((1*3+2*1,2*3))"),
        (false, "(p,q)∼(r,s)⇔ps=qr ; @gauss((1,2)) + @gauss((1,3)) = @gauss((1+1,2+3))"),
    ]);
}

/// 商からの写像: 宣言の行と、周期の式
#[test]
fn functions_on_quotients() {
    check(&[
        (true, "@quotmap(F;ℝ^(2)/ℤ^(2);ℝ;[x,y];sin 2 pi x+ cos 2 pi y)"),
        (false, "@quotmap(F;ℝ^(2)/ℤ^(2);ℝ;[x,y];x)"),
        (true, "@forall(x) @forall(y) @forall(m∈ℤ) @forall(n∈ℤ) sin (2 pi (x+m))+ cos (2 pi (y+n))= sin 2 pi x+ cos 2 pi y"),
        (false, "@forall(x) @forall(y) @forall(m∈ℤ) @forall(n∈ℤ) x+m=x"),
        (true, "@forall(t) @forall(k∈ℤ) e^(2 pi i(t+k))=e^(2 pi it)"),
        (false, "@forall(t) @forall(k∈ℤ) e^(i(t+k))=e^(it)"),
        (true, "@forall(x) @forall(n∈ℤ) abs( sin ( pi (x+n)))= abs( sin pi x)"),
        (false, "@forall(x) @forall(n∈ℤ) sin ( pi (x+n))= sin pi x"),
    ]);
}

/// 像・逆に解く
#[test]
fn others() {
    check(&[
        (true, "⦃x∣@exists(t) x= tanh t⦄=(-1,1)"),
        (false, "⦃x∣@exists(t) x= tanh t⦄=[-1,1]"),
        (true, "@exists(t) ((1)/(2))= tanh t"),
        (false, "@exists(t) 1= tanh t"),
        (true, "@forall(x∈(-1,1)) @exists(t) x= tanh t"),
        (false, "@forall(x,-1,1) @exists(t) x= tanh t"),
    ]);
}

/// 法の違う類（名前・法を変えて）
#[test]
fn different_moduli() {
    check(&[
        (true, "@forall(k∈ℤ) [k]_(12) = [0]_(12) ⇒ [k]_(3) = [0]_(3)"),
        (false, "@forall(k∈ℤ) [k]_(3) = [0]_(3) ⇒ [k]_(12) = [0]_(12)"),
        (true, "@forall(x∈ℤ) @forall(y∈ℤ) ( [x]_(2) = [y]_(2) ∧ [x]_(3) = [y]_(3) )⇒ [x]_(6) = [y]_(6)"),
        (false, "@forall(x∈ℤ) @forall(y∈ℤ) ( [x]_(2) = [y]_(2) ∧ [x]_(4) = [y]_(4) )⇒ [x]_(8) = [y]_(8)"),
        (true, "@forall(p∈ℤ) @forall(q∈ℤ) [p]_(9) ≠ [q]_(9) ⇒ [p]_(18) ≠ [q]_(18)"),
        (false, "@forall(p∈ℤ) @forall(q∈ℤ) [p]_(18) ≠ [q]_(18) ⇒ [p]_(9) ≠ [q]_(9)"),
    ]);
}

/// 実数の差が整数: 前提の式の整数倍の和で書けるか
#[test]
fn whole_differences() {
    check(&[
        (true, "@forall(u) @forall(v) u-v∈ℤ⇒3u-3v∈ℤ"),
        (false, "@forall(u) @forall(v) 3u-3v∈ℤ⇒u-v∈ℤ"),
        (true, "@forall(x) @forall(y) @forall(u) @forall(v) (x-u∈ℤ∧y-v∈ℤ)⇒(2x+y)-(2u+v)∈ℤ"),
        (false, "@forall(x) @forall(y) @forall(u) @forall(v) (x-u∈ℤ∧y-v∈ℤ)⇒((x+y)/(2))-((u+v)/(2))∈ℤ"),
        (true, "@forall(x) @forall(y) (x+y∈ℤ∧x-y∈ℤ)⇒2x∈ℤ"),
        (false, "@forall(x) @forall(y) (x+y∈ℤ∧x-y∈ℤ)⇒x∈ℤ"),
    ]);
}

/// 分母を払う番号・無理数の倍
#[test]
fn denominators() {
    check(&[
        (true, "@exists(m∈ℕ) 10^(m)*((7)/(40))∈ℤ"),
        (false, "@exists(m∈ℕ) 10^(m)*((7)/(30))∈ℤ"),
        (true, "@forall(m∈ℕ) ((5m)/(9))∈ℤ⇔mod((m)-(0),9)=0"),
        (false, "@forall(m∈ℕ) ((6m)/(9))∈ℤ⇔mod((m)-(0),9)=0"),
        (true, "@forall(m∈ℤ) (((m)/(2))∈ℤ∧((m)/(3))∈ℤ)⇔((m)/(6))∈ℤ"),
        (false, "@forall(m∈ℤ) (((m)/(2))∈ℤ∧((m)/(4))∈ℤ)⇔((m)/(8))∈ℤ"),
        (false, "@exists(k∈ℤ) k≠0∧k sqrt(3)∈ℤ"),
        (true, "@exists(k∈ℤ) k≠0∧k sqrt(4)∈ℤ"),
        (false, "@exists(k∈ℕ) k pi +((1)/(2))∈ℤ"),
        (true, "@forall(k∈ℤ) k pi ∈ℤ⇒k=0"),
        (false, "@forall(k∈ℤ) ((k)/(5))∈ℤ⇒k=0"),
        (true, "@forall(q∈ℚ) @exists(m∈ℕ) mq∈ℤ"),
        (true, "@forall(x∈ℚ) @exists(n∈ℤ) n>0∧3nx∈ℤ"),
        (false, "@forall(t) @exists(m∈ℕ) mt∈ℤ"),
    ]);
}

/// 2 つの番号: (m − n)/6 ∈ ℤ なら m² − n² は 12 の倍数
#[test]
fn two_indices() {
    check(&[
        (true, "@forall(m∈ℤ) @forall(n∈ℤ) ((m-n)/(6))∈ℤ⇒((m^(2)-n^(2))/(12))∈ℤ∨((m^(2)-n^(2))/(6))∈ℤ"),
        (true, "@forall(m∈ℤ) @forall(n∈ℤ) ((m-n)/(6))∈ℤ⇒((m^(2)-n^(2))/(12))∈ℤ"),
        (false, "@forall(m∈ℤ) @forall(n∈ℤ) ((m-n)/(6))∈ℤ⇒((m^(2)-n^(2))/(24))∈ℤ"),
        (true, "@forall(m∈ℤ) @forall(n∈ℤ) ((m-n)/(4))∈ℤ⇒((m^(2)-n^(2))/(8))∈ℤ"),
        (false, "@forall(m∈ℤ) @forall(n∈ℤ) ((m-n)/(4))∈ℤ⇒((m^(2)-n^(2))/(16))∈ℤ"),
        (true, "@forall(s∈ℤ) @forall(t∈ℤ) s sqrt(2)+t∈ℤ⇒s=0"),
        (false, "@forall(s∈ℤ) @forall(t∈ℤ) s sqrt(2)+t∈ℤ⇒t=0"),
    ]);
}

/// λ 倍・番号の累乗: 0 倍・3 つの成分・−1 倍
#[test]
fn multiples() {
    check(&[
        (true, "@exists({lambda}∈ℂ) (2i,4)= {lambda} (i,2)"),
        (false, "@exists({lambda}∈ℂ) (2i,4)= {lambda} (1,2)"),
        (false, "@exists({lambda}∈ℂ∖⦃0⦄) (0,0)= {lambda} (1,2)"),
        (true, "@exists({lambda}∈ℂ) (0,0)= {lambda} (1,2)"),
        (true, "@exists(c∈ℂ∖⦃0⦄) (1+i,2)=c(1,1-i)"),
        (false, "@exists(c∈ℂ∖⦃0⦄) (1+i,2)=c(1,1+i)"),
        (true, "@exists(c∈ℂ^(×)) c(1,i,-1)=(i,-1,-i)"),
        (false, "@exists(c∈ℂ^(×)) c(1,i,-1)=(i,-1,i)"),
        (true, "@exists(k∈ℤ) -4=(1+i)^(k)"),
        (false, "@exists(k∈ℤ) 4=(1+i)^(k)"),
        (true, "@exists(n∈ℤ) ((i)/(2))=(2i)^(n)*(-1)"),
        (false, "@exists(n∈ℤ) ((1)/(2))=(2i)^(n)"),
        (true, "@exists(n∈ℤ) -3=i^(n)*3"),
        (false, "@exists(n∈ℤ) 3i=(-1)^(n)*3"),
    ]);
}

/// 切り捨てた残りの個数
#[test]
fn remainder_counts() {
    check(&[
        (true, "abs( ⦃((2n)/(5))- floor(((2n)/(5)))∣n∈ℤ⦄ )=5"),
        (false, "abs( ⦃((2n)/(5))- floor(((2n)/(5)))∣n∈ℤ⦄ )=2"),
        (true, "abs( ⦃((n^(2))/(5))- floor(((n^(2))/(5)))∣n∈ℕ⦄ )=3"),
        (false, "abs( ⦃((n^(2))/(5))- floor(((n^(2))/(5)))∣n∈ℕ⦄ )=5"),
        (false, "abs( ⦃n sqrt(2)- floor(n sqrt(2))∣n∈ℕ⦄ )=5"),
    ]);
}

/// 決めた関係の、反射・対称・足し算
#[test]
fn relations_by_definition() {
    check(&[
        (true, "(a,b)∼(c,d)⇔a+d=b+c ; @forall(a∈ℕ) @forall(b∈ℕ) (a,b)∼(a,b)"),
        (true, "(p,q)∼(r,s)⇔ps=qr ; @forall(p∈ℤ) @forall(r∈ℤ) @forall(q∈ℕ) @forall(s∈ℕ) (p,q)∼(r,s)⇒(r,s)∼(p,q)"),
        (false, "(p,q)∼(r,s)⇔ps=qr ; @forall(p∈ℤ) @forall(r∈ℤ) @forall(q∈ℕ) @forall(s∈ℕ) (p,q)∼(r,s)⇒(p+1,q)∼(r+1,s)"),
        (false, "@forall(p∈ℕ) @forall(q∈ℕ) @forall(r∈ℕ) @forall(s∈ℕ) @forall(a∈ℕ) @forall(b∈ℕ) ps=qr⇒(p+a)(s+b)=(q+b)(r+a)"),
        (true, "@forall(p∈ℕ) @forall(q∈ℕ) @forall(r∈ℕ) @forall(s∈ℕ) @forall(a∈ℕ) @forall(b∈ℕ) ps=qr⇒(pa)(sb)=(qb)(ra)"),
    ]);
}
