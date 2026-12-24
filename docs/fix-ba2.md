あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
文書 32（docs/plan-boolean-algebra.md。ブール代数とその拡張）の **BA2 代数の行・指定値・妥当** を、その章の指示どおりに最後まで作る。
触るのは core/src/algebra.rs と core/src/algebra/・core/fieldnum/src/finite_algebra.rs・core/src/views/algebra.rs・generic.rs の入口と generic/kinds.rs・latex.ts の演算の記号と演算表の読み・サンプルと README・キーボードの入れ口。ほかの分野の担当が並んで作っているので、共有のファイルは文書の 2.8 のとおりに小さく足す。文の判定（core/src/claim・core/src/judge）・所属（belongs.rs）・logic・複素数の集合は変えない。

# 始め方
`git fetch origin && git checkout -b claude/ba2 origin/claude/ba2`（この指示のファイルだけを足した枝。最後に docs/fix-ba2.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従ってください。次に docs/plan-boolean-algebra.md の 0〜3 章・BA2 の章・「組 1 の前の下準備」の記録、触る所のコードと、その頭の説明を読む。

# 基準の版について
基準は、6 人分の仕事を合わせて全体テストが通った版です。`git log` の頭で、BA3・BA4 が入っているかを確かめる（入っていなければ、その部品には触れない）。始めから落ちているテストは直さず、名前だけ報告に書く。

# 進め方
1. 下の例は、今の版で決められない・読めないと分かったものと、同じ形の自分の例です。まず自分で再現し、原因を確かめてから作る。文字列を 1 つずつ見分けて答えを返す直し方はしない。**集合・文の形を一般に計算する**形にする。
2. 1 件ごとに、テストを先に書く（正しい答えは手計算）。名前・数・向き・開閉・空の場合を変えた例を 15 以上足す。真の例と同じ数だけ、少し変えて偽になる例を入れる。
3. 途中までの調べで「真」「偽」と言わない。決められないときは「決められません」と、何が足りないかを利用者に分かる言葉で書く（「Σ・Π の添字 n の範囲を…」のような的外れの文を出さない）。
4. 単独の行・$A=\dots$ と名前を付けてから使う行・画面から届く文（`latex.ts` の `latexToSetText`）・保存した行の文の、どれでも同じ答えになること。
5. 1 件終わるごとにコミットし、3 件ごとに一度 push する。

# 気を付けること

- 指示は BA2 の章に全部ある。下の「下調べ」は、作る前の版で試した結果。行の番号はずれているので、名前で探す
- **短い名前と、教科書の定義をそのまま書いたものが、同じ答えになる**こと（文書の 2.5 の表）。定義だけの行の組を、必ず対にしてテストに入れる
- 0 と 1 でない値を取る関数を、黙ってブール関数と読まない
- 論理回路は表のままでよい（回路の図は作らない）
- 図は、開いてすぐ何の図か分かり、スライダーや ▶ で動かせるものに。文字や線の重なりが無いか、Chrome で絵を撮って自分で見る
- core/tests/data/boolean.tsv の BA2 の組が通るようになったら「通る」に直す

# 下調べ
## 0. 先に知ること

1. **教科書の定義の側は、もうほとんど動く**。`boolean.tsv` の BA2・BA5・BA6・BA7 の定義の側で、動かないと分かったのは 73 番（下の 3）と、定義の側にも $\land_K$ を使う 44 番だけ（同じ形か同じ式で試した。64・65・81 番の定義の行そのものは流していない。絵の 76 番は形の比べまではしていない）。足りないのは「短い側」= 読みと、代数という「もの」。
2. **文の書き直しだけで、数の代数は全部通る**（組み立てずに確かめた）。隠れた定義 `{Kǀand}(x,y)=gcd(x,y)` を足し、行を `{Kǀand}(6,10)` にすると:
   - 値 2 ✓、30 の約数の $x\lor\lnot x=30$ は「8 組の全部で確かめた」✓、$[0,1]$ の分配は judge で真 ✓、$x\lor\lnot x\in\{1\}$ は偽・反例 1/2 ✓、$z=x\land_Ly$ は曲面として読める ✓
   - `{Kǀand}(x,y)=x∧y`（2 値）も、集合の `{Kǀand}(A,B)=A∩B` も ✓。含意 `{Kǀimp}(x,y)=max ⦃z∣(z∈D)∧({Kǀand}(x,z)∣y)⦄` で $6\Rightarrow2=4$ ✓
   - だから BA2 の芯は「`generic` の前に 1 段、文を書き直す」でよい。新しい計算の道が要るのは、札・演算表・部分集合を元にする代数だけ
3. **見つけた前からの誤り**
   - **止まる（panic）**: `{count} (⦃X∣(X∈{cal_P} (⦃1,2,3⦄))∧(abs(X)=2)⦄)`（$\#\{X\in\mathcal P(\{1,2,3\})\mid|X|=2\}$、正しい答え 3）。`core/src/value_logic/rewrite.rs:209` で範囲外。
     原因: 字句に分ける所（`parser.rs:1069`）が `set_of_sets::counted` で文を `@setcount(…)` に替えてから分けるので、字句の位置が元の文より長くなる。`rewrite.rs` は元の文を切る。
     直し方の案: `rewrite.rs` の `line`（76）・`head_kind`（138）の頭で、`tokenize` の前に同じ `counted` を通した文を使う。**イデアルの数え上げの定義がこの形なので、BA2 の前に直す**
   - $h(S)=S\cap\{1,2\}$ と $\forall A,B\in\mathcal P(E)\,(h(A\cup B)=h(A)\cup h(B))$ は「集合 𝒫 は定義されていません」。展開した形を直に書けば真 ✓（73 番の短い側）
   - $h(\varnothing)=\varnothing$（74 番の短い側）は「ここに値が必要です」。`h(N)=N`（N は空集合の名前）なら偽で正しい。`generic.rs` の `rewritten` が付ける `1*` のせいと見る（推測）
   - 等式の中に波括弧を直に書く $\forall A\in\mathcal P(\{1,2,3\})\,(A\cup(\{1,2,3\}\setminus A)=\{1,2,3\})$ は「波括弧は集合です」。`U=(⦃1,2,3⦄)` と名前にすれば真 ✓。73 番の定義の側も同じ理由。**書き直しでは、台・0・1 を必ず名前にして入れる**
   - 関係の商 `D/R`（有限）は誤り。類 `[6]_R` は読めるが、有限なのに「ℝ の閉集合・長さ 0」と出る

## 1. 画面の変換で今どう届くか（`web/src/lib/latex.ts`）

| 書き方 | 今 | 直す所 |
|---|---|---|
| `x\land_K y`・`\lnot_K`・`\le_K`・`\Rightarrow_K`・`\Rightarrow_T`・`\circ_{\max,\min}` | 誤り「添字は文字の後ろに」 | 2208 の前で、直前の出力が演算の記号なら `∧_(K)` の形で出す |
| `\models`・`\models_K` | 誤り（3351） | `⊨`・`⊨_(K)` |
| `[\![φ]\!]_K` | `@class([x∨¬x],K)`（1653） | 画面は直さなくてよい。エンジンで K が代数なら値と読む |
| `\llbracket φ\rrbracket_K` | 誤り | 上と同じ `@class([…],K)` に |
| `\sqcap`・`\sqcup` | 誤り | `⊓`・`⊔` |
| `x\star y` | `x*y`（119 行の表で**記号が消える**） | `⋆` のまま出し、定義の行が無ければエンジンが積にする |
| `;\{1\}` | **`; @fracpart(1)`**（小数部分。3701〜3736） | 組の `;` の後は 1 元の集合に。エンジン側でも、代数の行の `@fracpart(e)` は `⦃e⦄` と読む |
| `{}^c`（演算として） | `()^(c)` | そのまま受ける |
| `S=T^*` | `S=T^(∗)` | そのまま受ける |
| `array`・`\hline` | 誤り（3281・3351） | `array` の `c|cc` を見出しつきの表に |
| $K=(D,\gcd,\operatorname{lcm},x\mapsto\frac{30}x,1,30)$ | `K=(D, gcd , lcm ,x↦((30)/(x)),1,30)` | 届いている。直さない |

`latex.ts` を触れるのは BA2 だけなので、**BA5〜BA7 の読み（$\Rightarrow_K$・$\Rightarrow_T$・$\circ_{\max,\min}$・$K/I$）も BA2 が全部入れる**。行ごとに覚える（`setTextCache`、8432）ので、ほかの行を見て変えることはできない。種類で決まる読みは、必ずエンジン側で。
記号 `⊨ ⊓ ⊔ ⋆` は `parser.rs:1249〜1258` の `Tok::Sym` に足す（今は 1305 で「使えない文字」）。

## 2. BA2 が渡す約束（案）

### 2.1 計算の芯 `core/fieldnum/src/finite_algebra.rs`（番号だけ。式を知らない）

```rust
pub struct Finite {
    pub n: usize,
    pub meet: Vec<u32>, pub join: Vec<u32>,        // a*n+b
    pub not: Option<Vec<u32>>, pub imp: Option<Vec<u32>>,
    pub zero: Option<u32>, pub one: Option<u32>,
    pub designated: Vec<bool>,
}
impl Finite {
    pub fn meet(&self, a: u32, b: u32) -> u32;  pub fn join(..);  pub fn le(&self, a: u32, b: u32) -> bool; // meet(a,b)==a
}
pub enum Node { Var(usize), Const(u32), Not(Box<Node>), Bin(Op, Box<Node>, Box<Node>) }
pub enum Goal { Same(Node, Node), Designated(Node) }
/// 前提が全部 E に入る割り当てで結論が成り立つか。`from` から続け、`more()` が偽なら途中で返す
pub fn check(a: &Finite, vars: usize, given: &[Node], goal: &Goal, from: u64, more: &mut dyn FnMut() -> bool) -> Found;
pub enum Found { All(u64), Counter(Vec<u32>), Partial(u64) }
```

### 2.2 `core/src/algebra.rs`

```rust
pub enum Elem { Num(Rat), Tag(String), Set(Vec<u32>), Tuple(Vec<Rat>) }   // Set は原子の番号
pub struct Algebra { pub name: String, pub elems: Vec<Elem>, pub finite: Option<Finite>, pub rule: Option<Rules>, pub line: String }
pub struct Rules { pub carrier: String, pub meet: String, pub join: String, pub not: Option<String>, pub imp: Option<String>,
                   pub zero: String, pub one: String, pub designated: String }  // 隠れた定義・集合の名前
pub(crate) fn find(name: &str) -> Option<Rc<Algebra>>;          // Claim::data から
pub(crate) fn from_order(name: &str, elems: Vec<Elem>, le: &dyn Fn(usize, usize) -> bool) -> Result<Algebra, Missing>; // BA5・BA10
pub(crate) fn from_tables(name: &str, elems: Vec<Elem>, f: Finite) -> Algebra;   // BA6 の商・直積・部分代数
impl Algebra { pub fn text(&self, a: u32) -> String; pub fn latex(&self, a: u32) -> String; pub fn index(&self, e: &Elem) -> Option<u32>; }
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String>;
pub(crate) enum Verdict { Checked(u64), Counter(Vec<(String, String)>), Judge(judge::Answer), Tried(u64) }
pub(crate) fn models(a: &Algebra, given: &[&str], goal: &str, params: &Params) -> Result<Verdict, String>;
pub(crate) const LAWS: &[Law];   // Law { name: "分配", text: "x∧(y∨z)=(x∧y)∨(x∧z)" }  ← models と同じ道を通す
```

数の有限の代数は `finite` と `rule` の**両方**を持つ（式の中では rule、法則・図では表）。札・部分集合・演算表は `finite` だけ、$[0,1]$ は `rule` だけ。

### 2.3 差し込み口（BA2 が空の関数で作り、後の 3 人が自分のファイルの中だけを埋める）

| 口 | 呼ぶ所 | 埋める人 |
|---|---|---|
| `order::picture(&Row,&Algebra)->Result<Option<Scene>,String>` | `views/algebra.rs` の `shape`。⚙ の `draw=table`/`hasse` | BA5 |
| `order::implication(&Finite)->Vec<Option<u32>>` | `⇒_K` で `imp` が無いとき（BA2 は D4 の「2 つが一致すればその値」だけ） | BA5 |
| `set_algebra::derived(text)->Option<Algebra>`（$K/I$・$K\times L$） | `algebra::open` が右辺を読むとき | BA6 |
| `fuzzy::rewrite(line,&World)->Option<String>`（$\Rightarrow_T$・$T^*$・$\circ_{\max,\min}$） | `algebra::open` の終わり | BA7 |

### 2.4 文書 31・29 の土台の使い方

- **入口は `generic::open`（`core/src/generic.rs:183`）の頭**。描く道（`lib.rs:1951`）・厳密値（`lib.rs:2070`）・テスト（`tests/common/sets.rs:148`）がどれも `install`（298）を通るので、1 か所で済む。
  代数の行が無く、`⊨ ⊓ ⊔ ⋆` も `_(` つきの演算も無ければ、文字を見ただけで返す
- 隠れた名前は `generic::MARK`（`ǀ`）を使う。`hidden`・`shown`・`origins`（141〜160）が「K を使った」に直してくれる見込み（未確認。K を直したとき、使う行が計算し直されるかをテストに）
- $K\models\varphi$ は `@forall(x∈{Kǀset}) … [φ]∈{KǀE}` に書き直す。$\varphi,\psi\models_K\chi$ は `(φ∈E∧ψ∈E)⇒χ∈E`。有限は `value_logic/finite.rs:530` `statement`、$[0,1]$ は `judge.rs:45` `statement_row` がそのまま答える
- 引数の種類の表（`generic/kinds.rs:61` `KINDS`）に「代数」を 1 行。$\mathrm{Bool}(K):\Leftrightarrow\forall x\in K\,(x\lor_K\lnot_Kx=1_K)$ のような文の定義（`generic/statements.rs`）に渡せる。**これが LF6 と共有する部分**。LF6 はまだ誰も始めていないので、BA2 が先に作る。読み手は「台＋名前の並び」まで一般にし、$G=(\{0,\dots,5\},+)$ は「演算 1 つの構造」として同じ所で受ける（今は「波括弧は集合です」）
- 演算の強さは `value_logic/rewrite.rs:205` の `LEVELS` を `pub(crate)` にして使う。新しい順を作らない

## 3. BA2

**触る所**: `core/src/algebra.rs`＋`algebra/{read,eval,laws}.rs`（新）、`fieldnum/src/finite_algebra.rs`（今は空の形）、`views/algebra.rs`（`shape`・`claim`。表の行は `views/mod.rs:147`・`205` にある）、`generic.rs:183`、`generic/kinds.rs:61`、`parser.rs:1249〜1258`、`latex.ts`（1 章の表）、`viewNames.ts:435` `viewDefinitionName`（`K=(` の行の名前。返さないと、使う行が計算し直されない）と `372` の `READY_FEATURES`、`AlgebraSettings.svelte`、`samples/views/algebra.ts`、`tests/bool_algebra.rs`（新）。

**対**: 33〜46 番の定義の側は、試した式で全部答えが合う ✓（33〜41・45・46 は表の式、42〜44 は隠れた定義に直した式で。44 番の定義の行は、画面の変換でまだ止まる）。

**テスト（答え）**

| # | 行 | 答え |
|---|---|---|
| 1 | 2 値で $B\models x\lor\lnot x$ | 真・2 組 ✓ |
| 2 | 3 値 $E=\{1\}$、同じ式 | 偽・$x=\frac12$ ✓ |
| 3 | 3 値 $E=\{\frac12,1\}$ | 真・3 個 ✓ |
| 4 | $x\land\lnot x\models_Ky$、$E=\{1\}$ | 真（前提が一度も満たされない）✓ |
| 5 | 同じ、$E=\{\frac12,1\}$ | 偽・$(\frac12,0)$ ✓ |
| 6 | $x,\ \lnot x\lor y\models_Ky$、$E=\{\frac12,1\}$ | 偽・$(\frac12,0)$ だけ ✓（$E=\{1\}$ なら真 ✓） |
| 7 | 30 の約数 $x\lor\lnot x=1$ | 真・8 組 ✓。**1 は束の 1（= 30）** |
| 8 | 36 の約数、同じ | 偽・$x=2$ ✓ |
| 9 | $[0,1]$、$x\lor\lnot x=1$ | 偽・$\frac12$ ✓ |
| 10 | $[0,1]$、分配 | 真 ✓ |
| 11 | $6\land_K10$、$2\le_K6$、$6\le_K10$ | 2 ✓、真 ✓、偽 ✓ |
| 12 | 4 値 $x\lor\lnot x$ | 偽・$(0,0)$ だけ ✓ |
| 13 | 4 値 $x\land\lnot x\models y$ | 偽・$x=(1,1)$、$y=(0,0)$ ✓ か $(0,1)$ |
| 14 | $\mathcal P(\{1,2,3\})$ の補元・分配 | 真 ✓（分配は 512 組） |
| 15 | 台 $\{1,2,3,4\}$ と $\operatorname{lcm}$ | 止める:「$2\lor3=6$ が台に入りません」 |
| 16 | $x\star y=\max(0,x+y-1)$、$0.6\star0.6$ | $0.2$（今は 0.36）。定義の行が無いシートでは積のまま |
| 17 | 3 値の表に $a\Rightarrow b=\min(1,1-a+b)$ を足して $x\Rightarrow x$ | 真（$\lnot x\lor x$ は偽のまま） |
| 18 | スライダー K がある・$E$ が台の外・札の重複・表の欠け | スライダーが勝つ／どの升かを言う誤り |

**落とし穴**
- $K\models s=t$ の `1`・`0` は**束の 1・0**。30 の約数では 0 が数の 1、1 が数の 30。$6\land_K10=6$ のように添字つきなら数のまま。「⊨ と $[\![\ ]\!]_K$ の中だけ、0・1 は代数の元」と決め、種類の文に書く
- 書き直した行の全体が `{Kǀand}(x,y)=1` だと、**定義の行と読まれて「Kǀand の定義」と出る** ✓。`generic.rs` の `rewritten` と同じく頭に `1*` を付ける（`1*{Kǀand}(2,6)=2` は真と答えた ✓）
- 帰結 $\varphi\models_K\psi$ を、含意 $\varphi\Rightarrow\psi$ の妥当と取り違えない（$K$ の含意の表しだいで違う）
- 部分集合の 3 変数の文は、今の道で **3.3 秒**（$8^3$ 組）。法則は必ず表で
- `Elem` の数は `Rat`。スライダーの元 $\{0,u,1\}$ は今も読める ✓ が、値が変わるたびに表を作り直す。$u$ がスライダーでないときは札（今は「変数 'u' はここでは使えません」）
- $n^k$ は `checked_pow` で。途中なら「途中まで」

push するのは claude/ba2 だけ。記録は docs/plan-boolean-algebra.md の「#### BA2」の節に書き、進み具合の表の自分の行だけを直す。 README の該当する節も、読めるようになった所を直す。core の全体のテスト・`npm run check`・`npm test` を最後に流し、結果を見るまで返事を終えず、最後に、直した前と後の表・テストの数・残したものと理由・流していないものを短く報告してください。
