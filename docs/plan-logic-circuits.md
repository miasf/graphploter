# 計画: 論理回路とブール代数

文書 9（`docs/plan-roadmap.md`）。文書 8（`docs/plan-exact-areas.md`）の DM3（論理式の簡約と真理値表。実装済み）の続きとして、
**情報工学の論理回路**（組合せ回路と同期式の順序回路）の計算と図を、1 ステップずつ（1 ステップ = 1 PR）の指示書にする。
ステップの名前は 2 文字: **BL**（ブール代数と組合せ回路）・**SQ**（順序回路）。
各ステップの「担当」は `docs/agent-tiers.md` の段階。各ステップの「実装の土台」は、関数の形・データの形・処理の流れの下書き。
**土台は出発点で、命令ではない**。コードを読んで合わない所があれば直してよく、そのときは 0 章の表に「計画との違い」を書く。

**この文書の芯**:

- 対象は**論理回路の講義と演習**（積和形・和積形・最小項の記法・カルノー図・ドントケア・NAND と NOR だけの回路・ハザード・ブール微分・
  リード・マラー展開・ポストの完全性・状態遷移表・状態の最小化・フリップフロップの入力方程式）。文書 8 の範囲（学校と工学の数学）を、情報工学へ広げる
- どの答えも**真理値表で全部の行を確かめてから**出す（ドントケアの行は除く）。変数は 8 個まで（DM3 と同じ）なので、確かめは常に全部の行でできる
- 計算は真理値表（DM3 の `minterms`）から始める。式の形を規則で書き換える道は作らない（真理値表から作れば、どの形も正しさが自動で決まる）
- 画面は、文書 7 の EX5 の道（`exact_eval` → 厳密値の Worker → `ExactValue.svelte`）に乗る。**⚙ のビット（`flags`）は使わない**

## 0. 進み具合（実装の記録）

| ステップ | 状態 | メモ（計画との違い） |
|---|---|---|
| BL0 | 済み（2026-12-01） | 分野「論理」（`core/tests/exact_cases/logic.tsv`）を作り、DM3 の 16 問を `discrete.tsv` から移して、教科書の型 39 問を足した（**55 問中 55 問が正しい形**、間違い 0）。`cases.py` の `logic_case` は同値を全部の組で、最小なことを SymPy の `simplify_logic` と「項の数・文字の数」で比べて確かめる。答えの LaTeX は `logic_latex`（`boolean.rs` の `texts` と同じ決まり）で作る。最小項の和の入力は `minterm_input`（先頭の変数がいちばん上の桁）。`exact.rs` は分野「論理」の行を、答えのエンジンの文字列の真理値表が問題と同じかで判定する（`same_truth_table`）。計画との違い: (1) 回路の記法・ドントケアの行は BL1 の後に足す（今は書けない）。(2) 最小の形が 2 つ以上ある問題は、自動で答えを作らず手で書く（`logic_auto` は最小の形が 1 つだけの問題に使う） |
| BL1 | 済み（2026-12-01） | `core/src/exact/bool_notation.rs`（`unwrap`・`parse_line`・`sop_texts`・`report`・`kind_label`）、`boolean.rs` に `minimize_with_dc`（主項は on ∪ dc から、覆うのは on だけ）と `Truth` の `circuit`・`dc`、`parser.rs`（`tokenize`・`Tok`・`Token` を `pub(crate)` に、`@boolean`・`@minterms`・`@maxterms`・`@dontcare` の登録、論理式の ⊙ を XNOR に）、`equation.rs`（`@boolean` の行は図形なし）、画面は `latex.ts` の `booleanLatex`（$\sum m$・$\prod M$・$d$ を命令に）と `\odot`、⚙ の「ブール代数として読む」（`PlotItem.boolean`・保存）、真理値表の 0・1 と番号の列と ×。完了の条件の 5 つの例は全部出る（`core/tests/exact_boolean.rs`）。ドントケア付きの乱数の 4 変数の関数 300 個で、ドントケアでない組が元と同じで、項の数がドントケアの割り当て全部の最小と同じ。例題の表の論理に回路の記法の 18 問を足し、**論理は 73 問中 73 問**（判定は、ドントケアでない組の真理値表）。画面で確かめた: 7 セグメントの a → $F = A+C+BD+\overline{B}\,\overline{D}$ と 0・1 の真理値表。計画との違い: (1) `logic::from_circuit`（数の式の木を置き換える）の代わりに、**エンジンの字句から直接読む小さな構文解析**（`bool_notation.rs`）にした。数の式の解析は ⊕・⊙・後置の `'` を論理として読めず、`@minterms` も数の式にならないため。(2) **項の並びを「文字の少ない順 → 変数の順」に変えた**（DM3 の論理記号の行も。$A+C+BD+\overline{B}\,\overline{D}$ のように教科書の順になる）。`cases.py` の `logic_latex` も同じ。(3) 左辺 `F(A,B,C) =` のある行は右下を「$F = …$」で出す（前に「=」を付けない）。(4) 「行に追加」はまだ出さない（BL2 の形の一覧で、⚙ 付きの行として足す）。(5) 描く道の説明は「論理式（変数 A, B, C）」 |
| BL2 | 済み（2026-12-01） | `core/src/exact/bool_forms.rs`（`Ex`・`render`・`forms`。主加法・主乗法・最小積和・最小和積・NAND 2 段・NOR 2 段・双対）、`logic_json.rs`（`encode`。serde なし）、`Report::logic`・`ExactResult::logic`（`truth` の代わり）、`web/src/lib/LogicPanel.svelte`（タブ「標準形」「真理値表」・記法の切り替え・形ごとの「行に追加」）、`ExactValue.svelte`（「詳しく（標準形・真理値表）」）、`App.svelte` の `addExactRow`（回路の記法なら ⚙ 付きの行）。完了の条件: `\sum m(0,1,2,5,8,9,10)` の最小積和形・最小和積形 $(\overline{A}+\overline{B})(\overline{B}+D)(\overline{C}+\overline{D})$、`A+B` の主加法標準形 $\overline{A}B+A\overline{B}+AB$・主乗法標準形 $A+B$（`forms_completion`）。変数 4 個の乱数の関数 300 個とドントケア付き 300 個で、全部の形のエンジンの文字列を両方の記法で読み直して真理値表が同じ（`forms_round_trip_random`）。画面で確かめた。計画との違い: (1) 形は `BoolFn` の型を作らず、`(vars, on, dc)` を渡す。(2) 最小和積形は ¬F（偽の組）の最小積和形をド・モルガンで節にする。項の数の比較は SymPy ではなく、¬F の最小積和形の項の数そのもの（同じ数え方）。(3) 主加法標準形はドントケアを 0、主乗法標準形は 1 にした形（教科書の $\sum m + \sum d$ の約束）。項が 64 を超える標準形は番号の記法だけ（式は空）。(4) 双対は $F^d(x) = \overline{F(\overline{x})}$ の真理値表から最小積和形を作る。(5) 「行に追加」は形ごと（右下の答えには出さない）。`ExactResult::truth` は消した |
| BL4 | 済み（2026-12-01） | `web/src/lib/kmap.ts`（`kmapLayout`・`cellMinterm`・`groupRects`。数だけ）と `kmap.test.ts`（`npm test`）、`KarnaughMap.svelte`（SVG）、`LogicPanel.svelte` のタブ「カルノー図」、`logic_json.rs` に `groups`（最小積和形の項）・`zeros`（¬F の最小積和形の項）。完了の条件: `\sum m(0,1,2,5,8,9,10)` で囲みが 3 つ（$\overline{B}\,\overline{C}$ は上下の端をまたぐ 2 つの四角、$\overline{B}\,\overline{D}$ は四隅の 4 つ）。2〜6 変数の全部の項（$3^n$ 個）で、四角のマスの集合が項の覆う最小項と同じ。明るい・暗いの両方と 5 変数の 2 枚並びをスクリーンショットで確かめた。計画との違い: (1) マスの左上に最小項の番号を小さく書いた（教科書の図の約束）。(2) 囲みの線は項ごとに少しずつ内側にずらし、重なっても見分けられるようにした。(3) 論理記号の行（T の行が先の表）も同じ図を出す（表の行を最小項の番号に直す）。(4) 利用者の要望で、前の変数を横（列）、後ろの変数を縦（行）にした（4 変数は横 AB・縦 CD、3 変数は横 AB・縦 C。最初は逆だった） |
| BL3 | 済み（2026-12-01） | `core/src/exact/bool_props.rs`（`anf`・`anf_texts`・`derivative`・`shannon`・`properties`・`derivatives_and_expansions`）、`bool_notation.rs` に `BExpr::Diff`（`@diff(A) (…)`）、`bool_forms.rs` の形にリード・マラー展開、`logic_json.rs` に `props`・`derivs`・`shannon`、`LogicPanel.svelte` のタブ「性質・微分」。完了の条件: $\frac{\partial}{\partial A}(AB+C) = B\overline{C}$、2 回で $\overline{C}$、$A+B = A\oplus B\oplus AB$、多数決は自己双対で単調で線形でない、NAND はシェファー関数・AND は 0 を保つ、3 変数の XOR の真の組は 4（`bl3_completion`）。変数 4 個の乱数の関数 300 個で、展開・微分・シャノン展開・5 性質が定義どおりの計算と同じ（`bl3_random`）。2 変数の 16 個の関数のうちシェファー関数は NAND と NOR だけ（`sheffer_two_variables`）。計画との違い: (1) **定義した関数の微分 `\frac{\partial F}{\partial A}`（D7）はまだ**。⚙ の行は今は定義の行にならないので、ほかの行の F を引けない。BL5 の名前の組（多出力）と同じ仕組み（⚙ の行の定義）で足す。それまでは誤り「定義した関数のブール微分はまだ使えません」で、式を括弧に入れた形 `\frac{\partial}{\partial A}(…)` だけ。(2) 「式に使った記号の組が完全か」の代わりに、関数そのものがシェファー関数か（5 性質のどれも持たないか）を出す。(3) 判定の「同値」「帰結」は、`F ⇔ G`・`F ⇒ G` の行の「恒真」で見る（別の欄は作らない）。(4) 性質とリード・マラー展開は、ドントケアを 0 にした関数で考える |
| BL5 | 一部済み（2026-12-01） | `core/src/exact/bool_props.rs` に `static_hazards`・`hazard_free`、`logic_json.rs` に `hazards1`・`hazards0`・`hazardFree`、`web/src/lib/circuit.ts`（`twoLevel`・`gateCounts`・`verilogAssign`）と `circuit.test.ts`、`CircuitDiagram.svelte`（MIL 記号の SVG）、`LogicPanel.svelte` のタブ「回路」（種類の選択・ゲートの数・Verilog のコピー・ハザード）。完了の条件: $AB + \overline{A}C$ の静的 1 ハザードが 1 つ（011 と 111）、ハザードの無い形 $AB+\overline{A}C+BC$。乱数の 4 変数の関数 300 個で、ハザードの無い形が元と同じでハザードが無い。`\sum m(0,1,2,5,8,9,10)` の AND–OR はゲート 4 つ（AND 3・OR 1）と NOT 4 つ。`assign` 文を JS で評価して真理値表と同じ（`npm test`）。明るい・暗いの画面で確かめた。計画との違い: (1) **ネットリストは画面の側（`circuit.ts`）で作る**（計画は `core/src/exact/circuit.rs`）。エンジンは最小積和形・¬F の最小積和形の項を JSON で渡すだけなので、WASM が大きくならず、`npm test` で確かめられる。(2) **まだのもの: 多出力（D10 の `(S, C)` の行）と、BL3 の定義した関数の微分**。どちらも ⚙ の行を定義の行にする仕組み（ほかの行から `F` を引く）が要るので、次のステップ（SQ0 の前に BL6 として）にする。(3) 否定の入力は、変数ごとに NOT ゲートを 1 つ（入力の線の上）。肯定と否定の両方を使う変数は線を 2 本並べる |
| BL6 の一部（会話で追加） | 済み（2026-12-01） | **入力の制約と連立のブール方程式**（利用者の要望。教科書の「$x+\overline{y}=1$ を満たさない入力の組合せは生じない」の型）。`bool_notation.rs` の `parse_line` を、括弧の外のカンマで分けて読むようにした（`split_top`・`parse_condition`・`header`）。左辺が関数の名前の行（`f(x,y,z,w) = 式, 条件, …`）は、条件（`式 = 式`、`=` が無ければ `= 1`）を満たさない組をドントケアにする。左辺が名前でない等式の行（`A+B=1, A\overline{B}=0`）は連立で、全部の方程式を満たす組を右下に（8 組まで。多ければ解の条件と組の数）。`F = 1` のように右辺が定数だけの行は方程式。テスト `constraints_make_dont_cares`・`boolean_systems`、例題の表に 3 問（論理は 76 問中 76 問）。画面で教科書の問題のカルノー図（$\overline{x}y$ の行が ×）を確かめた。**まだのもの**（BL6 の残り）: ⚙ の行の定義・定義した関数の微分・多出力 |
| BL6 | 済み（2026-12-01） | `bool_notation.rs` に `set_defs`（定義の行の一覧から ⚙ の定義を覚える。`take_definitions`・`exact_eval` から呼ぶ）・`BExpr::Defined`・`resolve`（名前を定義した関数に。深さ 8 で循環を止める）・`multi_outputs`・`multi_report`、`equation.rs`（左辺のある ⚙ の行は `mark_def_line`）、`expand.rs`（`Defs::parse` は `@boolean` の行を飛ばす。`note_used` を `pub(crate)` にして、⚙ の定義を使った行を定義が変わったら計算し直す）、画面は `App.svelte`（`currentDefinitions` で ⚙ の行を `@boolean(…)` の形で渡す・⚙ の定義の行も右下を出す）、`ExpressionItem.svelte`（⚙ の行の組は成分の欄に分けない）、`circuit.ts`（`Diagram`・`toDiagram`・`multiDiagram`・`sharedRows`）、`CircuitDiagram.svelte`（出力がいくつでも）、`MultiOutputPanel.svelte`。完了の条件: `F(A,B,C)=AB+C` と `\frac{\partial F}{\partial A}` で $B\overline{C}$、定義を消すと誤り、全加算器と `(S, K)` の回路図（AND 7・OR 2）、共有する積項の印（`circuit.test.ts`）。画面で 4 行（定義 2 つ・多出力・微分）を確かめた。計画との違い: (1) 多出力の右下は出力ごとの最小積和形（計画は「何も出さない」）。(2) 多出力の回路図は AND–OR だけ。(3) 定義の中のドントケアは、ほかの行から使うときは 0 |
| SQ0・SQ1 | 済み（2026-12-01） | `core/src/exact/sequential.rs`（`parse_fsm`・`reachable`・`minimize`（分割法）・`report`・`FlipFlop`（励起表と特性）・`assignment`・`design`・`designs_json`）、`parser.rs`・`latex.ts` に `fsm`、`equation.rs`（`@fsm` の行は図形なし。説明「順序回路（ミーリ・状態 7、入力 2 通り）」）、画面は `FsmPanel.svelte`（状態遷移表・状態図・設計のタブ）・`StateDiagram.svelte`・`ExactValue.svelte`。テスト `core/tests/exact_sequential.rs`: 「11」を見つける機械に同値な状態と到達できない状態を足した 7 状態の表が 2 状態になり、組どうしは長さ 8 までの列で区別できる。乱数の機械 200 個で最小化した機械が元と同じ出力・これ以上小さくならない。ムーアの機械。2 ビットの上り計数器の D・T・JK の入力方程式（完了の条件のとおり）と、4 種類のフリップフロップで 16 クロック動かした状態の列。乱数の機械 100 個 × 割り当て 2 × フリップフロップ 4 で、作った回路が表と同じ。画面で確かめた。計画との違い: (1) 完了の条件の「7 状態 → 4 状態」の例は、作った例が 2 状態になった（S1 と S2 も同値。テストで区別できないことを確かめた）ので、その例で確かめた。(2) **入力の無い機械（計数器）**を足した（見出し無しの 2 列）。出力の無い機械は状態をまとめない（まとめると 1 状態になってしまう）。(3) 行列の空のセルは `latex.ts` で 0 になるので、見出しの行は「/ を含まず、2 列目から 0・1 の並びか z」で見分ける（1 列目は何を書いてもよい）。(4) 設計は 2 進・グレイ符号の 2 つの割り当てだけ（手で書いた割り当ては後で）。回路図（フリップフロップの箱）はまだで、入力方程式・出力方程式まで。(5) 最小化の照らし合わせは長さ 6 までの全部の入力の列（2 万列まで） |

## 1. 調べた結果（2026-12-01）

### 1.1 今ある部品

| 部品 | 場所 | この計画での使い道 |
|---|---|---|
| 論理式の構文木 | `parser.rs` の `Formula`（`True`・`False`・`Not`・`And`・`Or`・`Xor`・`Iff`・`Implies`・`Nand`・`Nor`・`Set(SetE::Named)`）。字句は ∧ ∨ ¬ ⇒ ⇐ ⇔ ⊕ ⊼ ⊽ ⊤ ⊥ | 回路の記法（BL1）も、読んだら同じ `Formula` にする |
| 命題論理の式か | `logic.rs` の `propositional`（原子が全部、集合として定義していない名前か ⊤・⊥）・`truth_value` | 回路の記法の行も、変換した後はこの判定と値の計算を通す |
| 真理値表と最小の選言標準形 | `exact/boolean.rs`（DM3）: `minterms`・`prime_implicants`（Quine–McCluskey）・`minimize_minterms`（必須の主項・支配・独立な組の下限の分枝限定法。変数 8 個の乱数の関数で最大 31 ms）・`Truth`・`texts` | 全部のステップの土台。ドントケアを足すのは BL2 |
| 画面の真理値表 | `ExactValue.svelte`（「真理値表を開く」。T の行が先）・`exactClient.ts` の `parseTruth`・`ExactResult::truth` | BL2 で「詳しく」の欄（表・標準形・性質・図）に広げる |
| 行の ⚙ の設定 | `ExpressionItem.svelte`（行ごとの設定）・`types.ts` の `PlotItem`・`persist.ts`（保存と共有リンク） | D1 の「ブール代数として読む」 |
| 表の画面の前例 | `SequenceTable.svelte`（数列の表） | 真理値表・状態遷移表の見た目をそろえる |
| 命令の登録 | `parser.rs` の `op_kind`（`factor`・`expand` など）と `latex.ts` の `\operatorname{…}` | SQ0 の `\operatorname{fsm}` |

### 1.2 今の動き（2026-12-01 に確かめた）

| 入力（LaTeX） | `latex.ts` が作るエンジンの文字列 | 計算エンジン |
|---|---|---|
| `A+B` | `A+B` | 足し算（A・B はスライダーの候補） |
| `AB+\overline{A}C` | `AB+ conj(A) C` | `\overline` は**複素共役**（計画 M13）。積・和は数 |
| `A\cdot B` | `A*B` | 積 |
| `A'+B` | `A'+B` | `'` は微分の記号 |
| `A\oplus B` | `A⊕B` | 命題論理の式（DM3。$\left(A\land\lnot B\right)\lor\left(\lnot A\land B\right)$） |
| `A\odot B` | エラー「\odot はまだ使えません」 | — |
| `F(A,B,C)=\sum m(1,3,5)` | エラー「Σ の下に n=1 の形で書いてください」 | — |

構文木は、`AB+ conj(A) C` → `Bin(Add, Bin(Mul, A, B), Bin(Mul, Call(Conj, [A]), C))`、`A'` → `Prime { name: "A", order: 1 }`（大文字の並び `AB` は、もう $A \cdot B$ に分かれる）。
つまり、**回路の記法（$+$・並べた積・$\overline{\ }$・$'$・$0$・$1$）は、今は全部、数の式として読まれる**。同じ文字列を論理として読むには、行ごとの指定が要る（D1）。

### 1.3 参考にするもの

- 教科書の記法: 積和形（sum of products）・和積形（product of sums）、最小項 $m_i$・最大項 $M_i$、$F(A,B,C) = \sum m(1,3,5) + \sum d(2)$、$\prod M(0,2)$。
  最小項の番号は**先頭の変数がいちばん上の桁**（$m_5 = A\overline{B}C$）
- 簡約: Quine–McCluskey（DM3）、カルノー図（グレイ符号の順 00・01・11・10）。Espresso・BDD は作らない（2.1）
- リード・マラー展開（代数標準形・ジェガルキン多項式）: 真理値表のメビウス変換（XOR の累積）で係数が出る
- ブール微分: $\frac{\partial F}{\partial A} = F|_{A=1} \oplus F|_{A=0}$
- ポストの完全性定理: 0 を保つ・1 を保つ・自己双対・単調・線形の 5 つの性質の、どれかを全部の記号が持てば完全でない
- 静的ハザード: 積和形で、1 つの変数だけが違う隣り合う 2 つの 1 の組が、同じ積項で覆われていない所（コンセンサス項を足すと消える）
- 順序回路: 状態の最小化（分割法: 出力で分け、次の状態の組で細かくしていく）、フリップフロップの励起表（D・T・JK・SR）

## 2. 全体の決めごと

### 2.1 範囲

| 分野 | やる | やらない |
|---|---|---|
| 記法 | 論理記号（∧ ∨ ¬ ⇒ ⇔ ⊕。DM3）と回路の記法（$+$・$AB$・$A\cdot B$・$\overline{A}$・$A'$・$\oplus$・$\odot$・$0$・$1$）、最小項・最大項の記法とドントケア | ハードウェア記述言語を読むこと |
| 組合せ回路 | 主加法標準形・主乗法標準形・最小積和形・最小和積形（ドントケアも）・NAND だけ／NOR だけの 2 段の形・双対・シャノン展開・リード・マラー展開・ブール微分・恒真／充足／同値／帰結・真の個数・ポストの 5 性質と完全性・カルノー図・2 段の回路図・静的ハザード・多出力（共有する積項の印） | 多段の論理の最適化（Espresso・因数分解した多段の回路）・BDD・遅延の数値・動的ハザード・共有を考えた多出力の最小化 |
| 順序回路 | 同期式（ミーリ・ムーア）の状態遷移表と状態図・状態の最小化（完全に決まった機械）・状態割り当て・D／T／JK／SR の入力方程式と出力方程式・回路図 | 非同期式・不完全に決まった機械の最小化（NP 困難）・タイミング図 |
| 大きさ | 変数 8 個まで（真理値表 256 行）、カルノー図は D8、状態は 16 個まで・入力は 2 ビットまで | 9 変数以上 |

### 2.2 記法と答えの形（D1〜D3）

- 回路の記法の行（D1 の指定がある行）は、エンジンの文字列を**数の式として解析してから**、構文木を `Formula` に置き換える:
  $+$ → ∨、積（並べる・$\cdot$）→ ∧、`conj`（$\overline{\ }$）と `'` → ¬、⊕ → XOR、⊙ → XNOR（⇔）、$0$・$1$ → ⊥・⊤。ほかの記号（割り算・べき・関数）はエラー
- 答えの記法は、入力の記法に合わせる（D2）: 回路の記法の行は $A\overline{B} + C$・$(A + B)(\overline{A} + C)$、論理記号の行は今のまま（DM3）
- 項の並びは DM3 と同じ（変数の順に、肯定 → 否定 → 無し）。最小の形が 2 つ以上あるときは探索が先に見つけた 1 つ（DM3 と同じ。README に書いてある）
- 変数の順と最小項の番号（D5）: `F(A,B,C) = …` と書けばその順、無ければ名前の順。先頭がいちばん上の桁

### 2.3 答えの出し方（D4）

| 行 | 右下 | 「詳しく」の欄（押すと開く） |
|---|---|---|
| 論理式・回路の記法の式 | 最小積和形（回路の記法なら $A\overline{B}+C$ の形） | 真理値表・標準形（主加法・主乗法・最小積和・最小和積・NAND・NOR・双対・リード・マラー）・カルノー図・性質（恒真など・ポストの 5 性質）・ブール微分（変数ごと）・回路図・ハザード |
| `\frac{\partial F}{\partial A}`（回路の記法の行。D7） | ブール微分の最小積和形 | 同じ欄 |
| 名前の組 `(S, C)`（D10） | 何も出さない | 多出力の回路図と、出力ごとの最小積和形 |
| `\operatorname{fsm}(…)`（D12） | 最小化した状態の数（「4 状態（7 → 4）」） | 状態遷移表・状態図・最小化・割り当て・入力方程式・回路図 |

### 2.4 実装の土台（全体の作り）

**新しいファイル**

| ファイル | 中身 | ステップ |
|---|---|---|
| `core/src/exact/boolean.rs`（今ある） | `BoolFn`（真理値表とドントケア）・最小化（ドントケアを足す） | BL1・BL2 |
| `core/src/exact/bool_forms.rs` | 標準形・最小和積形・NAND／NOR・双対・シャノン展開・リード・マラー | BL2・BL3 |
| `core/src/exact/bool_props.rs` | 判定・真の個数・ポストの 5 性質・ブール微分・ハザード | BL3・BL5 |
| `core/src/exact/circuit.rs` | 2 段の回路のゲートの並び（ネットリスト）と配置 | BL5・SQ1 |
| `core/src/exact/sequential.rs` | 状態遷移表・最小化・割り当て・励起表 | SQ0・SQ1 |
| `core/src/exact/logic_json.rs` | 「詳しく」の欄に渡す JSON を書く（serde は使わない。WASM を大きくしないため） | BL2 |
| `web/src/lib/LogicPanel.svelte` | 「詳しく」の欄（タブ: 表・標準形・カルノー図・性質・回路） | BL2 |
| `web/src/lib/KarnaughMap.svelte`・`CircuitDiagram.svelte`・`StateDiagram.svelte` | 図（SVG） | BL4・BL5・SQ0 |

**データの形（下書き）**

```rust
// exact/boolean.rs
pub struct BoolFn {
    pub vars: Vec<String>,   // 変数の順（先頭がいちばん上の桁）
    pub on: Vec<u16>,        // 真の組（最小項の番号）
    pub dc: Vec<u16>,        // ドントケアの組
}
pub enum Notation { Logic, Circuit }   // 答えの記法（D2）
pub fn minimize_sop(f: &BoolFn, limit: u64) -> Option<Dnf>;   // ドントケアは主項を作るときだけ使い、覆わなくてよい
pub fn minimize_pos(f: &BoolFn, limit: u64) -> Option<Cnf>;   // ¬F（off の組）の最小積和形をド・モルガンで

// exact/logic_json.rs: 「詳しく」の欄の中身
pub struct LogicReport {
    pub notation: Notation,
    pub vars: Vec<String>,                  // LaTeX
    pub table: Vec<u8>,                     // 0・1・2（ドントケア）。行 r は最小項の番号 r（回路の記法）／T の行が先（論理記号）
    pub forms: Vec<(&'static str, String, String)>, // (名前, LaTeX, エンジンの文字列)
    pub groups: Vec<Implicant>,             // 最小積和形の項（カルノー図の囲み）
    pub props: Vec<(&'static str, bool, String)>,   // (性質, 成り立つか, 理由・反例)
    pub derivs: Vec<(String, String)>,      // (変数, ∂F/∂変数 の LaTeX)
    pub circuit: Option<Netlist>,
    pub hazards: Vec<(u16, u16)>,           // 静的 1 ハザードの組の対
}

// exact/circuit.rs
pub enum Gate { Not, And, Or, Nand, Nor, Xor }
pub struct Netlist { pub inputs: Vec<String>, pub gates: Vec<(Gate, Vec<usize>)>, pub outputs: Vec<(String, usize)> } // 番号は入力 → ゲートの順
```

**画面までの道**: `exact_eval` → `ExactResult::logic()`（`LogicReport` の JSON。無ければ空）→ `exact.worker.ts` → `exactClient.ts`（`ExactState` の `found` に `logic?: LogicReport`）
→ `ExactValue.svelte`（「詳しく」のボタン）→ `LogicPanel.svelte`。DM3 の `truth` は `logic` に吸収する（BL2 で `truth` を消す）。

**回路の記法の行の道**（D1 が A のとき）: 行の ⚙「ブール代数として読む」を入れると、`App.svelte` が行のエンジンの文字列を `@boolean(…)` で包んで
描く道と厳密値の道の両方に送る（新しい引数を足さない）。描く道は `@boolean` の行を図形なしにし、説明を「論理式（変数 A, B, C）」にする。
LaTeX の変換は `latexToText(latex, { boolean: true })` で、`\sum m(…)`・`\prod M(…)`・`d(…)`・`\odot` を読む（このときだけ）。

## 3. 決めたこと（2026-12-01。D1・D4・D9・D12 は利用者に聞いておすすめの案に、ほかは「おすすめ通りに」の指示でおすすめの案に決まった）

| # | 決めること | 決めた案 | ほかの案（採らなかった） |
|---|---|---|---|
| D1 | 回路の記法（$A\overline{B}+C$）の読み方 | **A: 行の ⚙ に「ブール代数として読む」**。入れた行だけ、$+$・積・$\overline{\ }$・$'$・$0$・$1$ を論理として読む（今の数の式は変わらない） | B: 命令で包む `\operatorname{bool}\left(A\overline{B}+C\right)`。C: 自動で見分ける（大文字 1 字の名前だけで $\overline{\ }$ がある行など。間違えると数の式が壊れる） |
| D2 | 答えの記法 | **入力に合わせる**（回路の記法の行は $A\overline{B}+C$、論理記号の行は $(A\land\lnot B)\lor C$）。「詳しく」の欄でどちらにも切り替えられる | いつも論理記号、いつも回路の記法 |
| D3 | 真理値表の書き方 | **記法に合わせる**: 回路の記法は 0・1 で 000 の行から（最小項の番号の順。番号の列も付ける）、論理記号は T・F で T の行から（今のまま） | 全部 0・1 で 000 から |
| D4 | 右下に何を出すか | **右下は最小積和形だけ。ほかは「詳しく」の欄**（表・標準形・カルノー図・性質・ブール微分・回路図） | 形ごとの命令（`\operatorname{pdnf}` など）を作り、命令の行だけその形を出す。全部を右下に並べる |
| D5 | 変数の順と最小項の番号 | **`F(A,B,C) = …` と書けばその順、無ければ名前の順。先頭の変数がいちばん上の桁**（$m_5 = A\overline{B}C$） | いつも名前の順 |
| D6 | 最小項の記法の入力 | **読む**: `F(A,B,C) = \sum m(1,3,5) + \sum d(2,7)`・`\prod M(0,2)`（ドントケア付きも）。左辺の変数の並びで桁が決まるので、左辺は必須 | 読まない（式だけ） |
| D7 | ブール微分 | **回路の記法の行で `\frac{\partial F}{\partial A}`**（`F` は定義した関数。数の微分とぶつからない）。「詳しく」の欄には全部の変数の微分を並べる。2 回以上（$\frac{\partial^2 F}{\partial A\,\partial B}$）も | 「詳しく」の欄だけ |
| D8 | カルノー図の大きさ | **6 変数まで**（5・6 変数は 4 変数の図を 2 枚・4 枚並べる。教科書の形）。7・8 変数は真理値表だけ | 4 変数まで |
| D9 | 回路図 | **やる。2 段の回路（AND–OR・OR–AND・NAND 2 段・NOR 2 段）を MIL 記号（形の記号）の SVG で**。否定は入力の側の NOT ゲート | JIS／IEC の四角い記号、回路図はやらない、式の木をそのまま回路にする |
| D10 | 多出力 | **定義した関数の名前の組の行 `(S, C)` を多出力の回路にする**。出力ごとに最小化し、同じ積項は回路図で 1 つのゲートにまとめて印を付ける（共有を考えた最小化はしない） | やらない |
| D11 | ハザード | **静的 1 ハザード（積和形）と静的 0 ハザード（和積形）を示し、コンセンサス項を足したハザードの無い形も出す**。動的ハザードはやらない | やらない |
| D12 | 順序回路 | **やる（最後のまとまり）**。入力は状態遷移表を行列の形で: `\operatorname{fsm}\begin{pmatrix} & 0 & 1 \\ S_0 & S_1/0 & S_0/0 \\ S_1 & S_1/0 & S_2/1 \\ \dots \end{pmatrix}`（1 行目は入力、1 列目は今の状態、中は「次の状態/出力」。ミーリ）。ムーアは最後の列に出力（`S_0/1` の代わりに列 `z`） | 状態図を描いて入力する、順序回路はやらない（別の計画にする） |
| D13 | ハードウェア記述言語の書き出し | **組合せ回路の Verilog の `assign` 文 1 行をコピーできるようにする**（`assign F = (A & ~B) \| C;`。小さい） | やらない、順序回路の `always` の雛形まで |

## 4. ステップの一覧

| # | 内容 | 前提 | 大きさ | 担当 |
|---|---|---|---|---|
| BL0 | 物差し: 論理回路の例題の表（`logic.tsv`）と、全部の行の真理値表で確かめるテスト | DM3 | 小 | C |
| BL1 | 回路の記法の読み書き（⚙・$+$・積・$\overline{\ }$・$'$・$\oplus$・$\odot$・$0$・$1$・$\sum m$・$\prod M$・$d$・変数の順・答えの記法・0／1 の真理値表） | BL0 | 中 | B |
| BL2 | 標準形と簡約（主加法・主乗法・最小積和・最小和積・ドントケア・NAND／NOR・双対）と「詳しく」の欄 | BL1 | 中 | B |
| BL3 | 展開・ブール微分・判定・性質（シャノン展開・リード・マラー・ブール微分・恒真・充足・同値・帰結・個数・ポストの 5 性質と完全性） | BL2 | 中 | C |
| BL4 | カルノー図（6 変数まで・最小積和形の囲み・ドントケア） | BL2 | 中 | B |
| BL5 | 回路図とハザード（2 段の回路の SVG・多出力の共有・静的ハザードとコンセンサス項・Verilog の `assign`） | BL2 | 中 | B |
| BL6 | ⚙ の行の定義（`F(A,B,C) = …` をほかの行から引く）・定義した関数の微分 `\frac{\partial F}{\partial A}`（D7）・多出力 `(S, C)`（D10） | BL5 | 小〜中 | B |
| SQ0 | 順序回路の表（状態遷移表の入力・状態図・状態の最小化） | BL1 | 中 | B |
| SQ1 | 状態割り当てとフリップフロップの入力方程式（D・T・JK・SR）・出力方程式・回路図 | SQ0, BL5 | 中 | B |

**おすすめの順番**: BL0 → BL1 → BL2 → BL4 → BL3 → BL5 → BL6 → SQ0 → SQ1（BL6 は BL5 の実装中に分けた）。
論理回路の講義の順（記法 → 標準形 → カルノー図 → 回路 → 順序回路）に合わせ、性質と微分（BL3）はカルノー図の後に置く。

## 5. ステップごとの指示書

共通の決まり: 文書 7 の 5 章の始めと同じ（コメントと README は日本語、`core/` で `cargo test --release`、`web/` で `npm test` と `npm run check`）。
**どの答えも、出す前に真理値表で全部の行を確かめる（ドントケアの行は除く）**。完了の条件に「例題の表の論理回路の行で間違いが 0」を含める。

### BL0: 物差し

- **担当**: C（理由: 表を作る定型の仕事。答えは SymPy の `SOPform`・`POSform`・`simplify_logic` と真理値表で確かめられる）
- **目的**: 論理回路の演習の型を、例題の表にする
- **触るファイル**: `tools/exact/cases.py`（分野「論理」と `logic.tsv`。DM3 の `logic_case` を移す）、`core/tests/exact_cases/logic.tsv`（新規）、`core/tests/exact.rs`（論理の行は近似値の代わりに真理値表で判定）
- **やること**
  1. 分野「論理」を作り、DM3 で `discrete.tsv` に入れた 16 問を移す
  2. 教科書の型を 40 問ほど足す: 最小項の記法（3・4 変数、ドントケア付き）、XOR・多数決・半加算器と全加算器の和と桁上がり、7 セグメントの 1 本（ドントケア付き）、
     NAND だけの形、ド・モルガン、吸収、コンセンサスの定理。入力は論理記号の形（BL1 の前は回路の記法を読めないので、回路の記法の行は印を `目標` にしておく）
  3. `exact.rs` の判定: 分野「論理」の行は、答えのエンジンの文字列を読み直して真理値表が期待する答えと同じなら「値は正しい」、LaTeX も同じなら「正しい形」
- **実装の土台**

  ```python
  def logic_case(inp, problem, answer, latex, dc=(), area="論理", mark="目標"):
      # 全部の組で problem と answer が同じ（dc の組は除く）、項の数が SOPform と同じ
  ```

- **やらないこと**: 順序回路の表（SQ0）
- **完了の条件**: 例題が 55 問以上。今の DM3 で論理記号の行が全部「正しい形」。間違い 0
- **壊してはいけないもの**: ほかの分野の表、`required.txt` の決まり
- **README**: なし

### BL1: 回路の記法の読み書き

- **担当**: B（理由: 画面（⚙・LaTeX の変換）と計算エンジン（構文木の置き換え）の両方を触る。正しさは真理値表で確かめられる）
- **目的**: 論理回路の教科書の書き方で入力し、同じ書き方で答えを見る
- **触るファイル**: `web/src/lib/latex.ts`（`latexToText` の `boolean` の選択肢）、`web/src/lib/ExpressionItem.svelte`（⚙「ブール代数として読む」）、`web/src/lib/types.ts`（`PlotItem.boolean`）、
  `web/src/lib/persist.ts`（保存）、`web/src/App.svelte`（`@boolean(…)` で包む）、`core/src/parser.rs`（`op_kind` に `boolean`）、`core/src/logic.rs`（`from_circuit`）、
  `core/src/equation.rs`（図形なしの行）、`core/src/exact/boolean.rs`（`BoolFn`・`Notation`・答えの記法・0／1 の表）
- **やること**
  1. ⚙ に「ブール代数として読む（論理回路の記法）」。入れた行は `@boolean(エンジンの文字列)` にして送る。保存と共有リンクに入れる
  2. `latexToText(latex, { boolean: true })`: `\overline{…}` は `¬(…)`、`'` は後置の否定、`\odot` は ⊙、`\sum m(…)`・`\prod M(…)`・`d(…)` は `@minterms(…)`・`@maxterms(…)`・`@dontcare(…)`
  3. `logic::from_circuit(e: &Expr) -> Result<Formula, String>`: 数の式として解析した木を論理式にする（2.2）。`AB` は今の解析で $A \cdot B$ になる（1.2）ので、分け直さなくてよい
  4. 左辺 `F(A,B,C) =` があれば、その順を変数の順にし、右辺にその並びに無い変数があればエラー
  5. 答えの書き出し（`Notation::Circuit`）: 積は並べる（$A\overline{B}$）、和は $+$、否定は $\overline{\ }$（複数の文字の否定は $\overline{A+B}$）、⊤・⊥ は 1・0。エンジンの文字列は回路の記法のまま（「行に追加」で ⚙ 付きの行として足す）
  6. 真理値表: 回路の記法は 0・1 で、最小項の番号の順（000 から）。番号の列を左に付ける
- **実装の土台**

  ```rust
  // logic.rs
  pub fn from_circuit(e: &Expr) -> Result<Formula, String>;   // Bin(Add) → Or、Bin(Mul) → And、Call(Conj) → Not、Prime → Not、Num(0/1) → False/True
  // exact/boolean.rs
  pub fn circuit_report(source: &str, params: &Params, work: u64) -> Option<Report>; // `@boolean(...)` の行
  ```

  ```text
  App.svelte の schedule: item.boolean なら source = `@boolean(${source})`（描く道・厳密値の道の両方）
  equation.rs: @boolean の行は図形なし、expand::set_kind("論理式（変数 A, B, C）")
  ```

- **やらないこと**: 標準形の一覧と「詳しく」の欄（BL2）、ブール微分（BL3）
- **完了の条件**: ⚙ を入れた行で `AB+A\overline{B}` → $A$、`F(A,B,C)=\sum m(1,3,5,7)` → $C$、`F(A,B,C)=\sum m(0,2,5,7)+\sum d(1)` → $\overline{A}\,\overline{C}+AC$、
  `\overline{A+B}` → $\overline{A}\,\overline{B}$、`A\odot B` → $AB+\overline{A}\,\overline{B}$。答えのエンジンの文字列を読み直すと同じ真理値表。⚙ を入れない行（`A+B`・`AB+\overline{A}C`）は今までどおり数の式。
  例題の表の論理の行で間違い 0
- **壊してはいけないもの**: 数の式の `\overline`（共役）と `'`（微分）、DM3 の論理記号の行、保存データの読み込み（`boolean` の無い古い保存データ）
- **README**: 「論理式の簡約と真理値表」の段落に回路の記法を足す

### BL2: 標準形と簡約、「詳しく」の欄

- **担当**: B（理由: 計算は定型だが、新しい画面の欄（タブ）を作る）
- **目的**: 1 つの論理関数を、教科書のいろいろな形で見る
- **触るファイル**: `core/src/exact/boolean.rs`（ドントケア）、`core/src/exact/bool_forms.rs`（新規）、`core/src/exact/logic_json.rs`（新規）、`core/src/lib.rs`（`ExactResult::logic`）、
  `web/src/lib/LogicPanel.svelte`（新規）、`ExactValue.svelte`・`exactClient.ts`・`exact.worker.ts`・`types.ts`
- **やること**
  1. ドントケア: 主項は `on ∪ dc` から作り、覆うのは `on` だけ（`minimize_minterms` の引数を分ける）
  2. 形: 主加法標準形（最小項の和。$\sum m$ の番号も）、主乗法標準形（最大項の積。$\prod M$）、最小積和形、最小和積形（$\lnot F$ の最小積和形のド・モルガン）、
     NAND だけの 2 段（$\overline{\overline{P_1}\cdot\overline{P_2}\cdots}$）、NOR だけの 2 段、双対 $F^d$（$\lnot F(\lnot x)$ の真理値表から最小積和形）
  3. 「詳しく」の欄: タブ「真理値表」「標準形」（BL4・BL3・BL5 でタブを足す）。各形に「行に追加」（⚙ 付きの行で足す）。記法の切り替え（D2）
  4. DM3 の `truth` を `logic` に吸収する（`ExactResult::truth` を消す）
- **実装の土台**

  ```rust
  // bool_forms.rs
  pub struct Cnf { pub n: usize, pub clauses: Vec<Implicant> } // 節: mask の立ったビットは無し、bits が 0 なら肯定の文字（最大項の約束）
  pub fn canonical_sop(f: &BoolFn) -> Dnf;   // 最小項そのまま
  pub fn canonical_pos(f: &BoolFn) -> Cnf;
  pub fn minimal_pos(f: &BoolFn, limit: u64) -> Option<Cnf>;
  pub fn dual(f: &BoolFn) -> BoolFn;
  pub fn forms(f: &BoolFn, notation: Notation, limit: u64) -> Vec<(&'static str, String, String)>;
  ```

- **やらないこと**: カルノー図（BL4）、回路図（BL5）
- **完了の条件**: `F(A,B,C,D)=\sum m(0,1,2,5,8,9,10)` の最小積和形が $\overline{B}\,\overline{C}+\overline{B}\,\overline{D}+\overline{A}\,\overline{C}D$、
  最小和積形が $(\overline{A}+\overline{B})(\overline{B}+D)(\overline{C}+\overline{D})$（SymPy の `SOPform`・`POSform` と項の数が同じ）。`A+B` の主加法標準形が $\overline{A}B+A\overline{B}+AB$、主乗法標準形が $A+B$。
  どの形も、読み直して真理値表が同じ（例題の表と、変数 4 個の乱数の関数 300 個・ドントケア付き 300 個）。最小和積形の項の数が `POSform` と同じ
- **壊してはいけないもの**: DM3 の右下の答え（論理記号の行）と真理値表の表示
- **README**: 標準形の一覧

### BL3: 展開・ブール微分・判定・性質

- **担当**: C（理由: どれも真理値表からの決まった計算で、全部の行で確かめられる）
- **目的**: 回路の試験・設計で使う解析を出す
- **触るファイル**: `core/src/exact/bool_props.rs`（新規）、`bool_forms.rs`（展開）、`latex.ts`（`\frac{\partial F}{\partial A}` を回路の記法の行で `@booldiff(F, A)`）、`LogicPanel.svelte`（タブ「性質」「微分」）
- **やること**
  1. シャノン展開: $F = \overline{A}F|_{A=0} + AF|_{A=1}$（「詳しく」の欄で変数を選ぶ）
  2. リード・マラー展開（ジェガルキン多項式）: 真理値表のメビウス変換で係数を出し、$1 \oplus A \oplus AB$ の形
  3. ブール微分 $\frac{\partial F}{\partial A} = F|_{A=1} \oplus F|_{A=0}$ の最小積和形。2 回以上は順に。「詳しく」の欄には全部の変数
  4. 判定: 恒真・恒偽・充足（充足する組を 1 つ）・同値（`F ⇔ G` の行で、違う組を 1 つ）・帰結（`F ⇒ G` が恒真か）・真の組の数
  5. ポストの 5 性質（0 を保つ・1 を保つ・自己双対・単調・線形）を、成り立たないときは反例の組つきで。式に使った記号の組が完全か（`{NAND}` は完全、`{∧, ∨}` は完全でない）
- **実装の土台**

  ```rust
  pub fn anf(f: &BoolFn) -> Vec<u16>;                          // 係数が 1 の単項式（変数の集合をビットで）
  pub fn boolean_derivative(f: &BoolFn, k: usize) -> BoolFn;
  pub struct Props { pub zero: bool, pub one: bool, pub self_dual: bool, pub monotone: Option<(u16, u16)>, pub linear: bool }
  pub fn post_complete(ops: &[Props]) -> Result<(), &'static str>; // 欠けている性質の名前
  ```

- **やらないこと**: 述語論理、証明（導出・自然演繹）
- **完了の条件**: $F = AB + C$ の $\frac{\partial F}{\partial A} = B\overline{C}$、$A + B$ のリード・マラー展開が $A \oplus B \oplus AB$、多数決 $AB+BC+CA$ は自己双対で単調（線形でない）、
  `{NAND}` は完全・`{∧, ∨}` は完全でない（0 を保つ）、3 変数の XOR の真の組は 4。どれも変数 4 個の乱数の関数 300 個で、定義どおりの計算（全部の組を数える）と同じ
- **壊してはいけないもの**: 数の式の偏微分 `\frac{\partial}{\partial x}`（⚙ を入れない行）
- **README**: 性質と微分

### BL4: カルノー図

- **担当**: B（理由: 新しい図（SVG）。囲みの描き方に見た目の決まりが多い）
- **目的**: 最小積和形の項を、カルノー図の囲みとして見る
- **触るファイル**: `web/src/lib/KarnaughMap.svelte`（新規）、`LogicPanel.svelte`（タブ「カルノー図」）、`logic_json.rs`（囲み）
- **やること**
  1. 2〜4 変数の図: 行と列はグレイ符号の順（00・01・11・10）、見出しは変数の名前と値。1・0・ドントケア（×）を書く
  2. 最小積和形の項を、色の違う角の丸い四角で囲む。端をまたぐ囲み（左右・上下・四隅）は分けて描き、同じ色にする
  3. 5・6 変数は、4 変数の図を 2 枚・4 枚並べ、それぞれの図の上に残りの変数の値（D8）。図をまたぐ項は同じ色
  4. 最小和積形に切り替えると、0 の囲み
  5. マスを押すと、その組の最小項の番号と変数の値を出す
- **実装の土台**

  ```ts
  // KarnaughMap.svelte
  interface Props { vars: string[]; table: number[]; groups: { bits: number; mask: number }[]; zeros?: boolean }
  const GRAY = [0, 1, 3, 2]
  // 項 → 図の中のマスの集合 → 行・列の区間（端をまたぐなら 2 つか 4 つの四角）
  ```

- **やらないこと**: 7・8 変数の図、図の上で囲みを動かして簡約する遊び
- **完了の条件**: `\sum m(0,1,2,5,8,9,10)` で囲みが 3 つ（$\overline{B}\,\overline{C}$ は 4 隅でない 2 × 2 の上下、$\overline{B}\,\overline{D}$ は 4 隅）。ほかの例題で、囲みのマスの集合が項の覆う最小項と同じ（テストは囲みのマスの計算の関数を `npm test` で）。
  スクリーンショットを PR に貼る（明るい・暗いの両方）
- **壊してはいけないもの**: 「詳しく」の欄のほかのタブ
- **README**: カルノー図

### BL5: 回路図とハザード

- **担当**: B（理由: ゲートの配置と線の引き方の見た目の決まりが多い。ハザードの判定は定型）
- **目的**: 簡約した式を、2 段の回路として見る。ハザードを見つけて直す
- **触るファイル**: `core/src/exact/circuit.rs`（新規）、`bool_props.rs`（ハザード）、`web/src/lib/CircuitDiagram.svelte`（新規）、`LogicPanel.svelte`（タブ「回路」）、
  `equation.rs`・`exact/mod.rs`（名前の組の行 `(S, C)`）
- **やること**
  1. ネットリスト: 入力 → NOT → 1 段目（AND／OR／NAND／NOR）→ 2 段目 → 出力。1 文字だけの項は 1 段目を飛ばす
  2. SVG: 入力の縦線（肯定と否定の 2 本）、ゲートは MIL 記号（D9）、線は直角に曲げる。ゲートの数・入力の数の合計を下に書く
  3. 回路の種類を選ぶ: AND–OR（最小積和形）・OR–AND（最小和積形）・NAND 2 段・NOR 2 段
  4. 多出力（D10）: 名前の組の行 `(S, C)`。同じ積項を共有するゲートは 1 つにし、印を付ける。半加算器・全加算器が例
  5. ハザード（D11）: 積和形で、1 ビットだけ違う 2 つの 1 の組を同じ項が覆わない所を列挙し、コンセンサス項を足した形（ハザードの無い形）を出す。和積形は 0 の組で同じ
  6. Verilog の `assign` 文（D13）を「コピー」のボタンで
- **実装の土台**

  ```rust
  pub fn two_level(d: &Dnf, kind: TwoLevel, vars: &[String]) -> Netlist;
  pub fn static_hazards(f: &BoolFn, d: &Dnf) -> Vec<(u16, u16)>;  // 1 ビット違いで、両方を覆う項が無い組の対
  pub fn hazard_free(f: &BoolFn, d: &Dnf) -> Dnf;                  // 足りないコンセンサス項（両方を覆う主項）を足す
  ```

- **やらないこと**: 多段の回路、ゲートの遅延の数値、動的ハザード、回路図の手での編集
- **完了の条件**: $F = AB + \overline{A}C$ で静的 1 ハザードが 1 つ（$ABC = 111$ と $011$）、ハザードの無い形が $AB + \overline{A}C + BC$。
  `\sum m(0,1,2,5,8,9,10)` の AND–OR はゲート 4 つ（AND 3・OR 1）と NOT 4 つ。全加算器 `(S, C_o)` の回路図が出る。
  `assign` 文を、真理値表と同じになることを JS で評価して確かめる（`npm test`）。スクリーンショットを PR に貼る
- **壊してはいけないもの**: BL2・BL4 のタブ、定義の行（`S = …`）の今の動き
- **README**: 回路図・ハザード・多出力

### BL6: ⚙ の行の定義・定義した関数の微分・多出力

- **担当**: B（理由: 画面の定義の行の仕組み（`noteDefinition`・`currentDefinitions`）と、厳密値の Worker に渡す定義の両方を触る）
- **目的**: BL3・BL5 で残した D7（`\frac{\partial F}{\partial A}`）と D10（`(S, C)`）を入れる
- **触るファイル**: `core/src/equation.rs`（`@boolean(F(A,B,C)=…)` の行の定義の名前を返す）、`core/src/lib.rs`（`exact_eval` で定義の行のうち `@boolean` の行を `bool_notation` に渡す）、
  `core/src/exact/bool_notation.rs`（名前の表。`@diff(A) F`・名前の組の行）、`web/src/App.svelte`（定義の行として覚える）、`LogicPanel.svelte`・`CircuitDiagram.svelte`（多出力）
- **やること**
  1. ⚙ の行で左辺のある行（`F(A,B,C) = …`・`F = …`）は、定義の名前 `F` を返す（描く道は図形なしのまま）。`currentDefinitions` にその行（`@boolean(…)` の形）が入る
  2. `exact_eval` で、定義の行の `@boolean(…)` を読んで名前の表を作り、`bool_notation` の中で `F` を、その関数（変数の名前で対応させる）として使う。`@diff(A) F` が使える
  3. 名前の組の行 `(S, C)`（⚙ の行）: 出力ごとの最小積和形と、共有する積項を 1 つのゲートにした多出力の回路図。半加算器・全加算器が例
- **やらないこと**: 共有を考えた多出力の最小化
- **完了の条件**: `F(A,B,C)=AB+C` の行と `\frac{\partial F}{\partial A}` の行で $B\overline{C}$。全加算器 `S(A,B,C)=A⊕B⊕C`・`C_o(A,B,C)=AB+BC+CA` と `(S, C_o)` で回路図が出る（ゲートの数をテスト）。定義を消すと、使う行が誤りになる
- **壊してはいけないもの**: 数の式の定義の行（`f(x) = …`）、⚙ の無い行
- **README**: 論理回路の記法の段落

### SQ0: 順序回路の表と状態の最小化

- **担当**: B（理由: 新しい命令の入力の形（行列）と、状態図の SVG。最小化は定型）
- **目的**: 状態遷移表から、状態図と最小の機械を出す
- **触るファイル**: `core/src/exact/sequential.rs`（新規）、`parser.rs`（`op_kind` に `fsm`）、`latex.ts`（`\operatorname{fsm}` と行列の中の `S_1/0`）、
  `web/src/lib/StateDiagram.svelte`（新規）、`LogicPanel.svelte`（順序回路のタブ）、`tools/exact/cases.py`（分野「順序」）
- **やること**
  1. 入力（D12）: 1 行目は入力の値（`0`・`1`、2 ビットなら `00` など）、1 列目は状態の名前、中は「次の状態/出力」（ミーリ）。ムーアは最後の列 `z` に出力。書けない所はエラー
  2. 到達できない状態を除き、分割法で最小化する（出力の列で分け、次の状態の組の属する組で細かくし、変わらなくなるまで）
  3. 状態図（SVG）: 状態を円に並べ、矢印に「入力/出力」。自分への矢印は輪。最小化した後の図と前の図を切り替える
  4. 右下: 「4 状態（7 → 4）」と同値な状態の組（$\{S_1, S_4\}$ など）
- **実装の土台**

  ```rust
  pub struct Fsm { pub states: Vec<String>, pub inputs: Vec<String>, pub next: Vec<Vec<usize>>, pub out: Vec<Vec<u8>>, pub moore: bool }
  pub fn parse_fsm(rows: &[Vec<String>]) -> Result<Fsm, String>;
  pub fn minimize(m: &Fsm) -> (Fsm, Vec<Vec<usize>>);   // 最小の機械と、元の状態の組
  ```

- **やらないこと**: 不完全に決まった機械の最小化、非同期式、状態図からの入力
- **完了の条件**: 教科書の型の 7 状態の機械（例題の表に入れる）が 4 状態になり、同値な組が表と同じ。最小化した機械と元の機械が、長さ 8 までの全部の入力列で同じ出力（テストで全部の列を流す）。
  ムーアの機械 1 つ。スクリーンショットを PR に貼る
- **壊してはいけないもの**: 行列の記法（`\begin{pmatrix}`）のほかの使い道
- **README**: 順序回路

### SQ1: 状態割り当てとフリップフロップの入力方程式

- **担当**: B（理由: 計算は励起表の定型と BL2 の最小化の組み合わせ。画面は BL5 の回路図を順序回路に広げる）
- **目的**: 状態遷移表から、フリップフロップの入力方程式と回路を作る
- **触るファイル**: `sequential.rs`（割り当て・励起表）、`circuit.rs`（フリップフロップの箱）、`LogicPanel.svelte`（選択: D・T・JK・SR、割り当て）、`CircuitDiagram.svelte`
- **やること**
  1. 状態割り当て: 既定は 2 進の順（$S_0 = 00$・$S_1 = 01$ …）。グレイ符号の順と、手で書いた割り当て（`S_0=00, S_1=11`）も選べる。使わない符号はドントケア
  2. 励起表から、各フリップフロップの入力（D・T・J と K・S と R）の真理値表を作り、BL2 のドントケア付きの最小積和形にする。出力方程式も
  3. 回路図: フリップフロップの箱（クロック付き）と、入力方程式の 2 段の回路
  4. 遷移表・符号化した表・励起表を「詳しく」の欄に並べる
- **実装の土台**

  ```rust
  pub enum FlipFlop { D, T, Jk, Sr }
  pub fn excitation(ff: FlipFlop, q: bool, q_next: bool) -> Vec<Option<bool>>; // 入力ごとの値（None はドントケア）
  pub fn design(m: &Fsm, code: &[u16], ff: FlipFlop) -> Result<Design, String>; // 入力方程式と出力方程式（BoolFn と最小積和形）
  ```

- **やらないこと**: 割り当ての最適化（いちばん安い割り当ての探索）、タイミング図
- **完了の条件**: 2 ビットの上り計数器（状態 4、入力なし）で、D は $D_1 = Q_1 \oplus Q_0$（最小積和形 $Q_1\overline{Q_0} + \overline{Q_1}Q_0$）・$D_0 = \overline{Q_0}$、
  T は $T_1 = Q_0$・$T_0 = 1$、JK は $J_1 = K_1 = Q_0$・$J_0 = K_0 = 1$。作った回路を 16 クロック動かした状態の列が元の表と同じ（テストで流す）
- **壊してはいけないもの**: BL5 の組合せ回路の図
- **README**: 順序回路の段落に設計の手順

## 6. 危ない所

- **記法のぶつかり**: $+$・積・$\overline{\ }$・$'$ は数の式で別の意味がある。⚙ を入れた行だけ論理として読む（D1）。⚙ を入れない行の動きが変わらないことを、BL1 のテストで確かめる
- **最小項の番号の向き**: 先頭の変数がいちばん上の桁（D5）。DM3 の真理値表（T の行が先）と、回路の記法の表（000 の行から）で行の順が逆なので、`LogicReport.table` の約束を記法ごとに 1 か所で決める
- **最小の形は 1 つでない**: 例題の表は、探索が先に見つける形に合わせる（DM3 と同じ）。教科書の答えと違っても項の数・文字の数が同じなら正しい。表の注に書く
- **ドントケアの確かめ**: ドントケアの行は比べない。最小化でドントケアを 1 にも 0 にもしてよい
- **カルノー図の端をまたぐ囲み**: 四隅の囲みは 4 つの四角になる。マスの集合で確かめる関数を作り、描き方と分ける
- **WASM の大きさ**: 回路図・カルノー図は画面の側（Svelte）で描き、計算エンジンは JSON を返すだけにする。1 ステップ +50 KB を目安（`plan-render-algorithms.md` 5 章の 3）
- **順序回路の入力の形**: 行列の中の `S_1/0` は、今の行列の成分の式として読めない。`\operatorname{fsm}` の中だけ別に読む（`latex.ts` が文字列のまま渡す）

## 7. ほかの計画との関係

| 計画 | 関係 |
|---|---|
| 文書 8（`plan-exact-areas.md`）の DM3 | この計画の土台（真理値表・Quine–McCluskey・最小の被覆・真理値表の画面）。BL2 で `truth` を `logic` に吸収する |
| 文書 7（`plan-exact-core.md`）の EX5 | 画面までの道（厳密値の Worker・右下・「行に追加」） |
| `plan-math-notation.md` の M11 | 論理記号の文法（∧ ∨ ¬ ⇒ ⇔ ⊕ ⊼ ⊽）。回路の記法は ⚙ を入れた行だけの別の読み方で、M11 の文法は変えない |
| `plan-math-notation.md` の M13 | $\overline{\ }$ の共役。⚙ を入れない行では今のまま |
