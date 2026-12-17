// 文書 23（docs/plan-sample-topics.md）のサンプルの棚のテスト: 大分類の名前・欄ごとの数・共通の検査。
// 各ステップ（ST4〜ST16）は、自分の塊の行だけを書き換える（塊は空行とコメントで離してある。並べて足してもぶつからないように）。
// 数は「今ある欄」の数（足したら直す）。新しい欄は、まだ足していないうちは null（欄が無いこと）、足したら数。
import { SAMPLE_GROUPS } from './samples.ts'
import { sampleRowText } from './sampleChecks.ts'

function check(actual: unknown, expected: unknown, name = '') {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw new Error(`${name} ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
  }
}

/** 大分類の名前（今の 7 ＋ 文書 23 の D4 の「物理と応用」）。画面に出る順（SAMPLE_GROUPS で初めて出る順。SampleBrowser.svelte）。
 * 「物理と応用」は「微分方程式と力学系」の後ろ（ST14） */
const FIELDS = ['グラフと座標', '式と計算', '解析', '幾何と位相', '微分方程式と力学系', '物理と応用', '複素解析とフラクタル', '高次元']

/** 欄の名前 → [大分類, サンプルの数]。null = まだ足していない新しい欄（足したら [大分類, 数] に） */
const TABLE: Record<string, [string, number] | null> = {
  // ---- 今のまま（文書 23 のどのステップも触らない欄） ----
  '断面': ['グラフと座標', 11],
  '注目する点': ['グラフと座標', 8],
  '関数・Σ': ['式と計算', 2],
  '… の略記': ['式と計算', 10],
  '無限積': ['式と計算', 7],
  '関係と写像': ['式と計算', 16],
  '線形写像': ['式と計算', 15],
  '積分の見せ方': ['解析', 13], // ST14 が 2 つ足した（定積分の面積・円板の上の重積分）
  '積分定理': ['解析', 6],
  '数列': ['解析', 18],
  'フーリエ': ['解析', 8],
  '多変数（媒介変数4つ以上）': ['高次元', 7],
  'パラメータの平面': ['複素解析とフラクタル', 5],

  // ---- ST4（span のサンプル 1 つ）・ST9（連立・記法）。ベクトル・行列は ST4 ----
  'ベクトル・行列': ['式と計算', 6],
  '連立方程式・不等式': ['式と計算', 15],
  '数学の記法': ['式と計算', 20],
  '論理': ['式と計算', 11],
  '離散数学': ['式と計算', 13],

  // ---- ST6（名前のある平面曲線） ----
  '名前のある曲線（陰関数）': ['グラフと座標', 34],
  '名前のある曲線（媒介変数・極）': ['グラフと座標', 24],

  // ---- ST7（名前のある曲面・陰関数） ----
  '名前のある曲面': ['グラフと座標', 27],
  '陰関数': ['グラフと座標', 29],

  // ---- ST8（陽関数のグラフ・座標系） ----
  '陽関数のグラフと特異点': ['グラフと座標', 18],
  '曲面・曲線': ['グラフと座標', 30],
  '座標系': ['グラフと座標', 15],

  // ---- ST10（測度・凸と不等式） ----
  '測度とルベーグ積分': ['解析', 23],
  '凸と不等式': ['解析', 18],

  // ---- ST11（確率・数値計算・極限） ----
  '確率・統計・情報': ['解析', 12],
  '数値計算と信号': ['解析', 23],
  '極限': ['解析', 12],

  // ---- ST12（結び目・位相幾何・極小曲面・点集合位相） ----
  '結び目と絡み目': ['幾何と位相', 16],
  '位相幾何': ['幾何と位相', 28],
  '極小曲面': ['幾何と位相', 14],
  '点集合位相': ['幾何と位相', 16],

  // ---- ST13（代数曲線・対称性と群・双曲幾何・等角写像） ----
  '代数曲線と特異点': ['幾何と位相', 21],
  '対称性と群': ['幾何と位相', 8],
  '双曲幾何': ['幾何と位相', 22],
  '等角写像': ['複素解析とフラクタル', 8],
  // ST13 が「凸と不等式」に 3（12 → 15）・「数値計算と信号」に 5（18 → 23）を足した（ST10・ST11 の塊の数も直した）

  // ---- ST14（微分方程式・物理と応用） ----
  '常微分方程式': ['微分方程式と力学系', 11],
  '流れの絵': ['微分方程式と力学系', 14],
  '偏微分方程式の解': ['微分方程式と力学系', 5],
  '物理': ['物理と応用', 18],
  '金融・生物・音・暗号': ['物理と応用', 14],

  // ---- ST15（複素数・特殊関数・数論） ----
  '複素数・特殊関数': ['複素解析とフラクタル', 38],
  '特殊関数と直交多項式': ['複素解析とフラクタル', 21],
  '数論と保型形式': ['複素解析とフラクタル', 16],

  // ---- ST5・ST16（フラクタル・高次元） ----
  'フラクタル': ['複素解析とフラクタル', 28],
  '4次元': ['高次元', 18],
  '多次元の図形・関数': ['高次元', 10],
  // ST16 が「凸と不等式」に 3（円板・球の共通部分。15 → 18）・「点集合位相」に 1（積 = 0 の 8 個の円。15 → 16）を足した（ST10・ST12 の塊の数も直した）
}

/** 新しい欄が入る大分類（足したときの大分類の確かめ。文書 23 の 2.4） */
const NEW_FIELD: Record<string, string> = {
  '論理': '式と計算',
  '離散数学': '式と計算',
  '名前のある曲線（陰関数）': 'グラフと座標',
  '名前のある曲線（媒介変数・極）': 'グラフと座標',
  '名前のある曲面': 'グラフと座標',
  '陽関数のグラフと特異点': 'グラフと座標',
  '測度とルベーグ積分': '解析',
  '凸と不等式': '解析',
  '確率・統計・情報': '解析',
  '数値計算と信号': '解析',
  '結び目と絡み目': '幾何と位相',
  '代数曲線と特異点': '幾何と位相',
  '対称性と群': '幾何と位相',
  '偏微分方程式の解': '微分方程式と力学系',
  '物理': '物理と応用',
  '金融・生物・音・暗号': '物理と応用',
  '特殊関数と直交多項式': '複素解析とフラクタル',
  '数論と保型形式': '複素解析とフラクタル',
}

// 大分類の名前は表のとおり
for (const g of SAMPLE_GROUPS) {
  if (!FIELDS.includes(g.field)) throw new Error(`欄「${g.title}」の大分類「${g.field}」が表に無い`)
}
// 大分類が画面に出る順（初めて出る順）は表の順
check([...new Set(SAMPLE_GROUPS.map((g) => g.field))], FIELDS, '大分類の順')
// 欄の名前が重ならない
check(new Set(SAMPLE_GROUPS.map((g) => g.title)).size, SAMPLE_GROUPS.length, '欄の名前が重なる')

// 欄ごとの数。表に無い欄・表にあるのに無い欄（null でないもの）は落とす
const byTitle = new Map(SAMPLE_GROUPS.map((g) => [g.title, g]))
for (const g of SAMPLE_GROUPS) {
  if (!(g.title in TABLE)) throw new Error(`欄「${g.title}」が sampleTopics.test.ts の表に無い（足したステップの塊に行を足す）`)
}
for (const [title, want] of Object.entries(TABLE)) {
  const g = byTitle.get(title)
  if (want === null) {
    if (g) throw new Error(`欄「${title}」はまだ null（足したら [大分類, 数] に書き換える）`)
    continue
  }
  if (!g) throw new Error(`欄「${title}」が無い`)
  check([g.field, g.samples.length], want, `欄「${title}」の大分類と数`)
}
// 新しい欄は決めた大分類に入る
for (const [title, field] of Object.entries(NEW_FIELD)) {
  const want = TABLE[title]
  if (want && want[0] !== field) throw new Error(`欄「${title}」の大分類は「${field}」（表は「${want[0]}」）`)
}

// 全部の例: 題名が空でない・名前が欄の中で重ならない・全部の行が計算エンジンへ渡る形に変換できる
for (const g of SAMPLE_GROUPS) {
  const labels = new Set<string>()
  for (const s of g.samples) {
    if (!s.label.trim()) throw new Error(`欄「${g.title}」に題名が空の例`)
    if (labels.has(s.label)) throw new Error(`欄「${g.title}」に同じ題名の例「${s.label}」`)
    labels.add(s.label)
    if (!s.items.length) throw new Error(`「${s.label}」に式が無い`)
    for (const row of s.items) {
      if (!row.latex.trim()) throw new Error(`「${s.label}」に空の式`)
      try {
        sampleRowText(row)
      } catch (e) {
        throw new Error(`「${s.label}」の式が変換できない: ${row.latex}: ${(e as Error).message}`)
      }
    }
  }
}

console.log('sampleTopics ok')
