あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
文書 39（docs/plan-differential-forms.md）の **WF6**。複素の形式 $dz$・$d\bar z$ と、$\partial$・$\bar\partial$ を、実の形式 $dx+i\,dy$ から作る。
触るのは core/src/forms/complex.rs（新）・core/src/forms/algebra.rs の係数・web/src/lib/latex.ts の $\bar z$・$\partial$ の読み・そのテスト・README・キー・サンプル。
同時に動いているほかの担当: wf3 が WF3（鎖と境界。core/src/forms/integral.rs と、範囲から写像を作る所）、wf4 が WF4（リー微分・計量・星。core/src/forms/ の新しいファイル）。別の計画では、ig1 が測度、dv1 が微分の種類（core/src/derivatives.rs）、lm1 が値の状態と近づけ方、dq1 がとびとびの計算、xa1 が外積代数（core/src/exterior.rs）、ln2・ln5 が行列と線型写像。その受け持ちは変えない。latex.ts と core/src/forms/read.rs は何人も触るので、変える所を小さくまとめ、前からある関数の並べ替え・整形をしない。

# 始め方
`git fetch origin && git checkout -b claude/wf6 origin/claude/wf6`（この指示のファイルだけを足した枝。最後に docs/fix-wf6.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従ってください。次に docs/plan-differential-forms.md（文書 39）の全部（特に 2 章の D1〜D10 と 5.1 の記録）、docs/plan-exterior-algebra.md の D1、README の複素関数・複素積分・留数の節、core/src/contour.rs の頭（経路の積分）、docs/ui-layout.md、core/src/forms.rs と core/src/forms/ の頭の説明を読む。

# 進め方
1. 下の「下調べ」は、少し前の版で試した結果。行の番号はずれているので、名前で探す。答えの値は手計算で確かめ直してから使う。
2. 1 件ごとに、テストを先に書く。名前・数・向き・開閉を変えた例を入れ、真の例と同じ数だけ偽の例を入れる。文字列を 1 つずつ見分けて答えを返す直し方はしない。
3. 途中までの調べで「真」「偽」と言わない。
4. **スイッチを押した前後・スライダーを動かしている間に、ほかの物の位置が変わらない**こと（docs/ui-layout.md）。Chrome で前後の位置を測って比べる。
5. 図は、開いてすぐ何の図か分かり、つかんで・スライダーで・▶ で動かせるものに。文字や線の重なりが無いか、絵を撮って自分で見る。幅 390 の画面でも見る。
6. 1 件終わるごとにコミットし、3 件ごとに一度 push する。始めから落ちているテストは直さず、名前だけ報告に書く。

# 下調べ（今の版の様子。例は自分で選び直し、最初に自分でも流して確かめる）
1. 通っているもの（変えない）: $\oint_Cf(z)\,dz$・留数・主値・$\int_\gamma f\,dz$ の図、実の形式の全部
2. $dz\wedge d\bar z=-2i\,dx\wedge dy$・$d\bar z$・$\bar\partial f$・$\partial f$・$\frac{\partial f}{\partial\bar z}$ は断るか、$z$ を第 3 の座標と読む
3. 係数に $i$ のある形式 $(x+iy)(dx+i\,dy)$ は、係数の文としては持てるが、等式の真偽が「決められない」になることがある
# 作るもの（この順に。1 件ごとにコミット）
1. $z$ の見分け（D5 の表の考え方）: 行に $x,y$ と並んだ第 3 の座標か、$\bar z$・$i$・複素の関数のある複素数か。決めた方を行の下に書く。$z=x+iy$ の行があればそれに従う
2. 複素の係数の形式。$dz=dx+i\,dy$・$d\bar z=dx-i\,dy$・$dz\wedge d\bar z=-2i\,dx\wedge dy$・$\frac i2dz\wedge d\bar z=dx\wedge dy$。等式は実部・虚部とも記号で比べる。答えは $dz,d\bar z$ でも $dx,dy$ でも見せる（書いた側に合わせる）
3. $\partial$・$\bar\partial$: $\partial f=\frac{\partial f}{\partial z}dz$・$\bar\partial f=\frac{\partial f}{\partial\bar z}d\bar z$・$d=\partial+\bar\partial$・$\partial^2=\bar\partial^2=0$・$\partial\bar\partial=-\bar\partial\partial$。$\bar\partial f=0$ と正則が同じ（$|z|^2$・$\bar z$ は偽）。$\frac{\partial f}{\partial\bar z}=\frac12(\partial_x+i\,\partial_y)f$ の定義の行と同じ答え
4. 積分: $\oint_Cf\,dz$ を形式の積分の道（引き戻し）でも計算し、今の道と同じ値。$\oint_{\partial D}f\,dz=\int_Dd(f\,dz)=\int_D\bar\partial f\wedge dz$（正則でない $f=\bar z$ で $2i\times$ 面積）。コーシー–ポンペイウの式
5. 2 つの複素数 $z_1,z_2$（$(p,q)$ 次の形式・$\partial\bar\partial\log(1+|z|^2)$）
6. サンプル 3 個（$\bar z$ の一周の積分が面積になる・正則かどうかを $\bar\partial$ で見る・$\partial\bar\partial$ と調和関数）

# 気を付けること
- **指示書や計画の例の行だけを見分けて答えを返さない**。式・次元・座標の文字・名前を変えた例を同じ数だけ試す。真の例と同じ数だけ偽の例（符号を 1 つ変えたもの）を置く
- 答えの照らし合わせは別の道で（手計算・定義どおりの行・数値の積分）。左右のうち片方からもう片方を作って「真」と言わない。近い数だから「真」とも言わない
- $\wedge$・縮約・引き戻し・小行列式・星の符号の計算は、芯 `core/fieldnum` の `exterior` を呼ぶ。ほかの場所に符号の計算を書かない
- 短い書き方を足したら、教科書の定義のまま書いた行でも同じ答えになる対のテストを、演算ごとに置く（D10）
- 前に正しい答え・絵が出ていた行を変えない。サンプルの行と対の表のテストを流して見る。同じ字（$*$・$\delta$・$\partial$・$i$・$z$）を前から使っている読みは、相手の種類・自分で決めた行があるかで見分ける（D5）
- 計算できないものは、何が足りないかを言って断る。ほかの意味で計算した値を黙って出さない
- 3 次元の実の座標 $z$ を使う行（$x\,dy\wedge dz$ など）の読みを、1 つも変えない
- dv1 が $\partial_z$・$\partial_{\bar z}$ の微分の記号を作っている途中。形式の側は、記号の意味（$\frac12(\partial_x\mp i\partial_y)$）を自分の中で決めて計算し、読みがぶつかったら相手の種類（形式か、数の関数か）で分ける
- 値は 1 行 1 秒以内を目安に。間に合わない計算は、止めて「計算が大きすぎる」と言う
- 1 つのまとまりに 60 分より長くかかる見込みなら、分かったことと残りを記録に書いて次へ進む
- サンプルの題は、習い始めた人が押してみたくなる文に。説明のテキスト行（web/src/lib/samples/notes/）も。図は今ある部品で（新しい図は WF5）。キーは今ある微分形式の長押しへ（「f(x)」のタブの頁は 16 で上限。頁を増やさない。web/src/lib/keyboardCoverage.test.ts が見張る）

push するのは claude/wf6 だけ。記録は 文書 39 の表の自分の行を「済み」（残りがあればそれも）にし、「5. 記録」に節を足して、作ったもの・計画との違い・残したもの・確かめ方を書く。README の該当する節・サンプル・キーボードの入れ口も足す。core の全体のテスト・`npm run check`・`npm test` を最後に流し、結果を見るまで返事を終えず、最後に、作ったもの・テストの数・残したものと理由・流していないものを短く報告してください。
