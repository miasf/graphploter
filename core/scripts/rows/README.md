# 答えの表を全部流して、前の版との違いだけを出す

`core/tests/data/` の答えの表の行（2 万 5 千行ほど）を、1 回の組み立てで全部流す。LaTeX の行は、画面の変換（`web/src/lib/latex.ts`）を通してから計算エンジンに渡す。
表を読む core のテストの代わりではない（テストはそのまま）。計算エンジンか変換を直した後に、**どの行の答えが動いたか**を短い時間で見るための道具。

## 流し方

```sh
node core/scripts/rows/run.mjs                     # 既定の枝と分かれた所と比べる
node core/scripts/rows/run.mjs --base HEAD~1       # 1 つ前のコミットと比べる
node core/scripts/rows/run.mjs --only 'linear|qa'  # 名前が合う表だけ
node core/scripts/rows/run.mjs --no-base --wrong   # 比べずに、表の答えと合わない行を出す
```

- 組み立ては今の版の 1 回（`cargo build --profile fasttest --example row_table`。本体はテストと共用）。前の版の答えは `core/target/rows/` に残るので、
  前の版を組み立てるのは初めの 1 回だけ
- 結果は `core/target/rows/report.md`。画面には、悪くなった行の全部と、ほかの変わり方ごとに 5 行を出す。終了コードは、悪くなった行・流れていない行・読み方の決まっていない表があれば 1
- 時間（4 個の CPU）: 今の版の全部の行が 2 分半ほど。前の版は、答えられない行が多いほど長い（10 分ほどのこともある。初めの 1 回だけ）
- `--texts` は種類の文だけが変わった行も出す。`--jobs`・`--secs`（1 行の上限。既定 30 秒）

GitHub Actions では「答えの表を前の版と比べる」（`.github/workflows/rows.yml`。手で動かす）。組み立てを 1 回ずつした後、行を N 台に分け、どの台でも両方の版を流す。
手で動かす検査は、既定の枝に `rows.yml` が入ってから使える: `gh workflow run rows.yml --ref <ブランチ> -f parts=5`

## 画面の道

上の流し方は、上の行を全部「定義」として渡す。画面は、`web/src/lib/` の決まりが選んだ行だけを渡すので、表では正しい行が、画面では条件が届かずに逆の真偽になることがある。

```sh
node --experimental-strip-types --no-warnings core/scripts/rows/screen.mjs               # 複数行の組から約 1,500 組（1 分以内）
node --experimental-strip-types --no-warnings core/scripts/rows/screen.mjs --all         # 全部の組（約 7,500。3 分ほど）
node --experimental-strip-types --no-warnings core/scripts/rows/screen.mjs --states 300  # 300 組を 1 行ずつ打った途中の状態
```

- 渡す行は `web/src/lib/sentRows.ts` が求める（画面は起こさない）。2027-01-02 に本物の画面の渡した文と比べて、568 組のうち 566 組で同じだった
- $m=\operatorname{ord}_0f$ の行のある組は使わない（$m$ の値は、画面では計算エンジンの答えから決まる）
- 条件の渡し方を変えたら `--all` を流す。間違った真偽があれば終了コード 1。`--bin 実行ファイル` で、組み立てずに今ある `row_table` を使う

## 文字の種類を総当たりで替える（`kinds.mjs`）

```sh
node --experimental-strip-types --no-warnings core/scripts/rows/kinds.mjs          # 約 5,700 行（1 分ほど）。逆の真偽が 1 行でもあれば終了コード 1
node --experimental-strip-types --no-warnings core/scripts/rows/kinds.mjs --all    # 真偽を言わない行も出す
```

同じ主張でも、$z\in\mathbb C$ の下では偽、$z\in\mathbb R$ の下では真のように、文字の種類で答えが変わる。文字の名前 18 個・2 文字の組 10 個に、種類（ℂ・ℝ・ℤ とその混ざり）と
複素数の条件の行（$\bar z=-z$・$|z|=1$・$z^3=1$・$z=1+2i$ など 18 個）を総当たりで付け、正しい答えは、その種類・条件の点を入れて数える。渡す行は画面の道と同じ。
文字の種類を名前で決める所（`docs/letter-kinds.md`）を直したら流す。値だけの行 $|z|^2$ は、厳密値の欄の式に点を入れて、元の式と比べる。
2027-01-02 の直す前の版では、5,557 行のうち 221 行が逆の真偽、224 行が違う値だった

## 出るもの

- 段: **真・偽・決められない・図や値（真偽を言わない）・誤り・時間切れ・止まった**。段が変わった行を「真 → 決められない」のように変わり方ごとに並べ、悪くなったものを先に出す。
  「悪くなった」は、表の答えと合っていたのに合わなくなった行（表に答えの無い行は、真偽・図を言わなくなったか、真偽が逆になった行）
- 段が同じで、厳密値か値の変わった行
- **時間切れ・止まった行は、必ず名前を出し、合格に数えない**
- 1 行ずつの時間の合計と、いちばん遅い 30 行

悪くなった行と値の変わった行は、並べる数を半分にして両方の版で流し直し、それでも違うものだけを出す（計算エンジンには時間の守りがあり、混んでいると答えが変わる行があるため）。

## 書き換えて答えの変わる行を探す（`ways.mjs`）

```sh
node core/scripts/rows/ways.mjs --part 1/40          # 表の行の 40 分の 1（30 秒ほど）。--part 無しで全部（4 並べで 20 分ほど）
node core/scripts/rows/ways.mjs --only linear --ways 移項,両辺の入れ替え
```

同じ意味の書き換えで真偽が変われば、どちらかが間違い。答えを手で用意しなくても間違いが見つかる。元の答えが「真」「偽」の行だけを書き換え、次の順に並べる（`core/target/rows/ways.md`）:

1. 真偽が逆・反対の主張（$=$ と $\ne$、$\le$ と $>$、右辺に 1 を足す）も真 — 必ずどちらかが間違い
2. 片方だけ決められない・図になる・誤り

- 表の行の意味が書き換えで変わるもの（ルジャンドルの記号を `/` で書く・四元数の積の順番・$f=O(g)$ の左右など）は、`SPECIAL` と、書き換えごとの条件で除く。除き漏れもあるので、直す前に手で確かめる
  （$A^2=O\Rightarrow A=O$ の A が決まっていて前提が偽なら、反対の主張も正しく真）
- 直した対は `core/tests/data/ways_pairs.tsv` に足す（テストは `core/tests/ways_pairs.rs`）

## 中身

| ファイル | すること |
|---|---|
| `tables.mjs` | 表 → 行（鍵・読み方・文）。表ごとの欄と読み方（`TABLES`）は、その表を読む core のテストと同じにしてある |
| `core/examples/row_table.rs` | 行を流す。1 組ごとに新しいスレッドで読むので、前の組の記録は残らない（`--solo` は 1 組 1 処理） |
| `compare.mjs` | 段・表の答えとの合い方・前の版との違い |
| `run.mjs` | 上の 3 つをつなぐ |
| `screen.mjs` | 画面が渡す行だけで流し、表の答えと合わない行を出す |
| `kinds.mjs` | 文字の名前と種類を替えた行を作り、点を入れて数えた答えと突き合わせる |

- **表を足したとき**: 「番号・分野・行（LaTeX）・答え・理由」の形なら、何もしなくてよい。ほかの形は `tables.mjs` の `TABLES` に読み方を足す
  （足すまで「流していない表」として失敗にする。`web/src/lib/rowTables.test.ts` も落ちる）
- 変換を変えると計算エンジンの文が変わるので、行は変換の前の LaTeX で見分ける。前の版の行は、前の版の変換を通す
- 道具を直したら、`node core/scripts/rows/run.mjs --no-base --solo` で、続けて流した答えと 1 組 1 処理の答えが全部の行で同じかを確かめる
