// 独自の関数（短い名前の命令）と、教科書の定義だけで書いた行の対の表（文書 33 の TS6）。読むのは 4 つ:
//
// - サンプル（samples/views/definitionPairs.ts）
// - README の対の表（definitionPairs.test.ts が、表の名前が README に全部あるかを見る）
// - 「定義を開く」（TS7。[`openDefinition`]。部品は definitionOpen.ts）
// - テスト: definitionPairs.test.ts（WASM で値を比べる・開いた行が表の定義の行と同じか）と、計算エンジンの側の
//   core/tests/textbook_input.rs の `definition_pairs_agree`（値・図・所属。文は core/tests/data/definition_pairs.txt）
//
// 答え（want）は手計算。`wrong` は、よくある書き間違いなど、少しだけ違う定義で、答えが違うはずの行（比べ方が何でも通さないことの確かめ）。
// 片方しか動かない対は、消さずに state を「まだ」にして理由を書く。ブール代数の対は core/tests/data/boolean.tsv にある（ここに写さない）。
import {
  type Piece, type Opened, type Sheet, CannotOpen, cannot, factor, findCall, follow, formals, fresh, inside, isName, isSlider, listItems, matrixSize, paren, pointSize, putBack, readArgs, splitArgs, tidy,
} from './definitionOpen.ts'

export type { Opened, Sheet } from './definitionOpen.ts'

/** 比べ方: 値（数・組の成分）・図（点・線・面の形）・所属（中の点と外の点）・通る点（図の頂点に、その点があるか）・文（説明の文に、その言葉があるか） */
export type Compare = '値' | '図' | '所属' | '点' | '文'

export interface Example {
  /** 前の行（`;;` でつなぐ） */
  rows?: string
  short: string
  /** 定義の行（`;;` でつなぐ。最後が見る行）。書かなければ、短い行を「定義を開く」で開いた行（[`definitionRows`]） */
  long?: string
  /** 値・点・成分の並び。所属では中の点 */
  want: readonly (number | readonly number[] | string)[]
  /** 所属で、外の点 */
  out?: readonly (readonly number[])[]
  /** 少し違う定義の行（答えが違うはず） */
  wrong?: string
  /** 比べる幅（既定は相対 10⁻⁹）。近似で求める命令だけ */
  near?: number
}

export interface DefinitionPair {
  name: string
  /** 短い行の形と、定義の行の形（README の表に出る） */
  call: string
  definition: string
  what: string
  /** 同じ答えになる条件 */
  when?: string
  by: Compare
  state: '通る' | 'まだ'
  /** 「まだ」の理由・気を付けること */
  why?: string
  /** この対を調べているほかのテスト（ここに例が無いとき） */
  tests?: string
  examples: readonly Example[]
}

// ---------------------------------------------------------------------------
// 開く決まり
// ---------------------------------------------------------------------------

interface Rule {
  /** 命令の名前（`\operatorname{名前}`・`\名前`） */
  names: readonly string[]
  /** 引数の数（1 つでも合えばよい） */
  counts: readonly number[]
  open: (args: string[], sheet: Sheet, latex: string) => Piece
}

const R = String.raw
const norm = (e: string) => R`\left\lVert ${e}\right\rVert`
const minus = (a: string, b: string) => `${a}-${factor(b)}`
const frac = (a: string, b: string | number) => R`\frac{${a}}{${b}}`
const NATURAL = R`\mathbb{N}`
const real = (n: number) => (n === 1 ? R`\mathbb{R}` : R`\mathbb{R}^{${n}}`)

/** 集合か（書いた波括弧・区間か、ほかの行で集合に決めた名前） */
const isSetArgument = (arg: string, sheet: Sheet) => /^(?:\\left)?(?:\\\{|\[)|\\(?:cup|cap|setminus|times)(?![A-Za-z])/.test(tidy(follow(arg, sheet)))

/** 並びの名前と、個数。書いた並びそのものなら、名前を付ける行を足す */
function named(arg: string, sheet: Sheet, latex: string, letter: string): { name: string; items: string[]; rows: string[] } {
  const items = listItems(arg, sheet) ?? cannot('並びの個数が、行からは分かりません（L=[1,2,4] のように書いた並びで開けます）')
  if (isName(arg)) return { name: arg, items, rows: [] }
  const name = fresh(sheet, latex, [letter, 'Q', 'D'])
  return { name, items, rows: [`${name}=${arg}`] }
}

/** 点の並び P の横の値 X・縦の値 Y の行（P をつかんで動かすと、付いてくる） */
function columns(arg: string, sheet: Sheet, latex: string): { n: number; x: string; y: string; rows: string[] } {
  const p = named(arg, sheet, latex, 'P')
  if (p.items.some((item) => pointSize(item, sheet) !== 2)) cannot('平面の点の並び P=[(0,1),(1,2)] で開けます')
  const x = fresh(sheet, latex, ['X', 'U', 'S'], [p.name])
  const y = fresh(sheet, latex, ['Y', 'V', 'T'], [p.name])
  const pick = (name: string, unit: string) => R`${name}=\left[${p.items.map((_, k) => R`${p.name}_{${k + 1}}\cdot\left(${unit}\right)`).join(',')}\right]`
  return { n: p.items.length, x, y, rows: [...p.rows, pick(x, '1,0'), pick(y, '0,1')] }
}

/** 数直線の集合か（端の数・{x ∣ …}・その和）。平面の集合や、分からないものは開かない */
function lineSet(arg: string, sheet: Sheet): void {
  const body = follow(arg, sheet)
  if (isName(body)) cannot(`${body} の定義の行が見つかりません（S=[0,1) のような行があると開けます）`)
  if (/\\mathbb\{?[RC]\}?\s*\^|\\times/.test(body) || /\\\{\s*(?:\\left\s*)?\([^()]*,[^()]*(?:\\right\s*)?\)\s*(?:\\mid|\\in|\|)/.test(body)) {
    cannot('平面の集合では、まだ開けません（数直線の集合で開けます）')
  }
}

const J = (v: string) => R`\begin{pmatrix}0&-1\\1&0\end{pmatrix}${paren(v)}`

/** 平面の点か（空間の点では開けない定義のとき） */
function planar(args: string[], sheet: Sheet): void {
  if (args.some((a) => pointSize(a, sheet) === 3)) cannot('平面の点で開けます')
}

const RULES: readonly Rule[] = [
  // ---- 行列 ----
  {
    names: ['pinv'],
    counts: [1],
    open: ([a]) => ({ latex: R`\left(${factor(a)}^{\mathsf{T}}${factor(a)}\right)^{-1}${factor(a)}^{\mathsf{T}}`, shape: 'product', note: `${a} の列が 1 次独立のとき、同じ行列` }),
  },
  {
    names: ['cond'],
    counts: [1],
    open: ([a], sheet, latex) => {
      const v = fresh(sheet, latex, ['v', 'u', 'w'])
      const size = norm(factor(a) + v)
      return { latex: frac(R`\max_{${norm(v)}=1}${size}`, R`\min_{${norm(v)}=1}${size}`), shape: 'atom', note: '最も伸びる倍率 ÷ 最も縮む倍率。逆行列があるときの数（無ければ分母が 0）' }
    },
  },
  {
    names: ['tr'],
    counts: [1],
    open: ([a], sheet, latex) => {
      const [n, m] = isName(a) ? (matrixSize(a, sheet) ?? cannot('行列の大きさが、行からは分かりません')) : cannot('名前の付いた行列で開けます')
      if (n !== m) cannot('正方行列で開けます')
      const i = fresh(sheet, latex, ['i', 'k', 'm'])
      return { latex: R`\sum_{${i}=1}^{${n}}${a}_{${i}${i}}`, shape: 'big' }
    },
  },
  {
    names: ['rank'],
    counts: [1],
    open: ([a]) => ({ latex: R`\dim\operatorname{Im}${isName(a) ? a : paren(a)}`, shape: 'big', note: '列ベクトルが張る空間の次元' }),
  },
  // ---- 図形 ----
  { names: ['mid'], counts: [2], open: ([a, b]) => ({ latex: frac(`${a}+${b}`, 2), shape: 'atom' }) },
  { names: ['centroid'], counts: [3], open: ([a, b, c]) => ({ latex: frac(`${a}+${b}+${c}`, 3), shape: 'atom' }) },
  {
    names: ['divide'],
    counts: [4],
    open: ([a, b, m, n]) => ({ latex: frac(`${factor(n)}${factor(a)}+${factor(m)}${factor(b)}`, `${m}+${n}`), shape: 'atom', note: 'm : n に内分（重みは、遠いほうの点の比）' }),
  },
  {
    names: ['dist'],
    counts: [2],
    open: ([a, b], sheet, latex) => {
      if (!isSetArgument(a, sheet) || !isSetArgument(b, sheet)) return { latex: norm(minus(a, b)), shape: 'atom' }
      const p = fresh(sheet, latex, ['p', 'a', 'u'])
      const q = fresh(sheet, latex, ['q', 'b', 'v'], [p])
      return { latex: R`\inf\left\{${norm(`${p}-${q}`)}\mid ${p}\in ${a},${q}\in ${b}\right\}`, shape: 'atom' }
    },
  },
  {
    names: ['diam'],
    counts: [1],
    open: ([a], sheet, latex) => {
      const p = fresh(sheet, latex, ['p', 'a', 'u'])
      const q = fresh(sheet, latex, ['q', 'b', 'v'], [p])
      return { latex: R`\sup\left\{${norm(`${p}-${q}`)}\mid ${p},${q}\in ${a}\right\}`, shape: 'atom' }
    },
  },
  { names: ['foot'], counts: [3], open: ([p, a, b]) => ({ latex: foot(p, a, b), shape: 'sum', note: '2 点が違うとき' }) },
  { names: ['reflect'], counts: [3], open: ([p, a, b]) => ({ latex: `2${paren(foot(p, a, b))}-${factor(p)}`, shape: 'sum', note: '垂線の足までの、ちょうど 2 倍の所。直線の 2 点が違うとき' }) },
  {
    names: ['rotate'],
    counts: [3],
    open: ([p, c, angle], sheet) => {
      planar([p, c], sheet)
      const t = factor(angle)
      return { latex: R`${c}+\begin{pmatrix}\cos ${t}&-\sin ${t}\\\sin ${t}&\cos ${t}\end{pmatrix}\left(${minus(p, c)}\right)`, shape: 'sum' }
    },
  },
  {
    names: ['meet'],
    counts: [4],
    open: ([a, b, c, d], sheet) => {
      planar([a, b, c, d], sheet)
      const turned = J(minus(d, c))
      return { latex: R`${a}+${frac(R`\left(${minus(c, a)}\right)\cdot${turned}`, R`\left(${minus(b, a)}\right)\cdot${turned}`)}\left(${minus(b, a)}\right)`, shape: 'sum', note: '2 本の直線が平行でないとき' }
    },
  },
  {
    names: ['incenter'],
    counts: [3],
    open: ([a, b, c], sheet) => {
      planar([a, b, c], sheet)
      const [p, q, r] = [norm(minus(b, c)), norm(minus(c, a)), norm(minus(a, b))]
      return { latex: frac(`${p} ${factor(a)}+${q} ${factor(b)}+${r} ${factor(c)}`, `${p}+${q}+${r}`), shape: 'atom', note: '向かい合う辺の長さを重みにした平均。3 点が一直線に並ばないとき' }
    },
  },
  {
    names: ['circumcenter'],
    counts: [3],
    open: ([a, b, c], sheet, latex) => {
      planar([a, b, c], sheet)
      const p = fresh(sheet, latex, ['p', 'q', 'v'])
      return { latex: R`\left\{${p}\in${real(2)}\mid${[a, b, c].map((v) => norm(minus(p, v))).join('=')}\right\}`, shape: 'set', note: '3 点から同じ距離の点の全体。3 点が一直線に並ばないとき、ちょうど 1 個' }
    },
  },
  {
    names: ['orthocenter'],
    counts: [3],
    open: ([a, b, c], sheet, latex) => {
      planar([a, b, c], sheet)
      const p = fresh(sheet, latex, ['p', 'q', 'v'])
      const height = (v: string, s: string, t: string) => R`\left(${minus(p, v)}\right)\cdot\left(${minus(s, t)}\right)=0`
      return { latex: R`\left\{${p}\in${real(2)}\mid${height(a, b, c)}\land${height(b, c, a)}\right\}`, shape: 'set', note: '2 本の高さの交点の全体。3 点が一直線に並ばないとき、ちょうど 1 個' }
    },
  },
  // ---- 点の並び・データ ----
  {
    names: ['interp'],
    counts: [1],
    open: ([p], sheet, latex) => {
      const { n, x, y, rows } = columns(p, sheet, latex)
      const [i, j] = [fresh(sheet, latex, ['i', 'k', 'm']), fresh(sheet, latex, ['j', 'l', 'n'])]
      return { latex: R`\sum_{${i}=1}^{${n}}${y}_{${i}}\prod_{\substack{1\le ${j}\le ${n}\\${j}\ne ${i}}}\frac{x-${x}_{${j}}}{${x}_{${i}}-${x}_{${j}}}`, shape: 'big', rows, note: '横の値が全部違うとき（ラグランジュの形）' }
    },
  },
  {
    names: ['fit'],
    counts: [2],
    open: ([p, form], sheet, latex) => {
      const m = /^([a-z])\s*(?:\\cdot\s*)?x\s*\+\s*([a-z])$/.exec(form) ?? cannot('ax+b の形の当てはめで開けます')
      const { n, x, y, rows } = columns(p, sheet, latex)
      const i = fresh(sheet, latex, ['i', 'k', 'm'])
      const [mx, my] = [R`\operatorname{mean}\left(${x}\right)`, R`\operatorname{mean}\left(${y}\right)`]
      const sum = R`\sum_{${i}=1}^{${n}}`
      // スライダーで決めてある文字は、命令もその値のままにして、残りの文字だけを決める。ほかの定義と同じ字なら、別の字にする
      const fixed = [m[1], m[2]].map((c) => isSlider(c, sheet))
      if (fixed[0] && fixed[1]) cannot('決める文字がありません（どちらもスライダーです）')
      const bare = latex.replace(form, '')
      const a = fixed[0] ? m[1] : fresh(sheet, bare, [m[1], 'p', 'q', 'c'])
      const b = fixed[1] ? m[2] : fresh(sheet, bare, [m[2], 'q', 'c', 'd'], [a])
      const error = R`${sum}\left(${a}${x}_{${i}}+${b}-${y}_{${i}}\right)^{2}`
      const over = fixed[0] ? R`${b}\in\mathbb{R}` : fixed[1] ? R`${a}\in\mathbb{R}` : R`\left(${a},${b}\right)\in${real(2)}`
      const dev = R`\left(${x}_{${i}}-${mx}\right)`
      const line = fixed[0] ? R`${a}\left(x-${mx}\right)+${my}`
        : fixed[1] ? R`\frac{${sum}${x}_{${i}}\left(${y}_{${i}}-${b}\right)}{${sum}${x}_{${i}}^{2}}x+${b}`
        : R`${my}+\frac{${sum}${dev}\left(${y}_{${i}}-${my}\right)}{${sum}${dev}^{2}}\left(x-${mx}\right)`
      return { latex: line, shape: 'sum', rows: [...rows, R`\operatorname{argmin}_{${over}}${error}`], note: '誤差の 2 乗の和をいちばん小さくする文字の値が、足した行に出る。この行は、それを解いた直線。横の値が全部は同じでないとき' }
    },
  },
  {
    names: ['bezier'],
    counts: [1],
    open: ([arg], sheet, latex) => {
      const p = named(arg, sheet, latex, 'P')
      const n = p.items.length - 1
      const [k, s] = [fresh(sheet, latex, ['k', 'i', 'm']), fresh(sheet, latex, ['s', 'q', 'h'])]
      return { latex: R`\left\{\sum_{${k}=0}^{${n}}\binom{${n}}{${k}}${s}^{${k}}\left(1-${s}\right)^{${n}-${k}}${p.name}_{${k}+1}\mid0\le ${s}\le1\right\}`, shape: 'set', rows: p.rows }
    },
  },
  {
    names: ['hull'],
    counts: [1],
    open: ([arg], sheet, latex) => {
      const p = named(arg, sheet, latex, 'P')
      if (p.items.length !== 3) cannot('3 点の凸包で開けます（4 点以上は、重みの文字が多くて、まだ描けません）')
      const [s, u] = [fresh(sheet, latex, ['s', 'q', 'h']), fresh(sheet, latex, ['u', 'v', 'k'])]
      return { latex: R`\left\{\left(1-${s}-${u}\right)${p.name}_{1}+${s}${p.name}_{2}+${u}${p.name}_{3}\mid0\le ${s},\ 0\le ${u},\ ${s}+${u}\le1\right\}`, shape: 'set', rows: p.rows, note: '重みが 0 以上で、足して 1 になる平均の全体' }
    },
  },
  {
    names: ['mean'],
    counts: [1],
    open: ([arg], sheet, latex) => {
      const l = named(arg, sheet, latex, 'L')
      const i = fresh(sheet, latex, ['i', 'k', 'm'])
      return { latex: R`\frac{1}{${l.items.length}}\sum_{${i}=1}^{${l.items.length}}${l.name}_{${i}}`, shape: 'big', rows: l.rows }
    },
  },
  { names: ['var'], counts: [1], open: ([arg], sheet, latex) => ({ ...spread(arg, sheet, latex), shape: 'big' }) },
  {
    names: ['std'],
    counts: [1],
    open: ([arg], sheet, latex) => {
      const v = spread(arg, sheet, latex)
      return { ...v, latex: R`\sqrt{${v.latex}}`, shape: 'atom' }
    },
  },
  {
    names: ['ecdf'],
    counts: [2],
    open: ([arg, t], sheet, latex) => {
      const l = named(arg, sheet, latex, 'L')
      const i = fresh(sheet, latex, ['i', 'k', 'm'])
      return { latex: R`\frac{1}{${l.items.length}}\sum_{${i}=1}^{${l.items.length}}\mathbf{1}_{\left(-\infty,${t}\right]}\left(${l.name}_{${i}}\right)`, shape: 'big', rows: l.rows, note: 'データの並びのとき（乱数の標本では、足す個数が標本の数になる）' }
    },
  },
  {
    names: ['median'],
    counts: [1],
    open: ([arg], sheet, latex) => {
      const l = named(arg, sheet, latex, 'L')
      const n = l.items.length
      const [i, t] = [fresh(sheet, latex, ['i', 'k', 'm']), fresh(sheet, latex, ['t', 's', 'q'])]
      const half = (range: string) => R`\left\{${t}\in\mathbb{R}\mid\frac{1}{${n}}\sum_{${i}=1}^{${n}}\mathbf{1}_{${range}}\left(${l.name}_{${i}}\right)\ge\frac{1}{2}\right\}`
      return { latex: frac(R`\min${half(R`\left(-\infty,${t}\right]`)}+\max${half(R`\left[${t},\infty\right)`)}`, 2), shape: 'atom', rows: l.rows, note: '「半分以上がそれ以下」の最小と「半分以上がそれ以上」の最大の、真ん中' }
    },
  },
  {
    names: ['iqr'],
    counts: [1],
    open: ([l]) => ({ latex: R`\operatorname{quantile}\left(${l},\frac{3}{4}\right)-\operatorname{quantile}\left(${l},\frac{1}{4}\right)`, shape: 'sum' }),
  },
  // ---- 分割 ----
  {
    names: ['mesh'],
    counts: [1],
    open: ([d], sheet, latex) => {
      if (!isName(d)) cannot('名前の付いた分割 Δ で開けます')
      const body = follow(d, sheet)
      const listed = listItems(d, sheet)
      const call = findCall(body, ['partition'])
      const whole = call && call.from === 0 && call.to === body.length ? call.args : null
      // partition([0,1], n) は等分、partition(0, 0.3, 1) は点を並べたもの
      const n = listed ? String(listed.length - 1) : whole && whole.length === 2 && inside(whole[0], '[') !== null ? whole[1] : whole && whole.length > 2 ? String(whole.length - 1) : cannot('分割の区間の数が、行からは分かりません')
      const letter = d === R`\Delta` ? 'x' : cannot('Δ の名前の分割で開けます（点を x_k と書くため）')
      const k = fresh(sheet, latex, ['k', 'i', 'm'])
      return { latex: R`\max_{1\le ${k}\le ${n}}\left(${letter}_{${k}}-${letter}_{${k}-1}\right)`, shape: 'big' }
    },
  },
  // ---- 確率の行列 ----
  {
    names: ['stationary'],
    counts: [1],
    open: ([p], sheet, latex) => {
      const [size] = matrixSize(p, sheet) ?? cannot('行列の大きさが、行からは分かりません')
      const n = fresh(sheet, latex, ['n', 'k', 'm'])
      return { latex: R`\lim_{${n}\to\infty}\left(${['1', ...Array(size - 1).fill('0')].join(',')}\right)${factor(p)}^{${n}}`, shape: 'big', note: '定常分布が 1 つに決まり、同じ周期で回り続けないとき（回り続けると、極限が無い）' }
    },
  },
  // ---- 整数 ----
  {
    names: ['totient'],
    counts: [1],
    open: ([n], sheet, latex) => {
      const k = fresh(sheet, latex, ['k', 'm', 'j'])
      return { latex: R`\#\left\{${k}\in\left\{1,\dots,${n}\right\}\mid\gcd\left(${k},${n}\right)=1\right\}`, shape: 'atom', note: '正の整数のとき' }
    },
  },
  // 数論の関数（文書 36 の RG3）
  {
    names: ['moebius', 'mobius'],
    counts: [1],
    open: ([n], sheet, latex) => {
      const k = fresh(sheet, latex, ['k', 'm', 'j'])
      return { latex: R`\sum_{1\le ${k}\le ${n},\gcd\left(${k},${n}\right)=1}\cos\frac{2\pi ${k}}{${n}}`, shape: 'big', note: '正の整数のとき（1 の原始 n 乗根の和）' }
    },
  },
  {
    names: ['divisorSigma'],
    counts: [2],
    open: ([k, n], sheet, latex) => {
      const d = fresh(sheet, latex, ['d', 'm', 'j'])
      return { latex: R`\sum_{${d}\mid ${n}}${d}^{${k}}`, shape: 'big', note: 'n が正の整数のとき' }
    },
  },
  {
    names: ['primeomega'],
    counts: [1],
    open: ([n]) => ({ latex: R`\sum_{p\mid ${n}}1`, shape: 'big', note: '正の整数のとき（p は素数）' }),
  },
  {
    names: ['primepi'],
    counts: [1],
    open: ([x]) => ({ latex: R`\sum_{p\le ${x}}1`, shape: 'big', note: 'p は素数' }),
  },
  {
    names: ['modinv'],
    counts: [2],
    open: ([a, m], sheet, latex) => {
      const k = fresh(sheet, latex, ['k', 'n', 'j'])
      return { latex: R`\min\left\{${k}\in${NATURAL}\mid ${factor(a)}${k}\bmod ${factor(m)}=1\right\}`, shape: 'big', note: '2 つの数が互いに素のとき（ほかでは、逆元が無い）' }
    },
  },
  {
    names: ['stirling'],
    counts: [2],
    open: ([n, k], sheet, latex) => {
      const j = fresh(sheet, latex, ['j', 'i', 'm'])
      return { latex: R`\frac{1}{${factor(k)}!}\sum_{${j}=0}^{${k}}\left(-1\right)^{${j}}\binom{${k}}{${j}}\left(${minus(k, j)}\right)^{${n}}`, shape: 'big', note: '個数が 1 以上のとき' }
    },
  },
  {
    names: ['gcd'],
    counts: [2],
    open: ([a, b], sheet, latex) => {
      const d = fresh(sheet, latex, ['d', 'k', 'g'])
      return { latex: R`\max\left\{${d}\in${NATURAL}\mid ${d}\mid ${a}\land ${d}\mid ${b}\right\}`, shape: 'big', note: '両方が 0 ではないとき' }
    },
  },
  {
    names: ['lcm'],
    counts: [2],
    open: ([a, b], sheet, latex) => {
      const m = fresh(sheet, latex, ['m', 'k', 'n'])
      return { latex: R`\min\left\{${m}\in${NATURAL}\mid ${a}\mid ${m}\land ${b}\mid ${m}\right\}`, shape: 'big', note: 'どちらも 0 ではないとき' }
    },
  },
  // ---- 微分・積分 ----
  {
    names: ['taylor'],
    counts: [4],
    open: ([f, x, a, n], sheet, latex) => {
      const k = fresh(sheet, latex, ['k', 'i', 'm'])
      const name = isName(f) && /^[a-zA-Z]$/.test(f) && f !== x ? f : fresh(sheet, latex, ['g', 'h', 'p'])
      const rows = name === f ? [] : [`${name}\\left(${x}\\right)=${f}`]
      return { latex: R`\sum_{${k}=0}^{${n}}\frac{${name}^{\left(${k}\right)}\left(${a}\right)}{${k}!}${a === '0' ? x : paren(minus(x, a))}^{${k}}`, shape: 'big', rows, note: `${f} が ${a} で ${n} 回微分できるとき` }
    },
  },
  {
    names: ['crit'],
    counts: [1],
    open: ([f], sheet) => {
      const args = formals(f, sheet) ?? cannot(`${f} の定義の行 ${f}(x)=… が見つかりません`)
      if (args.length === 1 && args[0] === 'x') return { latex: R`\left\{\left(x,${f}\left(x\right)\right)\mid ${f}'\left(x\right)=0\right\}`, shape: 'set', note: '微分できる所で' }
      if (args.length === 2 && args.join() === 'x,y') return { latex: R`\nabla ${f}\left(x,y\right)=\left(0,0\right)`, shape: 'set', note: '微分できる所で' }
      return cannot('f(x) か f(x,y) の関数で開けます')
    },
  },
  {
    names: ['fourier'],
    counts: [2],
    open: ([f, n], sheet, latex) => {
      if (!isName(f) || formals(f, sheet)?.length !== 1) cannot('f(x)=… と名前を付けた関数で開けます')
      const [c, d] = [fresh(sheet, latex, ['a', 'c', 'p']), fresh(sheet, latex, ['b', 'd', 'q'])]
      const [k, s] = [fresh(sheet, latex, ['n', 'k', 'm'], [c, d]), fresh(sheet, latex, ['t', 's', 'u'], [c, d])]
      const row = (name: string, wave: string) => R`${name}_{${k}}=\frac{1}{\pi}\int_{-\pi}^{\pi}${f}\left(${s}\right)${wave}\left(${k}${s}\right)\,d${s}`
      return { latex: R`\frac{${c}_{0}}{2}+\sum_{${k}=1}^{${n}}\left(${c}_{${k}}\cos\left(${k}x\right)+${d}_{${k}}\sin\left(${k}x\right)\right)`, shape: 'sum', rows: [row(c, R`\cos`), row(d, R`\sin`)], note: '周期 2π のとき' }
    },
  },
  {
    names: ['area'],
    counts: [1],
    open: ([d], sheet) => {
      if (!isName(d) || findCall(follow(d, sheet), ['hull', 'polar', 'act'])) cannot('D=\\{(x,y)\\mid …\\} のように、式で書いた平面の集合の名前で開けます')
      return { latex: R`\iint_{${d}}1\,dA`, shape: 'big' }
    },
  },
  {
    names: ['length'],
    counts: [1],
    open: ([c], sheet, latex) => {
      const body = inside(follow(c, sheet), R`\{`)
      const m = body && /^([\s\S]*?)\\mid([\s\S]*)$/.exec(body)
      const why = 'C=\\{(t,t^2)\\mid0\\le t\\le1\\} の形で書いた曲線で開けます'
      if (!m || pointSize(m[1], sheet) === null) return cannot(why)
      const range = /^\s*([^<]*?)\s*(?:\\le(?:q)?(?![A-Za-z])|<)\s*([a-z])\s*(?:\\le(?:q)?(?![A-Za-z])|<)\s*([^<]*?)\s*$/.exec(m[2]) ?? cannot(why)
      const curve = fresh(sheet, latex, [R`\gamma`, 'c', 'q'])
      return { latex: R`\int_{${range[1]}}^{${range[3]}}${norm(R`${curve}'\left(${range[2]}\right)`)}\,d${range[2]}`, shape: 'big', rows: [R`${curve}\left(${range[2]}\right)=${tidy(m[1])}`], note: '同じ所を 2 回通らないとき（通ると、積分は 2 回数える）' }
    },
  },
  // ---- 集合（数直線） ----
  { names: ['ub'], counts: [1], open: ([s], sheet, latex) => ({ ...bounds(s, sheet, latex, R`s\le b`), shape: 'set', note: '数直線の集合のとき' }) },
  { names: ['lb'], counts: [1], open: ([s], sheet, latex) => ({ ...bounds(s, sheet, latex, R`b\le s`), shape: 'set', note: '数直線の集合のとき' }) },
  { names: ['sup'], counts: [1], open: ([s], sheet, latex) => ({ latex: R`\min${bounds(s, sheet, latex, R`s\le b`).latex}`, shape: 'big', note: '上に有界で、空でないとき（上界の中の、いちばん小さい数）' }) },
  { names: ['inf'], counts: [1], open: ([s], sheet, latex) => ({ latex: R`\max${bounds(s, sheet, latex, R`b\le s`).latex}`, shape: 'big', note: '下に有界で、空でないとき（下界の中の、いちばん大きい数）' }) },
  // ---- くり返し・双曲幾何 ----
  {
    names: ['descent'],
    counts: [4],
    open: ([f, p, h, n], sheet, latex) => {
      if (!isName(f)) cannot('名前の付いた関数 f(x,y) で開けます')
      const q = fresh(sheet, latex, ['p', 'q', 'v'])
      const k = fresh(sheet, latex, ['n', 'k', 'm'])
      return { latex: R`\left\{${q}_{${k}}\mid ${k}\in\left\{0,\dots,${n}\right\}\right\}`, shape: 'set', rows: [`${q}_{0}=${p}`, R`${q}_{${k}+1}=${q}_{${k}}-${factor(h)}\nabla ${f}\left(${q}_{${k}}\right)`], note: '同じ点の列（点を結ぶ線は無い）' }
    },
  },
  {
    names: ['hdist'],
    counts: [2],
    open: ([p, q]) => {
      if ([p, q].some((z) => inside(z, '(') !== null && splitArgs(inside(z, '(') ?? '').length > 1)) cannot('複素数で書いた点 0.3+0.2i で開けます')
      return { latex: R`2\operatorname{artanh}\left|\frac{${minus(p, q)}}{1-\overline{${p}}${paren(q)}}\right|`, shape: 'product', note: 'ポアンカレ円板の中の 2 点' }
    },
  },
  {
    names: ['hcircle'],
    counts: [2],
    open: ([c, r], sheet, latex) => {
      if (inside(c, '(') !== null) cannot('複素数で書いた中心 0.3+0.2i で開けます')
      const z = fresh(sheet, latex, ['z', 'w', 'u'])
      return { latex: R`\left\{${z}\in\mathbb{C}\mid\operatorname{hdist}\left(${c},${z}\right)=${r}\right\}`, shape: 'set', note: '中心からの双曲距離が同じ点の全体' }
    },
  },
]

function foot(p: string, a: string, b: string): string {
  const [u, v] = [paren(minus(p, a)), paren(minus(b, a))]
  return R`${a}+\frac{${u}\cdot${v}}{${v}\cdot${v}}${v}`
}

function spread(arg: string, sheet: Sheet, latex: string): Piece {
  const l = named(arg, sheet, latex, 'L')
  const n = l.items.length
  const i = fresh(sheet, latex, ['i', 'k', 'm'])
  return { latex: R`\frac{1}{${n}}\sum_{${i}=1}^{${n}}\left(${l.name}_{${i}}-\operatorname{mean}\left(${l.name}\right)\right)^{2}`, shape: 'big', rows: l.rows, note: 'データの個数 n で割った分散（n − 1 で割る標本分散とは違う）' }
}

function bounds(arg: string, sheet: Sheet, latex: string, relation: string): { latex: string } {
  lineSet(arg, sheet)
  const s = fresh(sheet, latex, ['s', 'x', 'u'])
  const b = fresh(sheet, latex, ['b', 'c', 'm'])
  return { latex: R`\left\{${b}\in\mathbb{R}\mid\forall ${s}\in ${arg},\ ${relation.replace(/(?<![\\A-Za-z])[sb](?![A-Za-z])/g, (c) => (c === 's' ? s : b))}\right\}` }
}

/** 記号で書く命令（名前の無いもの）: A^+b・A^+・σ_min(A)・閉包・内部・境界 */
interface Sign {
  pattern: RegExp
  open: (m: RegExpExecArray, sheet: Sheet, latex: string) => { piece: Piece; to: number }
}

const NAME = R`[A-Za-z](?:_(?:\{\w+\}|\w))?`

/** 記号の後の名前か、かっこの中 */
function after(latex: string, at: number): { arg: string; to: number } {
  const got = readArgs(latex, at)
  return got && got.args.length === 1 ? { arg: got.args[0], to: got.to } : cannot('引数が読めません')
}

const SIGNS: readonly Sign[] = [
  {
    pattern: new RegExp(R`(${NAME})\^(?:\+|\{\s*\+\s*\})`),
    open: (m, sheet, latex) => {
      const a = m[1]
      const end = m.index + m[0].length
      const b = new RegExp(R`^\s*(?:(${NAME})|(\\begin\{[pb]matrix\}[^&]*?\\end\{[pb]matrix\}))`).exec(latex.slice(end))
      if (!b) return { piece: { latex: R`\left(${a}^{\mathsf{T}}${a}\right)^{-1}${a}^{\mathsf{T}}`, shape: 'product', note: `${a} の列が 1 次独立のとき、同じ行列` }, to: end }
      const [, n] = matrixSize(a, sheet) ?? cannot('行列の列の数が、行からは分かりません')
      const v = fresh(sheet, latex, ['v', 'u', 'w'])
      return {
        piece: { latex: R`\operatorname{argmin}_{${v}\in${real(n)}}${norm(`${a}${v}-${b[1] ?? b[2]}`)}`, shape: 'set', note: `${a} の列が 1 次独立のとき、ちょうど 1 点（ほかでは、いちばん小さくする点が 1 つに決まらず、A⁺b はその中の長さの最小のもの）` },
        to: end + b[0].length,
      }
    },
  },
  ...(['min', 'max'] as const).map((which): Sign => ({
    pattern: new RegExp(R`\\sigma_\{?\s*\\?(?:operatorname\{|mathrm\{|text\{)?${which}\}?\s*\}?`),
    open: (m, sheet, latex) => {
      const { arg, to } = after(latex, m.index + m[0].length)
      const v = fresh(sheet, latex, ['v', 'u', 'w'])
      return { piece: { latex: `\\${which}_{${norm(v)}=1}${norm(factor(arg) + v)}`, shape: 'big', note: '長さ 1 のベクトルを写した長さ' }, to }
    },
  })),
  {
    pattern: new RegExp(R`\\overline\s*(?:\{\s*(${NAME})\s*\}|(${NAME}))`),
    open: (m, sheet, latex) => ({ piece: nearby(m[1] ?? m[2], sheet, latex, 'closure'), to: m.index + m[0].length }),
  },
  {
    pattern: new RegExp(R`(${NAME})\^(?:\\circ|\{\s*\\circ\s*\})`),
    open: (m, sheet, latex) => ({ piece: nearby(m[1], sheet, latex, 'interior'), to: m.index + m[0].length }),
  },
  {
    pattern: new RegExp(R`\\partial\s*(${NAME})`),
    open: (m, sheet, latex) => ({ piece: nearby(m[1], sheet, latex, 'boundary'), to: m.index + m[0].length }),
  },
]

/** 近くの点で書いた、閉包・内部・境界（数直線） */
function nearby(set: string, sheet: Sheet, latex: string, which: 'closure' | 'interior' | 'boundary'): Piece {
  const value = follow(set, sheet)
  // 共役 \overline{z}・度 x^\circ・偏微分 \partial f は、集合の命令ではない
  if (!/^(?:\\left\s*)?(?:\[|\(|\\\{)|\\cup|\\cap|\\setminus|\\mathbb/.test(value)) throw new NotThis()
  lineSet(set, sheet)
  const [p, r, s, q] = [['p', 'c', 'v'], ['r', 'd', 'h'], ['s', 'u', 'k'], ['q', 'w', 'm']].map((c) => fresh(sheet, latex, c))
  const close = (v: string) => R`\left|${v}-${p}\right|<${r}`
  const meets = R`\exists ${s}\in ${set},\ ${close(s)}`
  const body = {
    closure: R`\forall ${r}>0,\ ${meets}`,
    interior: R`\exists ${r}>0,\ \forall ${q}\in\mathbb{R},\ \left(${close(q)}\Rightarrow ${q}\in ${set}\right)`,
    boundary: R`\forall ${r}>0,\ \left(${meets}\right)\land\left(\exists ${q}\in\mathbb{R},\ ${q}\notin ${set}\land ${close(q)}\right)`,
  }[which]
  return { latex: R`\left\{${p}\in\mathbb{R}\mid ${body}\right\}`, shape: 'set', note: '数直線の集合のとき' }
}

/** 形は似ているが、この命令ではない（ほかの決まりを試す） */
class NotThis extends Error {}

export type OpenResult = Opened | { problem: string }

/**
 * 行 `latex` の、初めの短い名前の命令を、定義に書き替えたもの。開ける命令が無ければ null。
 * 命令はあるが開けないとき（大きさが分からないなど）は、その理由
 */
export function openDefinition(latex: string, sheet: Sheet): OpenResult | null {
  type Hit = { at: number; run: () => Opened }
  const hits: Hit[] = []
  const finish = (call: { from: number; to: number; args: string[] }, piece: Piece): Opened => ({ latex: putBack(latex, call, piece), rows: piece.rows ?? [], note: piece.note ?? '' })
  for (const rule of RULES) {
    const call = findCall(latex, rule.names)
    if (!call || !rule.counts.includes(call.args.length) || call.args.some((a) => a === '')) continue
    hits.push({ at: call.from, run: () => finish(call, rule.open(call.args, sheet, latex)) })
  }
  for (const sign of SIGNS) {
    const m = sign.pattern.exec(latex)
    if (m) hits.push({ at: m.index, run: () => { const { piece, to } = sign.open(m, sheet, latex); return finish({ from: m.index, to, args: [] }, piece) } })
  }
  // 初めに出てくるものだけを開く。外側の命令は内側より前にある
  for (const hit of hits.sort((a, b) => a.at - b.at)) {
    try {
      return hit.run()
    } catch (e) {
      if (e instanceof NotThis) continue
      if (e instanceof CannotOpen) return { problem: e.message }
      throw e
    }
  }
  return null
}

/** 定義の行 `P=[…]`・`f(x)=…` などを飛ばさずに、押せるかだけを軽く見る（打つたびに呼ぶ） */
export const mayOpen = (latex: string): boolean => /\\(?:operatorname|mathrm)\s*\{|\\(?:gcd|sup|inf|sigma|overline|partial)(?![A-Za-z])|\^(?:\+|\{\s*\+|\\circ|\{\s*\\circ)/.test(latex)

// ---------------------------------------------------------------------------
// 対の表
// ---------------------------------------------------------------------------

const TALL = R`A=\begin{pmatrix}1&0\\1&1\\1&2\end{pmatrix};;b=\begin{pmatrix}1\\2\\4\end{pmatrix}`
const TALL2 = R`M=\begin{pmatrix}1&1\\1&-1\\0&2\end{pmatrix};;c=\begin{pmatrix}2\\0\\3\end{pmatrix}`
const SHEAR = R`A=\begin{pmatrix}2&1\\0&1\end{pmatrix}`
const FLIP = R`C=\begin{pmatrix}3&0\\0&-1\end{pmatrix}`
const DATA = 'L=[1,2,4,7]'
const DATA2 = 'M=[5,-1,5]'
const THREE = 'P=[(0,1),(1,2),(2,4)]'
const VALLEY = 'f(x,y)=x^2+2y^2'
const LOW = 0.5 / Math.hypot(1, 0.12)
const ROOT5 = Math.sqrt(5)

export const PAIRS: readonly DefinitionPair[] = [
  // ---- 行列 ----
  {
    name: 'pinv', call: R`\operatorname{pinv}(A)`, definition: R`(A^{\mathsf T}A)^{-1}A^{\mathsf T}`, what: '擬似逆行列', when: 'A の列が 1 次独立', by: '値', state: '通る',
    examples: [
      { rows: TALL, short: R`\operatorname{pinv}\left(A\right)b`, want: [5 / 6, 3 / 2], wrong: R`A^{\mathsf T}b` },
      { rows: TALL2, short: R`\operatorname{pinv}\left(M\right)c`, want: [1, 4 / 3], wrong: R`\left(M^{\mathsf T}M\right)M^{\mathsf T}c` },
    ],
  },
  {
    name: 'A⁺b', call: R`A^{+}b`, definition: R`\operatorname{argmin}_{v\in\mathbb R^2}\lVert Av-b\rVert`, what: '最小二乗解', when: 'A の列が 1 次独立（ほかでは、最小にする点の中で長さが最小のもの）', by: '値', state: '通る',
    examples: [
      { rows: TALL, short: 'A^{+}b', want: [5 / 6, 3 / 2], wrong: R`\operatorname{argmin}_{v\in\mathbb{R}^{2}}\left\lVert Av+b\right\rVert` },
      { rows: TALL2, short: 'M^+c', want: [1, 4 / 3], wrong: R`\operatorname{argmin}_{v\in\mathbb{R}^{2}}\left\lVert Mv-2c\right\rVert` },
    ],
  },
  {
    name: 'cond', call: R`\operatorname{cond}(A)`, definition: R`\frac{\max_{\lVert v\rVert=1}\lVert Av\rVert}{\min_{\lVert v\rVert=1}\lVert Av\rVert}`, what: '条件数', when: 'A に逆行列がある', by: '値', state: '通る',
    why: '積 (sup‖Av‖)(sup‖A⁻¹v‖) でも同じ。sup の後ろは積の終わりまで掛かるので、2 つを括弧で囲む',
    examples: [
      { rows: SHEAR, short: R`\operatorname{cond}\left(A\right)`, want: [(3 + ROOT5) / 2], wrong: R`\max_{\left\lVert v\right\rVert=1}\left\lVert Av\right\rVert` },
      { rows: FLIP, short: R`\operatorname{cond}\left(C\right)+1`, want: [4], wrong: R`\frac{\min_{\left\lVert v\right\rVert=1}\left\lVert Cv\right\rVert}{\max_{\left\lVert v\right\rVert=1}\left\lVert Cv\right\rVert}+1` },
    ],
  },
  {
    name: 'σ_min', call: R`\sigma_{\min}(A)`, definition: R`\min_{\lVert v\rVert=1}\lVert Av\rVert`, what: '最小の特異値', by: '値', state: '通る',
    examples: [
      { rows: SHEAR, short: R`\sigma_{\min}\left(A\right)`, want: [Math.sqrt(3 - ROOT5)], wrong: R`\max_{\left\lVert v\right\rVert=1}\left\lVert Av\right\rVert` },
      { rows: FLIP, short: R`\sigma_{\min}\left(C\right)`, want: [1], wrong: R`\min_{\left\lVert v\right\rVert=2}\left\lVert Cv\right\rVert` },
    ],
  },
  {
    name: 'σ_max', call: R`\sigma_{\max}(A)`, definition: R`\max_{\lVert v\rVert=1}\lVert Av\rVert`, what: '最大の特異値（行列の ‖A‖）', by: '値', state: '通る',
    examples: [
      { rows: SHEAR, short: R`\sigma_{\max}\left(A\right)`, want: [Math.sqrt(3 + ROOT5)], wrong: R`\min_{\left\lVert v\right\rVert=1}\left\lVert Av\right\rVert` },
      { rows: `${FLIP};;v=(1,2)`, short: R`\sigma_{\max}\left(C\right)`, want: [3], wrong: R`\left\lVert Cv\right\rVert` },
    ],
  },
  {
    name: 'tr', call: R`\operatorname{tr}(A)`, definition: R`\sum_{i=1}^{n}A_{ii}`, what: '対角成分の和', by: '値', state: '通る',
    examples: [
      { rows: R`A=\begin{pmatrix}2&7\\5&1\end{pmatrix}`, short: R`\operatorname{tr}\left(A\right)`, want: [3], wrong: 'A_{1,2}+A_{2,1}' },
      { rows: R`B=\begin{pmatrix}1&2&3\\4&5&6\\7&8&10\end{pmatrix};;i=2`, short: R`2\operatorname{tr}B`, want: [32], wrong: R`2\sum_{k=1}^{2}B_{kk}` },
    ],
  },
  {
    name: 'rank', call: R`\operatorname{rank}A`, definition: R`\dim\operatorname{Im}A`, what: '階数', by: '値', state: '通る',
    examples: [
      { rows: R`A=\begin{pmatrix}1&2&3\\2&4&6\end{pmatrix}`, short: R`\operatorname{rank}A`, want: [1], wrong: R`\dim\ker A` },
      { rows: R`B=\begin{pmatrix}1&2&3\\4&5&6\\7&8&9\end{pmatrix}`, short: R`\operatorname{rank}\left(B\right)`, want: [2], wrong: R`\dim\ker B` },
    ],
  },
  {
    name: 'eig', call: R`\operatorname{eig}A`, definition: R`\{\lambda\in\mathbb R\mid\det(A-\lambda I)=0\}`, what: '固有値', when: '固有値が実数', by: '文', state: '通る',
    why: '命令は固有空間の直線を描き、定義の行は値を数直線に描くので、図は違う。値を文で比べる',
    examples: [
      { rows: R`A=\begin{pmatrix}5&1\\0&7\end{pmatrix}`, short: R`\operatorname{eig}A`, long: R`\left\{\lambda\in\mathbb{R}\mid\det\left(A-\lambda I\right)=0\right\}`, want: ['5', '7'], wrong: R`\left\{\lambda\in\mathbb{R}\mid\det\left(A-\lambda I\right)=1\right\}` },
      { rows: R`B=\begin{pmatrix}5&2\\2&8\end{pmatrix}`, short: R`\operatorname{eig}B`, long: R`\left\{x\in\mathbb{R}\mid\exists v\in\mathbb{R}^{2},\ v\ne0\land Bv=xv\right\}`, want: ['4', '9'], wrong: R`\left\{x\in\mathbb{R}\mid\det\left(B-xI\right)=36\right\}` },
    ],
  },
  { name: 'gramschmidt', call: R`\operatorname{gramschmidt}(u,v)`, definition: R`e_1=\frac u{\lVert u\rVert},\ w=v-(v\cdot e_1)e_1,\ e_2=\frac w{\lVert w\rVert}`, what: '直交化', when: 'u・v が 1 次独立', by: '点', state: '通る',
    examples: [
      { short: R`\operatorname{gramschmidt}\left(\left(3,4\right),\left(1,2\right)\right)`, long: R`u=\left(3,4\right);;v=\left(1,2\right);;e_1=\frac{u}{\left\lVert u\right\rVert};;w=v-\left(v\cdot e_1\right)e_1;;\frac{w}{\left\lVert w\right\rVert}`, want: [[-0.8, 0.6]], out: [[0.8, 0.6]], near: 1e-6, wrong: R`u=\left(3,4\right);;v=\left(1,2\right);;w=v-u;;\frac{w}{\left\lVert w\right\rVert}` },
    ],
  },
  // ---- 図形 ----
  {
    name: 'mid', call: R`\operatorname{mid}(A,B)`, definition: R`\frac{A+B}{2}`, what: '中点', by: '値', state: '通る',
    examples: [
      { rows: 'A=(1,0);;B=(5,2)', short: R`\operatorname{mid}\left(A,B\right)`, want: [3, 1], wrong: R`A+\frac{B}{2}` },
      { short: R`\operatorname{mid}\left(\left(0,0\right),\left(4,2\right)\right)`, want: [2, 1], wrong: R`\left(0,0\right)+\left(4,2\right)` },
      { rows: 'P=(1,2,3);;Q=(3,0,1);;C=(1,0,0)', short: R`2\operatorname{mid}\left(P,Q\right)+C`, want: [5, 2, 4], wrong: R`2\left(\frac{P+Q}{2}+C\right)` },
    ],
  },
  {
    name: 'centroid', call: R`\operatorname{centroid}(A,B,C)`, definition: R`\frac{A+B+C}{3}`, what: '重心', by: '値', state: '通る',
    examples: [
      { rows: 'A=(0,0);;B=(4,0);;C=(0,3)', short: R`\operatorname{centroid}\left(A,B,C\right)`, want: [4 / 3, 1], wrong: R`\frac{A+B+C}{2}` },
      { rows: 'P=(1,1);;Q=(4,-2);;S=(-2,7)', short: R`\operatorname{centroid}\left(P,Q,S\right)`, want: [1, 2], wrong: R`\frac{P+Q}{2}` },
    ],
  },
  {
    name: 'divide', call: R`\operatorname{divide}(A,B,m,n)`, definition: R`\frac{nA+mB}{m+n}`, what: '内分点', by: '値', state: '通る',
    examples: [
      { rows: 'A=(0,0);;B=(4,1)', short: R`\operatorname{divide}\left(A,B,1,3\right)`, want: [1, 0.25], wrong: R`\frac{1A+3B}{1+3}` },
      { rows: 'P=(1,2);;Q=(6,-3);;m=3;;n=2', short: R`\operatorname{divide}\left(P,Q,m,n\right)`, want: [4, -1], wrong: R`\frac{mP+nQ}{m+n}` },
    ],
  },
  {
    name: 'dist', call: R`\operatorname{dist}(A,B)`, definition: R`\lVert A-B\rVert`, what: '距離', by: '値', state: '通る',
    examples: [
      { rows: 'A=(1,1);;B=(5,4)', short: R`\operatorname{dist}\left(A,B\right)`, want: [5], wrong: R`\left\lVert A+B\right\rVert` },
      { rows: 'P=(1,2,3);;Q=(3,0,2)', short: R`\operatorname{dist}\left(P,Q\right)^2`, want: [9], wrong: R`\left\lVert P-Q\right\rVert` },
    ],
  },
  {
    name: 'dist（集合）', call: R`\operatorname{dist}(A,B)\ (A,B\text{ は集合})`, definition: R`\inf\{\lVert a-b\rVert\mid a\in A,\ b\in B\}`, what: '集合どうしの距離', when: '区間・多角形・円板など（README の「集合と関数の量」）', by: '値', state: '通る',
    examples: [
      { rows: R`A=\left\{\left(x,y\right)\mid x^2+y^2\le1\right\};;B=\left\{\left(x,y\right)\mid\left(x-3\right)^2+\left(y-4\right)^2\le4\right\}`, short: R`\operatorname{dist}\left(A,B\right)`, long: R`\inf\left\{\left\lVert a-b\right\rVert\mid a\in A,b\in B\right\}`, want: [2], wrong: R`\operatorname{diam}\left(A\right)+3` },
      { rows: R`A=\left\{x\mid0\le x\le1\right\};;B=\left\{x\mid3\le x\le4\right\}`, short: R`\operatorname{dist}\left(A,B\right)`, long: R`\inf\left\{\left|a-b\right|\mid a\in A,b\in B\right\}`, want: [2], wrong: R`\sup\left\{\left|a-b\right|\mid a\in A,b\in B\right\}` },
    ],
  },
  {
    name: 'diam', call: R`\operatorname{diam}(A)`, definition: R`\sup\{\lVert p-q\rVert\mid p,q\in A\}`, what: '集合の直径', when: '数直線・平面の集合、直積、有限集合、球', by: '値', state: '通る',
    examples: [
      { rows: R`A=\left\{\left(x,y\right)\mid0\le x\le3,0\le y\le4\right\}`, short: R`\operatorname{diam}\left(A\right)`, long: R`\sup\left\{\left\lVert p-q\right\rVert\mid p,q\in A\right\}`, want: [5], wrong: '3+4' },
      { rows: R`D=\left\{\left(x,y\right)\mid\frac{x^2}{9}+y^2<1\right\}`, short: R`\operatorname{diam}\left(D\right)`, long: R`\sup\left\{\left\lVert p-q\right\rVert\mid p,q\in D\right\}`, want: [6], wrong: '2' },
    ],
  },
  {
    name: 'osc', call: R`\operatorname{osc}_{x\in A}f(x)`, definition: R`\sup_{x\in A}f(x)-\inf_{x\in A}f(x)`, what: '振れ幅', by: '値', state: '通る',
    examples: [
      { rows: 'f(x)=x^2-2x', short: R`\operatorname{osc}_{x\in\left[0,3\right]}f\left(x\right)`, long: R`\sup_{x\in\left[0,3\right]}f\left(x\right)-\inf_{x\in\left[0,3\right]}f\left(x\right)`, want: [4], wrong: R`f\left(3\right)-f\left(0\right)` },
    ],
  },
  {
    name: 'supp', call: R`\operatorname{supp}f`, definition: R`\overline{\{x\mid f(x)\ne0\}}`, what: '関数の台', by: '文', state: '通る',
    examples: [
      { rows: R`f(x)=\max\left(0,1-x^2\right)`, short: R`\operatorname{supp}f`, long: R`\overline{\left\{x\mid f\left(x\right)\ne0\right\}}`, want: ['[−1, 1]'], wrong: R`\left\{x\mid f\left(x\right)>\frac{1}{2}\right\}` },
    ],
  },
  {
    name: 'foot', call: R`\operatorname{foot}(P,A,B)`, definition: R`A+\frac{(P-A)\cdot(B-A)}{(B-A)\cdot(B-A)}(B-A)`, what: '垂線の足', when: 'A ≠ B', by: '値', state: '通る',
    examples: [
      { rows: 'A=(0,1);;B=(4,1);;P=(1,3)', short: R`\operatorname{foot}\left(P,A,B\right)`, want: [1, 1], wrong: R`\frac{P\cdot\left(B-A\right)}{\left(B-A\right)\cdot\left(B-A\right)}\left(B-A\right)` },
      { rows: 'C=(1,1);;D=(3,3);;Q=(3,1)', short: R`\operatorname{foot}\left(Q,C,D\right)`, want: [2, 2], wrong: R`C+\frac{\left(Q-C\right)\cdot\left(D-C\right)}{\left\lVert D-C\right\rVert}\left(D-C\right)` },
    ],
  },
  {
    name: 'reflect', call: R`\operatorname{reflect}(P,A,B)`, definition: R`2F-P\ (F\text{ は垂線の足})`, what: '直線での折り返し', when: 'A ≠ B', by: '値', state: '通る',
    examples: [
      { rows: 'A=(0,1);;B=(4,1);;P=(1,3)', short: R`\operatorname{reflect}\left(P,A,B\right)`, want: [1, -1], wrong: '(1,1)-P' },
      { rows: 'C=(1,1);;D=(3,3);;Q=(3,1)', short: R`\operatorname{reflect}\left(Q,C,D\right)`, want: [1, 3], wrong: '2C-Q' },
    ],
  },
  {
    name: 'rotate', call: R`\operatorname{rotate}(P,A,\theta)`, definition: R`A+\begin{pmatrix}\cos\theta&-\sin\theta\\\sin\theta&\cos\theta\end{pmatrix}(P-A)`, what: '回転', by: '値', state: '通る',
    examples: [
      { rows: 'A=(1,0);;P=(3,1)', short: R`\operatorname{rotate}\left(P,A,\frac{\pi}{2}\right)`, want: [0, 2], wrong: R`A+\begin{pmatrix}0&1\\-1&0\end{pmatrix}\left(P-A\right)` },
      { rows: 'C=(0,0);;Q=(2,0)', short: R`\operatorname{rotate}\left(Q,C,\frac{\pi}{3}\right)`, want: [1, Math.sqrt(3)], wrong: R`C+\begin{pmatrix}\cos\frac{\pi}{3}&\sin\frac{\pi}{3}\\-\sin\frac{\pi}{3}&\cos\frac{\pi}{3}\end{pmatrix}\left(Q-C\right)` },
    ],
  },
  {
    name: 'meet', call: R`\operatorname{meet}(A,B,C,D)`, definition: R`A+\frac{(C-A)\cdot J(D-C)}{(B-A)\cdot J(D-C)}(B-A),\ J=\begin{pmatrix}0&-1\\1&0\end{pmatrix}`, what: '2 直線の交点', when: '平行でない', by: '値', state: '通る',
    examples: [
      { rows: 'A=(0,0);;B=(6,3);;C=(0,3);;D=(3,0)', short: R`\operatorname{meet}\left(A,B,C,D\right)`, want: [2, 1], wrong: R`\frac{A+B}{2}` },
      { rows: 'P=(0,1);;Q=(1,2);;U=(0,5);;V=(1,4)', short: R`\operatorname{meet}\left(P,Q,U,V\right)`, want: [2, 3], wrong: R`\frac{P+U}{2}` },
    ],
  },
  {
    name: 'incenter', call: R`\operatorname{incenter}(A,B,C)`, definition: R`\frac{\lVert B-C\rVert A+\lVert C-A\rVert B+\lVert A-B\rVert C}{\lVert B-C\rVert+\lVert C-A\rVert+\lVert A-B\rVert}`, what: '内心', when: '3 点が一直線に並ばない', by: '値', state: '通る',
    examples: [
      { rows: 'A=(0,0);;B=(4,0);;C=(0,3)', short: R`\operatorname{incenter}\left(A,B,C\right)`, want: [1, 1], wrong: R`\frac{A+B+C}{3}` },
      { rows: 'P=(0,0);;Q=(5,0);;S=(0,12)', short: R`\operatorname{incenter}\left(P,Q,S\right)`, want: [2, 2], wrong: R`\frac{\left\lVert P-Q\right\rVert P+\left\lVert Q-S\right\rVert Q+\left\lVert S-P\right\rVert S}{\left\lVert P-Q\right\rVert+\left\lVert Q-S\right\rVert+\left\lVert S-P\right\rVert}` },
    ],
  },
  {
    name: 'circumcenter', call: R`\operatorname{circumcenter}(A,B,C)`, definition: R`\{p\in\mathbb R^2\mid\lVert p-A\rVert=\lVert p-B\rVert=\lVert p-C\rVert\}`, what: '外心', when: '3 点が一直線に並ばない', by: '値', state: '通る',
    examples: [
      { rows: 'A=(0,0);;B=(4,0);;C=(0,3)', short: R`\operatorname{circumcenter}\left(A,B,C\right)`, want: [2, 1.5], wrong: R`\frac{A+B+C}{3}` },
      { rows: 'P=(1,0);;Q=(-1,0);;S=(0,1)', short: R`\operatorname{circumcenter}\left(P,Q,S\right)`, want: [0, 0], wrong: R`\frac{P+Q+S}{3}` },
    ],
  },
  {
    name: 'orthocenter', call: R`\operatorname{orthocenter}(A,B,C)`, definition: R`\{p\in\mathbb R^2\mid(p-A)\cdot(B-C)=0\land(p-B)\cdot(C-A)=0\}`, what: '垂心', when: '3 点が一直線に並ばない', by: '値', state: '通る',
    examples: [
      { rows: 'A=(0,0);;B=(4,1);;C=(1,3)', short: R`\operatorname{orthocenter}\left(A,B,C\right)`, want: [14 / 11, 21 / 11], wrong: R`\left\{p\in\mathbb{R}^{2}\mid\left(p-A\right)\cdot\left(A-C\right)=0\land\left(p-B\right)\cdot\left(C-A\right)=1\right\}` },
      { rows: 'P=(0,0);;Q=(4,0);;S=(0,3)', short: R`\operatorname{orthocenter}\left(P,Q,S\right)`, want: [0, 0], wrong: R`\frac{Q+S}{2}` },
    ],
  },
  // ---- 点の並び・データ ----
  {
    name: 'interp', call: R`\operatorname{interp}(P)`, definition: R`\sum_iY_i\prod_{j\ne i}\frac{x-X_j}{X_i-X_j}`, what: '点を全部通る多項式', when: '横の値が全部違う', by: '値', state: '通る',
    examples: [
      { rows: THREE, short: R`f(x)=\operatorname{interp}\left(P\right);;f(0.5)`, want: [1.375], wrong: R`f(x)=\operatorname{fit}\left(P,ax+b\right);;f(0.5)` },
      { rows: 'X=(1,1);;Q=[(-1,1),(0,0),(2,4)]', short: R`g(x)=\operatorname{interp}\left(Q\right)+1;;g(3)`, want: [10], wrong: R`g(x)=\operatorname{interp}\left(Q\right);;g(3)` },
    ],
  },
  {
    name: 'fit', call: R`\operatorname{fit}(P,ax+b)`, definition: R`\operatorname{argmin}_{(a,b)\in\mathbb R^2}\sum_i(aX_i+b-Y_i)^2`, what: '最小二乗の直線', when: '横の値が全部は同じでない', by: '値', state: '通る',
    examples: [
      { rows: THREE, short: R`f(x)=\operatorname{fit}\left(P,ax+b\right);;f(0.5)`, want: [19 / 12], wrong: R`f(x)=\operatorname{interp}\left(P\right);;f(0.5)` },
      // (0,1), (1,2), (3,2): a = 2/7, b = 9/7
      { rows: 'Q=[(0,1),(1,2),(3,2)]', short: R`h(x)=\operatorname{fit}\left(Q,mx+k\right);;h(7)`, want: [23 / 7], wrong: R`h(x)=\operatorname{fit}\left(Q,mx+0\right);;h(7)` },
      // a をスライダーで決めてあると、b だけを決める: b = 5/3 − 2·4/3 = −1
      { rows: 'a=2;;Q=[(0,1),(1,2),(3,2)]', short: R`h(x)=\operatorname{fit}\left(Q,ax+b\right);;h(1)`, want: [1], wrong: R`h(x)=\operatorname{fit}\left(Q,mx+k\right);;h(1)` },
    ],
  },
  {
    name: 'spline', call: R`\operatorname{spline}(P)`, definition: R`S''(x_1)=0,\ S''(x_2)=m,\ S''(x_3)=0,\ m=\frac{6}{2(h_1+h_2)}\left(\frac{y_3-y_2}{h_2}-\frac{y_2-y_1}{h_1}\right)`, what: '3 次スプライン', when: '端で S″ = 0（自然なスプライン）', by: '値', state: '通る',
    why: '3 点の場合の式で比べる。4 点からは S″ の連立方程式になるので、「定義を開く」には無い',
    examples: [
      { rows: 'P=[(0,0),(1,2),(3,1)]', short: R`\operatorname{spline}\left(P\right)\left(2\right)`, long: R`\frac{-2.5\left(3-2\right)^3}{6\cdot2}+\left(\frac{2}{2}+\frac{2.5\cdot2}{6}\right)\left(3-2\right)+\frac{1}{2}\left(2-1\right)`, want: [2.125], wrong: R`\operatorname{interp}\left(P\right)\left(2\right)` },
      { rows: 'P=[(0,0),(1,2),(3,1)]', short: R`\operatorname{spline}\left(P\right)\left(0.5\right)`, long: R`\frac{-2.5\cdot0.5^3}{6}+\left(2+\frac{2.5}{6}\right)\cdot0.5`, want: [1.15625], wrong: '1' },
    ],
  },
  {
    name: 'bezier', call: R`\operatorname{bezier}(P)`, definition: R`\left\{\sum_{k=0}^{n}\binom nkt^k(1-t)^{n-k}P_{k+1}\mid0\le t\le1\right\}`, what: 'ベジエ曲線', by: '点', state: '通る',
    examples: [
      { rows: 'P=[(0,0),(1,2),(3,1)]', short: R`\operatorname{bezier}\left(P\right)`, want: [[0, 0], [1.25, 1.25], [3, 1]], out: [[1, 2], [2, 1]], near: 0.03, wrong: R`\left\{\left(1-s\right)P_1+sP_3\mid0\le s\le1\right\}` },
      { rows: 'Q=[(0,0),(0,3),(3,3),(3,0)]', short: R`\operatorname{bezier}\left(Q\right)`, want: [[0, 0], [1.5, 2.25], [3, 0]], out: [[1.5, 3], [0, 3]], near: 0.03, wrong: R`\left\{\left(1-s\right)Q_1+sQ_4\mid0\le s\le1\right\}` },
    ],
  },
  {
    name: 'hull', call: R`\operatorname{hull}(P)`, definition: R`\{\sum_it_iP_i\mid t_i\ge0,\ \sum_it_i=1\}`, what: '凸包', by: '点', state: '通る',
    why: '定義の行は「近似」と付く。開けるのは 3 点まで（重みの文字を 3 つ以上動かす集合は、まだ遅い）',
    examples: [
      { rows: 'P=[(0,0),(1,2),(3,1)]', short: R`\operatorname{hull}\left(P\right)`, want: [[0, 0], [1, 2], [3, 1]], out: [[3, 2], [0, 1]], near: 0.05, wrong: R`\left\{\left(1-s\right)P_1+sP_2\mid0\le s\le1\right\}` },
      { rows: 'Q=[(-1,0),(2,0),(0,3)]', short: R`\operatorname{hull}\left(Q\right)`, want: [[-1, 0], [2, 0], [0, 3]], out: [[2, 3], [-1, 3]], near: 0.05, wrong: R`\left\{sQ_2+uQ_3\mid0\le s,\ 0\le u,\ s+u\le1\right\}` },
    ],
  },
  {
    name: 'mean', call: R`\operatorname{mean}(L)`, definition: R`\frac1n\sum_iL_i`, what: '平均', by: '値', state: '通る',
    examples: [
      { rows: DATA, short: R`\operatorname{mean}\left(L\right)`, want: [3.5], wrong: R`\frac{1}{3}\sum_{i=1}^{4}L_i` },
      { rows: `${DATA2};;i=3`, short: R`2\operatorname{mean}\left(M\right)`, want: [6], wrong: R`2\sum_{k=1}^{3}M_k` },
    ],
  },
  {
    name: 'var', call: R`\operatorname{var}(L)`, definition: R`\frac1n\sum_i(L_i-\operatorname{mean}(L))^2`, what: '分散', by: '値', state: '通る', why: '個数 n で割る（n − 1 で割る標本分散ではない）',
    examples: [
      { rows: DATA, short: R`\operatorname{var}\left(L\right)`, want: [5.25], wrong: R`\frac{1}{3}\sum_{i=1}^{4}\left(L_i-\operatorname{mean}\left(L\right)\right)^2` },
      { rows: DATA2, short: R`\operatorname{var}\left(M\right)`, want: [8], wrong: R`\frac{1}{2}\sum_{i=1}^{3}\left(M_i-\operatorname{mean}\left(M\right)\right)^2` },
    ],
  },
  {
    name: 'std', call: R`\operatorname{std}(L)`, definition: R`\sqrt{\frac1n\sum_i(L_i-\operatorname{mean}(L))^2}`, what: '標準偏差', by: '値', state: '通る',
    examples: [
      { rows: DATA, short: R`\operatorname{std}\left(L\right)`, want: [Math.sqrt(5.25)], wrong: R`\sqrt{\frac{1}{3}\sum_{i=1}^{4}\left(L_i-3.5\right)^2}` },
      { rows: DATA2, short: R`\operatorname{std}\left(M\right)^2`, want: [8], wrong: R`\operatorname{std}\left(M\right)` },
    ],
  },
  {
    name: 'ecdf', call: R`\operatorname{ecdf}(L,x)`, definition: R`\frac1n\sum_i\mathbf1_{(-\infty,x]}(L_i)`, what: '経験分布', by: '値', state: '通る',
    examples: [
      { rows: DATA, short: R`\operatorname{ecdf}\left(L,2\right)`, want: [0.5], wrong: R`\frac{1}{4}\sum_{i=1}^{4}\mathbf{1}_{\left(-\infty,2\right)}\left(L_i\right)` },
      { rows: `${DATA2};;c=5`, short: R`1-\operatorname{ecdf}\left(M,c\right)`, want: [0], wrong: R`1-\frac{1}{3}\sum_{i=1}^{3}\mathbf{1}_{\left(-\infty,c\right)}\left(M_i\right)` },
    ],
  },
  {
    name: 'median', call: R`\operatorname{median}(L)`, definition: R`\frac{\min\{t\mid\frac1n\sum\mathbf1_{(-\infty,t]}(L_i)\ge\frac12\}+\max\{t\mid\frac1n\sum\mathbf1_{[t,\infty)}(L_i)\ge\frac12\}}{2}`, what: '中央値', by: '値', state: '通る',
    examples: [
      { rows: DATA, short: R`\operatorname{median}\left(L\right)`, want: [3], wrong: R`\min\left\{t\in\mathbb{R}\mid\operatorname{ecdf}\left(L,t\right)\ge\frac{1}{2}\right\}` },
      { rows: DATA2, short: R`\operatorname{median}\left(M\right)`, want: [5], wrong: R`\operatorname{mean}\left(M\right)` },
    ],
  },
  {
    name: 'quantile', call: R`\operatorname{quantile}(L,p)`, definition: R`L_k+(h-k)(L_{k+1}-L_k),\ h=1+(n-1)p,\ k=\lfloor h\rfloor`, what: '分位（L は小さい順）', by: '値', state: '通る',
    when: '並べたデータの間を 1 次式でつなぐ決め方',
    why: R`教科書によって決め方が違う。$\min\{t\mid F(t)\ge p\}$（下側の分位）は、データの中の値を取る（[1,2,4,7] の 1/2 は、命令が 3、下側の分位が 2）。違うときは、行の説明に両方を出す`,
    examples: [
      { rows: DATA, short: R`\operatorname{quantile}\left(L,\frac{1}{2}\right)`, long: R`L_2+\left(1+3\cdot\frac{1}{2}-2\right)\left(L_3-L_2\right)`, want: [3], wrong: R`\min\left\{t\in\mathbb{R}\mid\operatorname{ecdf}\left(L,t\right)\ge\frac{1}{2}\right\}` },
      { rows: DATA, short: R`2\operatorname{quantile}\left(L,\frac{3}{4}\right)`, long: R`2\left(L_3+\left(1+3\cdot\frac{3}{4}-3\right)\left(L_4-L_3\right)\right)`, want: [9.5], wrong: '2L_3' },
    ],
  },
  {
    name: 'iqr', call: R`\operatorname{iqr}(L)`, definition: R`\operatorname{quantile}(L,\frac34)-\operatorname{quantile}(L,\frac14)`, what: '四分位範囲', by: '値', state: '通る', why: '分位の決め方は quantile のもの',
    examples: [
      { rows: DATA, short: R`\operatorname{iqr}\left(L\right)`, want: [3], wrong: R`\operatorname{quantile}\left(L,\frac{1}{2}\right)-\operatorname{quantile}\left(L,\frac{1}{4}\right)` },
      { rows: DATA2, short: R`2\operatorname{iqr}\left(M\right)`, want: [6], wrong: R`2\operatorname{quantile}\left(M,\frac{3}{4}\right)-\operatorname{quantile}\left(M,\frac{1}{4}\right)` },
    ],
  },
  // ---- 分割・確率の行列 ----
  {
    name: 'mesh', call: R`\operatorname{mesh}(\Delta)`, definition: R`\max_{1\le k\le n}(x_k-x_{k-1})`, what: '分割の幅', by: '値', state: '通る',
    examples: [
      { rows: R`\Delta=\operatorname{partition}\left(0,0.3,1\right)`, short: R`\operatorname{mesh}\left(\Delta\right)`, want: [0.7], wrong: R`\min_{1\le k\le2}\left(x_k-x_{k-1}\right)` },
      { rows: R`\Delta=\left[0,0.1,0.5,0.8\right]`, short: R`\operatorname{mesh}\left(\Delta\right)`, want: [0.4], wrong: 'x_3-x_0' },
      { rows: R`\Delta=\operatorname{partition}\left(\left[0,2\right],8\right)`, short: R`\operatorname{mesh}\left(\Delta\right)+1`, want: [1.25], wrong: 'x_8-x_0' },
    ],
  },
  {
    name: 'stationary', call: R`\operatorname{stationary}(P)`, definition: R`\lim_{n\to\infty}(1,0)P^n`, what: '定常分布', when: '1 つに決まり、同じ周期で回り続けない', by: '値', state: '通る',
    examples: [
      { rows: R`P=\begin{pmatrix}0.9&0.1\\0.5&0.5\end{pmatrix}`, short: R`\operatorname{stationary}\left(P\right)`, want: [5 / 6, 1 / 6], wrong: 'P(1,0)' },
      { rows: R`T=\begin{pmatrix}0.5&0.5&0\\0.25&0.5&0.25\\0&0.5&0.5\end{pmatrix}`, short: R`\operatorname{stationary}\left(T\right)`, want: [0.25, 0.5, 0.25], wrong: R`\left(\frac{1}{3},\frac{1}{3},\frac{1}{3}\right)` },
    ],
  },
  {
    name: 'absorb', call: R`\operatorname{absorb}(P)`, definition: R`\lim_{n\to\infty}(0,1,0)P^n`, what: '吸い込まれる確率', by: '値', state: '通る',
    when: '値は行列で、i 行 j 列が「i から始めて、j 番目の出られないかたまりに入る確率」。定義の行は、初めの状態を 1 つ決めた 1 行分',
    examples: [
      { rows: R`P=\begin{pmatrix}1&0&0\\0.5&0&0.5\\0&0&1\end{pmatrix};;B=\operatorname{absorb}\left(P\right)`, short: 'B_{2,1}', long: R`v=\lim_{n\to\infty}\left(0,1,0\right)P^{n};;v_1`, want: [0.5], wrong: R`v=\lim_{n\to\infty}\left(1,0,0\right)P^{n};;v_1` },
      { rows: R`P=\begin{pmatrix}1&0&0&0\\0.6&0&0.4&0\\0&0.6&0&0.4\\0&0&0&1\end{pmatrix};;B=\operatorname{absorb}\left(P\right)`, short: 'B_{2,2}', long: R`v=\lim_{n\to\infty}\left(0,1,0,0\right)P^{n};;v_4`, want: [4 / 19], wrong: R`v=\lim_{n\to\infty}\left(0,0,1,0\right)P^{n};;v_4` },
    ],
  },
  {
    name: 'absorbtime', call: R`\operatorname{absorbtime}(P)`, definition: R`(I-Q)^{-1}\begin{pmatrix}1\\1\end{pmatrix}`, what: '吸い込まれるまでの平均の歩数', when: 'Q は、出入りのある状態だけの行と列', by: '値', state: '通る',
    why: 'Q を選び出すのに、どの状態が吸い込むかを見る必要があるので、「定義を開く」には無い',
    examples: [
      { rows: R`P=\begin{pmatrix}1&0&0\\0.5&0&0.5\\0&0.5&0.5\end{pmatrix}`, short: R`\operatorname{absorbtime}\left(P\right)\cdot\left(0,1,0\right)`, long: R`Q=\begin{pmatrix}0&0.5\\0.5&0.5\end{pmatrix};;\left(\left(I-Q\right)^{-1}\begin{pmatrix}1\\1\end{pmatrix}\right)\cdot\left(1,0\right)`, want: [4], wrong: R`Q=\begin{pmatrix}0&0.5\\0.5&0.5\end{pmatrix};;\left(\left(I+Q\right)^{-1}\begin{pmatrix}1\\1\end{pmatrix}\right)\cdot\left(1,0\right)` },
      { rows: R`P=\begin{pmatrix}1&0&0\\0.5&0&0.5\\0&0.5&0.5\end{pmatrix}`, short: R`\operatorname{absorbtime}\left(P\right)\cdot\left(0,0,1\right)`, long: R`Q=\begin{pmatrix}0&0.5\\0.5&0.5\end{pmatrix};;\left(\sum_{n=0}^{\infty}Q^{n}\begin{pmatrix}1\\1\end{pmatrix}\right)\cdot\left(0,1\right)`, want: [6], wrong: R`Q=\begin{pmatrix}0&0.5\\0.5&0.5\end{pmatrix};;\left(\sum_{n=1}^{\infty}Q^{n}\begin{pmatrix}1\\1\end{pmatrix}\right)\cdot\left(0,1\right)` },
    ],
  },
  // ---- 整数 ----
  {
    name: 'totient', call: R`\operatorname{totient}(n)`, definition: R`\#\{k\in\{1,\dots,n\}\mid\gcd(k,n)=1\}`, what: 'オイラーの φ 関数', when: 'n は正の整数', by: '値', state: '通る',
    examples: [
      { short: R`\operatorname{totient}\left(12\right)`, want: [4], wrong: R`\#\left\{k\in\left\{1,\dots,12\right\}\mid\gcd\left(k,12\right)\ne1\right\}` },
      { rows: 'n=30;;k=2', short: R`\operatorname{totient}\left(n\right)+k`, want: [10], wrong: R`\operatorname{totient}\left(n+1\right)+k` },
    ],
  },
  // 数論の関数（文書 36 の RG3）
  {
    name: 'moebius', call: R`\operatorname{moebius}(n)`, definition: R`\sum_{1\le k\le n,\ \gcd(k,n)=1}\cos\frac{2\pi k}{n}`, what: 'メビウスの μ 関数', when: 'n は正の整数', by: '値', state: '通る',
    examples: [
      { short: R`\operatorname{moebius}\left(30\right)`, want: [-1], wrong: R`\sum_{1\le k\le30,\gcd\left(k,30\right)=1}\sin\frac{2\pi k}{30}` },
      { rows: 'n=12;;k=5', short: R`\operatorname{moebius}\left(n\right)+k`, want: [5], wrong: R`\operatorname{moebius}\left(n-1\right)+k` },
    ],
  },
  {
    name: 'mangoldt', call: R`\operatorname{mangoldt}(n)`, definition: R`-\sum_{d\mid n}\mu(d)\ln d`, what: 'フォン・マンゴルト関数 Λ', when: 'n は正の整数', by: '値', state: '通る',
    why: '「定義を開く」には無い（右辺が μ を使うので、開いても短くならない）',
    examples: [
      { short: R`\operatorname{mangoldt}\left(8\right)`, long: R`-\sum_{d\mid8}\operatorname{moebius}\left(d\right)\ln d`, want: [Math.LN2], wrong: R`\sum_{d\mid8}\operatorname{moebius}\left(d\right)\ln d` },
      { short: R`\operatorname{mangoldt}\left(12\right)`, long: R`-\sum_{d\mid12}\operatorname{moebius}\left(d\right)\ln d`, want: [0], wrong: R`-\sum_{d\mid6}\ln d` },
    ],
  },
  {
    name: 'divisorSigma', call: R`\operatorname{divisorSigma}(k,n)`, definition: R`\sum_{d\mid n}d^k`, what: '約数の k 乗の和', when: 'n は正の整数', by: '値', state: '通る',
    examples: [
      { short: R`\operatorname{divisorSigma}\left(2,12\right)`, want: [210], wrong: R`\sum_{d\mid12}d` },
      { rows: 'n=28', short: R`\operatorname{divisorSigma}\left(1,n\right)-n`, want: [28], wrong: R`\operatorname{divisorSigma}\left(0,n\right)-n` },
    ],
  },
  {
    name: 'primeomega', call: R`\operatorname{primeomega}(n)`, definition: R`\sum_{p\mid n}1`, what: '異なる素因数の個数 ω', when: 'n は正の整数。p は素数', by: '値', state: '通る',
    examples: [
      { short: R`\operatorname{primeomega}\left(60\right)`, want: [3], wrong: R`\sum_{d\mid60}1` },
      { rows: 'n=8', short: R`\operatorname{primeomega}\left(n\right)`, want: [1], wrong: R`\operatorname{primebigomega}\left(n\right)` },
    ],
  },
  {
    name: 'primebigomega', call: R`\operatorname{primebigomega}(n)`, definition: R`\sum_{p\mid n}\max\{j\in\mathbb N\mid p^j\mid n\}`, what: '重複を込めた素因数の個数 Ω', when: 'n は正の整数。p は素数', by: '値', state: '通る',
    why: '「定義を開く」には無い（素数ごとの重複度は、数を書いた例で比べる）',
    examples: [
      { short: R`\operatorname{primebigomega}\left(60\right)`, long: R`\sum_{j=1}^{5}\sum_{q=2}^{60}\operatorname{isprime}\left(q\right)\left(\left\lfloor\frac{60}{q^{j}}\right\rfloor-\left\lfloor\frac{59}{q^{j}}\right\rfloor\right)`, want: [4], wrong: R`\sum_{p\mid60}1` },
      { short: R`\operatorname{primebigomega}\left(72\right)`, long: R`\sum_{j=1}^{6}\sum_{q=2}^{72}\operatorname{isprime}\left(q\right)\left(\left\lfloor\frac{72}{q^{j}}\right\rfloor-\left\lfloor\frac{71}{q^{j}}\right\rfloor\right)`, want: [5], wrong: R`\sum_{j=1}^{2}\sum_{q=2}^{72}\operatorname{isprime}\left(q\right)\left(\left\lfloor\frac{72}{q^{j}}\right\rfloor-\left\lfloor\frac{71}{q^{j}}\right\rfloor\right)` },
    ],
  },
  {
    name: 'primepi', call: R`\pi_{\mathbb P}(x)`, definition: R`\sum_{p\le x}1`, what: 'x 以下の素数の個数', when: 'p は素数', by: '値', state: '通る',
    examples: [
      { short: R`\operatorname{primepi}\left(100\right)`, want: [25], wrong: R`\sum_{p\le100}p` },
      { rows: 'c=30.5', short: R`\operatorname{primepi}\left(c\right)`, want: [10], wrong: R`\operatorname{primepi}\left(c+1\right)` },
    ],
  },
  {
    name: 'legendreSymbol', call: R`\left(\frac ap\right)_{\mathrm L}`, definition: R`\#\{x\in\{1,\dots,p\}\mid p\mid x^2-a\}-1`, what: 'ルジャンドルの記号', when: 'p は奇素数', by: '値', state: '通る',
    why: '「定義を開く」には無い（法が奇素数かを、行からは確かめられない）',
    examples: [
      { short: R`\operatorname{legendreSymbol}\left(3,7\right)`, long: R`\#\left\{k\in\left\{1,\dots,7\right\}\mid7\mid k^2-3\right\}-1`, want: [-1], wrong: R`\#\left\{k\in\left\{1,\dots,7\right\}\mid7\mid k^2-4\right\}-1` },
      { short: R`\operatorname{legendreSymbol}\left(2,17\right)`, long: R`\#\left\{k\in\left\{1,\dots,17\right\}\mid17\mid k^2-2\right\}-1`, want: [1], wrong: R`\#\left\{k\in\left\{1,\dots,17\right\}\mid17\mid k^2-3\right\}-1` },
    ],
  },
  {
    name: 'jacobiSymbol', call: R`\left(\frac an\right)_{\mathrm J}`, definition: R`\prod_i\left(\frac a{p_i}\right)\quad(n=\prod_ip_i)`, what: 'ヤコビの記号', when: 'n は正の奇数', by: '値', state: '通る',
    why: '「定義を開く」には無い（n の素因数分解は、数を書いた例で比べる）',
    examples: [
      { short: R`\operatorname{jacobiSymbol}\left(2,15\right)`, long: R`\operatorname{legendreSymbol}\left(2,3\right)\operatorname{legendreSymbol}\left(2,5\right)`, want: [1], wrong: R`\operatorname{legendreSymbol}\left(2,3\right)` },
      { short: R`\operatorname{jacobiSymbol}\left(7,45\right)`, long: R`\operatorname{legendreSymbol}\left(7,3\right)^2\operatorname{legendreSymbol}\left(7,5\right)`, want: [-1], wrong: R`\operatorname{legendreSymbol}\left(7,3\right)\operatorname{legendreSymbol}\left(7,3\right)` },
    ],
  },
  {
    name: 'modinv', call: R`\operatorname{modinv}(a,m)`, definition: R`\min\{k\in\mathbb N\mid ak\bmod m=1\}`, what: '合同式の逆元', when: 'a と m が互いに素', by: '値', state: '通る',
    examples: [
      { short: R`\operatorname{modinv}\left(3,7\right)`, want: [5], wrong: R`\min\left\{k\in\mathbb{N}\mid 3k\bmod7=2\right\}` },
      { rows: 'k=7', short: R`2\operatorname{modinv}\left(k,20\right)+1`, want: [7], wrong: R`2\min\left\{n\in\mathbb{N}\mid kn\bmod20=2\right\}+1` },
    ],
  },
  {
    name: 'stirling', call: R`\operatorname{stirling}(n,k)`, definition: R`\frac1{k!}\sum_{j=0}^{k}(-1)^j\binom kj(k-j)^n`, what: '第 2 種スターリング数', by: '値', state: '通る',
    examples: [
      { short: R`\operatorname{stirling}\left(4,2\right)`, want: [7], wrong: R`\sum_{j=0}^{2}\left(-1\right)^{j}\binom{2}{j}\left(2-j\right)^{4}` },
      { rows: 'n=5;;k=3', short: R`\operatorname{stirling}\left(n,k\right)`, want: [25], wrong: R`\frac{1}{k!}\sum_{j=0}^{k}\binom{k}{j}\left(k-j\right)^{n}` },
    ],
  },
  {
    name: 'gcd', call: R`\gcd(a,b)`, definition: R`\max\{d\in\mathbb N\mid d\mid a\land d\mid b\}`, what: '最大公約数', by: '値', state: '通る',
    examples: [
      { short: R`\gcd\left(12,18\right)`, want: [6], wrong: R`\min\left\{d\in\mathbb{N}\mid d\mid12\land d\mid18\right\}` },
      { rows: 'n=20;;d=4', short: R`\gcd\left(n,15\right)\cdot d`, want: [20], wrong: R`\max\left\{k\in\mathbb{N}\mid k\mid n\right\}\cdot d` },
    ],
  },
  {
    name: 'lcm', call: R`\operatorname{lcm}(a,b)`, definition: R`\min\{m\in\mathbb N\mid a\mid m\land b\mid m\}`, what: '最小公倍数', by: '値', state: '通る',
    examples: [
      { short: R`\operatorname{lcm}\left(4,6\right)`, want: [12], wrong: R`\min\left\{m\in\mathbb{N}\mid4\mid m\lor6\mid m\right\}` },
      { rows: 'm=9', short: R`\operatorname{lcm}\left(m,6\right)-1`, want: [17], wrong: R`\min\left\{k\in\mathbb{N}\mid m\mid k\right\}-1` },
    ],
  },
  // ---- 微分・積分 ----
  {
    name: 'taylor', call: R`\operatorname{taylor}(f,x,a,n)`, definition: R`\sum_{k=0}^{n}\frac{f^{(k)}(a)}{k!}(x-a)^k`, what: 'テイラー多項式', by: '値', state: '通る',
    examples: [
      { rows: R`f(x)=\sin x`, short: R`T(x)=\operatorname{taylor}\left(f,x,0,5\right);;T(1)`, want: [1 - 1 / 6 + 1 / 120], wrong: R`T(x)=\sum_{k=0}^{3}\frac{f^{(k)}(0)}{k!}x^k;;T(1)` },
      { short: R`T(x)=\operatorname{taylor}\left(e^{x},x,1,3\right);;T(2)`, want: [Math.E * (2.5 + 1 / 6)], wrong: R`T(x)=\sum_{k=0}^{3}\frac{e}{k!}x^k;;T(2)` },
    ],
  },
  {
    name: 'crit', call: R`\operatorname{crit}f`, definition: R`\{(x,f(x))\mid f'(x)=0\},\ \nabla f(x,y)=(0,0)`, what: '停留点', by: '点', state: '通る', why: '命令は表示範囲の中だけを探し、極大・極小も書く',
    examples: [
      { rows: 'f(x)=x^3-3x', short: R`\operatorname{crit}f`, want: [[-1, 2], [1, -2]], out: [[0, 0]], near: 1e-5, wrong: R`\left\{\left(x,f\left(x\right)\right)\mid f\left(x\right)=0\right\}` },
      { rows: 'g(x,y)=x^2+y^2-2x', short: R`\operatorname{crit}g`, want: [[1, 0]], out: [[0, 0]], near: 1e-5, wrong: R`g\left(x,y\right)=0` },
    ],
  },
  {
    name: 'area', call: R`\operatorname{area}(D)`, definition: R`\iint_D1\,dA`, what: '面積', by: '値', state: '通る',
    examples: [
      { rows: R`D=\left\{\left(x,y\right)\mid x^2+y^2\le1\right\}`, short: R`\operatorname{area}\left(D\right)`, want: [Math.PI], wrong: R`\iint_{D}x\,dA` },
      { rows: R`E=\left\{\left(x,y\right)\mid0\le x\le2,0\le y\le x\right\}`, short: R`\operatorname{area}\left(E\right)`, want: [2], wrong: R`\iint_{E}x\,dA` },
    ],
  },
  {
    name: 'length', call: R`\operatorname{length}(C)`, definition: R`\int_a^b\lVert\gamma'(t)\rVert\,dt`, what: '曲線の長さ', when: '同じ所を 2 回通らない', by: '値', state: '通る',
    examples: [
      { rows: R`C=\left\{\left(t,t^2\right)\mid0\le t\le1\right\}`, short: R`\operatorname{length}\left(C\right)`, want: [ROOT5 / 2 + Math.asinh(2) / 4], wrong: R`\left\lVert\left(1,1\right)\right\rVert` },
      { rows: R`K=\left\{\left(s,s^{\frac32}\right)\mid0\le s\le4\right\}`, short: R`\operatorname{length}\left(K\right)`, want: [(8 / 27) * (10 ** 1.5 - 1)], wrong: R`\int_{0}^{4}\sqrt{s}\,ds` },
    ],
  },
  // ---- 集合（数直線） ----
  {
    name: 'ub', call: R`\operatorname{ub}(S)`, definition: R`\{b\in\mathbb R\mid\forall s\in S,\ s\le b\}`, what: '上界の全体', by: '図', state: '通る',
    examples: [
      { rows: 'S=[0,1]', short: R`\operatorname{ub}\left(S\right)`, want: [], wrong: R`\left\{b\in\mathbb{R}\mid\forall s\in S,\ s<b\right\}` },
      { rows: 'T=(-2,3)', short: R`\operatorname{ub}\left(T\right)`, want: [], wrong: R`\left\{b\in\mathbb{R}\mid\exists s\in T,\ s\le b\right\}` },
    ],
  },
  {
    name: 'lb', call: R`\operatorname{lb}(S)`, definition: R`\{b\in\mathbb R\mid\forall s\in S,\ b\le s\}`, what: '下界の全体', by: '図', state: '通る',
    examples: [
      { rows: 'S=[0,1]', short: R`\operatorname{lb}\left(S\right)`, want: [], wrong: R`\left\{b\in\mathbb{R}\mid\forall s\in S,\ b<s\right\}` },
      { rows: 'T=(-2,3)', short: R`\operatorname{lb}\left(T\right)`, want: [], wrong: R`\left\{b\in\mathbb{R}\mid\forall s\in T,\ s\le b\right\}` },
    ],
  },
  {
    name: 'sup', call: R`\sup S`, definition: R`\min\{b\in\mathbb R\mid\forall s\in S,\ s\le b\}`, what: '上限', when: '空でなく、上に有界', by: '値', state: '通る',
    examples: [
      { rows: R`S=[0,1)\cup\{2\}`, short: R`\sup S`, want: [2], wrong: R`\sup\left[0,1\right)` },
      { rows: R`T=\{x\mid x^2<2\}`, short: R`\sup T+1`, want: [Math.SQRT2 + 1], wrong: R`\min\left\{b\in\mathbb{R}\mid\forall s\in T,\ s^2\le b\right\}+1` },
    ],
  },
  {
    name: 'inf', call: R`\inf S`, definition: R`\max\{b\in\mathbb R\mid\forall s\in S,\ b\le s\}`, what: '下限', when: '空でなく、下に有界', by: '値', state: '通る',
    examples: [
      { rows: 'S=(1,3]', short: R`\inf S`, want: [1], wrong: R`\min\left\{b\in\mathbb{R}\mid\forall s\in S,\ s\le b\right\}` },
      { rows: R`T=\{x\mid x^2\le4\}`, short: R`2\inf T`, want: [-4], wrong: R`2\sup T` },
    ],
  },
  {
    name: '閉包', call: R`\overline S`, definition: R`\{p\in\mathbb R\mid\forall r>0,\ \exists s\in S,\ \lvert s-p\rvert<r\}`, what: '閉包', by: '図', state: '通る',
    examples: [
      { rows: 'S=[0,1)', short: R`\overline{S}`, want: [], wrong: 'S' },
      { rows: R`T=(0,1)\cup\{2\}`, short: R`\overline{T}`, want: [], wrong: R`\left\{p\in\mathbb{R}\mid\exists r>0,\ \forall q\in\mathbb{R},\ \left(\left|q-p\right|<r\Rightarrow q\in T\right)\right\}` },
    ],
  },
  {
    name: '内部', call: R`S^\circ`, definition: R`\{p\in\mathbb R\mid\exists r>0,\ \forall q\in\mathbb R,\ (\lvert q-p\rvert<r\Rightarrow q\in S)\}`, what: '内部', by: '図', state: '通る',
    examples: [
      { rows: R`S=[0,1)\cup\{2\}`, short: R`S^{\circ}`, want: [], wrong: 'S' },
      { rows: 'T=[-1,3]', short: R`T^\circ`, want: [], wrong: R`\overline{T}` },
    ],
  },
  {
    name: '境界', call: R`\partial S`, definition: R`\{p\in\mathbb R\mid\forall r>0,\ (\exists s\in S,\ \lvert s-p\rvert<r)\land(\exists q\in\mathbb R,\ q\notin S\land\lvert q-p\rvert<r)\}`, what: '境界', by: '図', state: '通る',
    examples: [
      { rows: R`S=[0,1)\cup\{2\}`, short: R`\partial S`, want: [], wrong: R`\overline{S}` },
      { rows: 'T=(-1,3)', short: R`\partial T`, want: [], wrong: R`\left\{-1\right\}` },
    ],
  },
  // ---- くり返し・級数 ----
  {
    name: 'descent', call: R`\operatorname{descent}(f,p,h,n)`, definition: R`p_{n+1}=p_n-h\nabla f(p_n)`, what: '勾配降下', by: '点', state: '通る',
    examples: [
      { rows: VALLEY, short: R`\operatorname{descent}\left(f,\left(1,1\right),0.1,10\right)`, want: [[1, 1], [0.8, 0.6], [0.8 ** 10, 0.6 ** 10]], out: [[1.2, 1.4], [0.8 ** 11, 0.6 ** 11]], near: 1e-6, wrong: R`q_0=(1,1);;q_{n+1}=q_n+0.1\nabla f(q_n);;\left\{q_n\mid n\in\left\{0,\dots,10\right\}\right\}` },
      { rows: 'g(x,y)=x^2+y^2;;p=(0,0);;h=0.25', short: R`\operatorname{descent}\left(g,\left(2,0\right),h,3\right)`, want: [[2, 0], [1, 0], [0.25, 0]], out: [[0.125, 0]], near: 1e-6, wrong: R`q_0=(2,0);;q_{n+1}=q_n-0.1\nabla g(q_n);;\left\{q_n\mid n\in\left\{0,\dots,3\right\}\right\}` },
    ],
  },
  {
    name: 'cobweb', call: R`\operatorname{cobweb}(a_0,N)`, definition: R`\{(a_n,a_{n+1})\mid n\in\{0,\dots,N-1\}\}`, what: 'クモの巣図', by: '点', state: '通る', why: '定義の行は角の点だけ（階段の線は無い）',
    examples: [
      { rows: 'a_0=0.2;;a_{n+1}=2.5a_n(1-a_n)', short: R`\operatorname{cobweb}\left(a_0,10\right)`, long: R`\left\{\left(a_n,a_{n+1}\right)\mid n\in\left\{0,\dots,9\right\}\right\}`, want: [[0.2, 0.4], [0.4, 0.6]], out: [[0.4, 0.2]], near: 1e-6, wrong: R`\left\{\left(a_{n+1},a_n\right)\mid n\in\left\{0,\dots,9\right\}\right\}` },
    ],
  },
  {
    name: 'orbit', call: R`\operatorname{orbit}(A,p,N)`, definition: R`\{A^np\mid n\in\{0,\dots,N\}\}`, what: '軌道', by: '点', state: '通る', tests: 'orbits_and_series_of_matrices',
    examples: [
      { rows: R`A=\begin{pmatrix}0&-1\\1&0\end{pmatrix}`, short: R`\operatorname{orbit}\left(A,\left(1,0\right),3\right)`, long: R`\left\{A^n\left(1,0\right)\mid n\in\left\{0,\dots,3\right\}\right\}`, want: [[1, 0], [0, 1], [-1, 0], [0, -1]], out: [[1, 1]], near: 1e-6, wrong: R`\left\{A^n\left(1,0\right)\mid n\in\left\{0,\dots,2\right\}\right\}` },
    ],
  },
  {
    name: 'locus', call: R`\operatorname{locus}(M,s,a,b)`, definition: R`\{M\mid a\le s\le b\}`, what: '軌跡', by: '点', state: '通る', why: 'M の行に s が隠れているので、定義の行には M の式を書く。「定義を開く」には無い',
    examples: [
      { rows: R`s=1;;M=\left(\cos s,\sin s\right)`, short: R`\operatorname{locus}\left(M,s,0,2\pi\right)`, long: R`\left\{\left(\cos s,\sin s\right)\mid0\le s\le2\pi\right\}`, want: [[0, 1], [-1, 0], [0, -1]], out: [[0, 0]], near: 0.02, wrong: R`\left\{\left(\cos s,\sin s\right)\mid0\le s\le\pi\right\}` },
    ],
  },
  {
    name: 'envelope', call: R`\operatorname{envelope}(F,a)`, definition: R`\{(x,y)\mid\exists a\in\mathbb R,\ (F=0\land\tfrac{\partial F}{\partial a}=0)\}`, what: '包絡線', by: '点', state: '通る',
    examples: [
      { short: R`\operatorname{envelope}\left(y=2ax-a^2,a\right)`, long: R`\left\{\left(x,y\right)\mid\exists a\in\mathbb{R},\ \left(y=2ax-a^2\land0=\frac{\partial}{\partial a}\left(2ax-a^2\right)\right)\right\}`, want: [[0, 0], [1, 1], [-1, 1]], out: [[0, 1], [1, 0]], near: 0.05, wrong: R`\left\{\left(x,y\right)\mid\exists a\in\mathbb{R},\ \left(y=2ax-a^2\land a=1\right)\right\}` },
    ],
  },
  {
    name: 'fourier', call: R`\operatorname{fourier}(f,N)`, definition: R`\frac{a_0}2+\sum_{n=1}^{N}(a_n\cos nx+b_n\sin nx)`, what: 'フーリエ級数の部分和', when: '周期 2π', by: '値', state: '通る', why: '命令の係数は等間隔の標本から求めるので、10⁻⁷ ほどずれる',
    examples: [
      { rows: 'f(x)=x^2', short: R`S(x)=\operatorname{fourier}\left(f,3\right);;S(1)`, want: [Math.PI ** 2 / 3 - 4 * Math.cos(1) + Math.cos(2) - (4 / 9) * Math.cos(3)], near: 1e-6, wrong: R`S(x)=\operatorname{fourier}\left(f,2\right);;S(1)` },
      { rows: 'g(x)=x;;c=1', short: R`S(x)=\operatorname{fourier}\left(g,2\right);;S(1)`, want: [2 * Math.sin(1) - Math.sin(2)], near: 1e-3, wrong: R`S(x)=\operatorname{fourier}\left(g,1\right);;S(1)` },
    ],
  },
  {
    name: 'ifs', call: R`\operatorname{ifs}(f,g,h,n)`, definition: R`S_{n+1}=f(S_n)\cup g(S_n)\cup h(S_n)`, what: '縮小写像の図形', by: '点', state: '通る',
    examples: [
      { rows: R`f(x,y)=\left(\frac{x}{2},\frac{y}{2}\right);;g(x,y)=\left(\frac{x+1}{2},\frac{y}{2}\right);;h(x,y)=\left(\frac{x}{2},\frac{y+1}{2}\right)`, short: R`\operatorname{ifs}\left(f,g,h,3\right)`, long: R`S_0=\left\{\left(0,0\right)\right\};;S_{n+1}=f\left(S_n\right)\cup g\left(S_n\right)\cup h\left(S_n\right);;S_3`, want: [[0, 0], [0.875, 0], [0.25, 0.5]], out: [[0.5, 0.5]], near: 1e-6, wrong: R`S_0=\left\{\left(0,0\right)\right\};;S_{n+1}=f\left(S_n\right)\cup g\left(S_n\right)\cup h\left(S_n\right);;S_2` },
    ],
  },
  // ---- 双曲幾何 ----
  {
    name: 'hdist', call: R`\operatorname{hdist}(p,q)`, definition: R`2\operatorname{artanh}\left|\frac{p-q}{1-\overline pq}\right|`, what: '双曲距離', when: 'ポアンカレ円板の中', by: '値', state: '通る',
    examples: [
      { short: R`\operatorname{hdist}\left(0,0.5\right)`, want: [Math.log(3)], wrong: R`\operatorname{artanh}0.5` },
      { short: R`\operatorname{hdist}\left(0.3,0.4i\right)`, want: [Math.log((1 + LOW) / (1 - LOW))], wrong: R`2\operatorname{artanh}\left|0.3-0.4i\right|` },
    ],
  },
  {
    name: 'hcircle', call: R`\operatorname{hcircle}(c,r)`, definition: R`\{z\in\mathbb C\mid\operatorname{hdist}(c,z)=r\}`, what: '双曲円', by: '点', state: '通る',
    examples: [
      // 実軸の上の 2 点は tanh(½) だけ動かした所: (0.3 ± t)/(1 ± 0.3t)
      { short: R`\operatorname{hcircle}\left(0.3,1\right)`, want: [[(0.3 + Math.tanh(0.5)) / (1 + 0.3 * Math.tanh(0.5)), 0], [(0.3 - Math.tanh(0.5)) / (1 - 0.3 * Math.tanh(0.5)), 0]], out: [[0.3, 0], [0.3 + Math.tanh(0.5), 0]], near: 0.03, wrong: R`\left\{z\in\mathbb{C}\mid\left|z-0.3\right|=\tanh\frac{1}{2}\right\}` },
      { rows: 'z=1', short: R`\operatorname{hcircle}\left(0,2\right)`, want: [[Math.tanh(1), 0], [0, -Math.tanh(1)]], out: [[0, 0]], near: 0.03, wrong: R`\left\{w\in\mathbb{C}\mid\operatorname{hdist}\left(0,w\right)=1\right\}` },
    ],
  },
  // ---- 定義の対を、ほかのテストで調べているもの ----
  { name: 'escape', call: R`\operatorname{escape}(z_0,N)`, definition: R`\{c\in\mathbb C\mid\forall n\in\mathbb N,\ \lvert z_n\rvert\le2\}`, what: '脱出時間', by: '所属', state: '通る', tests: 'escape_sets_by_definition', why: '定義の行は 60 項までで、遅い', examples: [] },
  { name: 'bifurcation', call: R`\operatorname{bifurcation}(f,a_0,p,q)`, definition: R`\{(x,a_n)\mid x\in[p,q],\ n\in\{100,\dots,200\}\}`, what: '分岐図', by: '点', state: '通る', tests: 'bifurcation_by_definition', examples: [] },
  { name: 'newton', call: R`\operatorname{newton}(f,N)`, definition: R`x_{n+1}=x_n-\frac{f(x_n)}{f'(x_n)}`, what: 'ニュートン法', by: '値', state: 'まだ', why: '命令は、平面の初めの点ごとに、どの根へ着くかを塗る図。定義の行は 1 つの初めの点の列なので、図どうしは比べられない（収束する値は手計算と合う）', examples: [] },
  { name: 'converge', call: R`\operatorname{converge}(z_0,N)`, definition: R`\lim_{n\to\infty}z_n`, what: '収束先で塗る', by: '図', state: 'まだ', why: 'newton と同じ。塗り分けを集合として書く形（どの根へ着くか）が、文の極限の判定に無い', examples: [] },
  { name: 'epicycles', call: R`\operatorname{epicycles}(\gamma(t),N,\tau)`, definition: R`c_n=\frac1{2\pi}\int_0^{2\pi}\gamma(t)e^{-int}\,dt`, what: '周転円', by: '図', state: 'まだ', why: '円と腕の図は、係数の和の曲線とは別の図。係数は fourier の対と同じ道', examples: [] },
  { name: 'amoeba', call: R`\operatorname{amoeba}(f)`, definition: R`\{(\ln\lvert z\rvert,\ln\lvert w\rvert)\mid(z,w)\in\mathbb C^2,\ f(z,w)=0\}`, what: '複素数の等式の、対数の像', by: '図', state: '通る', tests: 'definitions_draw_the_same_picture', examples: [] },
  { name: 'coamoeba', call: R`\operatorname{coamoeba}(f)`, definition: R`\{(\arg z,\arg w)\mid(z,w)\in\mathbb C^2,\ f(z,w)=0\}`, what: '複素数の等式の、偏角の像', by: '図', state: '通る', tests: 'definitions_draw_the_same_picture', examples: [] },
  { name: 'dominant', call: R`\operatorname{dominant}(f)`, definition: R`\max_j\left(\ln\lvert a_j\rvert+m_jx+n_jy\right)`, what: '最大の項の塗り分けと折れ線', by: '図', state: '通る', tests: 'max_row_has_the_same_creases', examples: [] },
  { name: 'termpolygon', call: R`\operatorname{termpolygon}(f,(z_0,w_0))`, definition: R`\left(0,\ a_1z_0^{m_1}w_0^{n_1},\ a_1z_0^{m_1}w_0^{n_1}+a_2z_0^{m_2}w_0^{n_2},\dots\right)`, what: '項の値をつないだ矢印', by: '図', state: '通る', tests: 'term_polygon_is_the_partial_sums', examples: [] },
  // ---- 図・道具だけで、まだ対にならないもの ----
  { name: 'voronoi', call: R`\operatorname{voronoi}(P)`, definition: R`\{p\mid\lVert p-P_1\rVert\le\lVert p-P_j\rVert\}`, what: 'ボロノイ図', by: '図', state: 'まだ', why: '定義の行は 1 つの点の領分だけを塗る領域で、命令は全部の境目の図。領分を 1 つ取り出す書き方が無い', examples: [] },
  { name: 'delaunay', call: R`\operatorname{delaunay}(P)`, definition: R`外接円の中に、ほかの点が無い三角形`, what: '三角形分割', by: '図', state: 'まだ', why: '3 点の組を動かして三角形を描く書き方が無い', examples: [] },
  { name: 'act', call: R`\operatorname{act}(S,f)`, definition: R`\bigcup_{n\in\mathbb Z}f^n(S)`, what: '図形を写像でくり返し写す', by: '所属', state: 'まだ', why: '定義の側（写した図形の和集合）は描けて所属も答えるが、命令の側に名前を付けて ∈ で使えない', examples: [] },
  { name: 'frame', call: R`\operatorname{frame}(\gamma,a)`, definition: R`T=\frac{\gamma'}{\lVert\gamma'\rVert},\ \kappa=\frac{\lVert T'\rVert}{\lVert\gamma'\rVert}`, what: '動く標構', by: '文', state: 'まだ', why: '曲率と円の中心は図の注に出るだけで、値として取り出せない（γ = (t, t²)、t = 1 の κ = 0.17889、中心 (−4, 3.5) は定義の行の値と合う）', examples: [] },
  { name: 'cells', call: R`\operatorname{cells}(S,h)`, definition: R`\{(i,j)\in\mathbb Z^2\mid\exists p\in S,\ \lfloor p_1/h\rfloor=i\land\lfloor p_2/h\rfloor=j\}`, what: 'マスで測る', by: '図', state: 'まだ', why: '床関数の入った ∃p の条件が読めない（「p について解けません」）', examples: [] },
  { name: 'spectrum', call: R`\operatorname{spectrum}(f)`, definition: R`2\left|\int_0^1f(x)e^{-2\pi ikx}\,dx\right|`, what: 'スペクトル', by: '文', state: 'まだ', why: '命令の山は図の注に出るだけ。定義の側も、値がちょうど 0 になる振動の積分は「確かめられません」と出て、値が無い番号がある', examples: [] },
  { name: 'table', call: R`\operatorname{table}(c,m,n)`, definition: R`\begin{pmatrix}c(1,1)&\cdots\\\vdots&\ddots\end{pmatrix}`, what: '番号の関数の表', by: '図', state: 'まだ', why: '命令は色のマス目、行列の行は列ベクトルの矢印で、図が違う。マス目の数を値として取り出せない', examples: [] },
  { name: 'lsystem', call: R`\operatorname{lsystem}(\dots)`, definition: '文字の置き換えの規則', what: 'L システム', by: '図', state: 'まだ', why: '文字列の置き換えを、数式の行で書く形が無い', examples: [] },
  { name: 'apollonius', call: R`\operatorname{apollonius}(n)`, definition: R`(k_1+k_2+k_3+k_4)^2=2(k_1^2+k_2^2+k_3^2+k_4^2)`, what: '接する円', by: '図', state: 'まだ', why: '曲がり具合の等式だけでは円の中心が決まらず、円の全部を 1 つの行で書けない', examples: [] },
  { name: 'tiling', call: R`\operatorname{tiling}(p,q)`, definition: '正 p 角形を辺で折り返した全部', what: '双曲の敷き詰め', by: '図', state: 'まだ', why: '折り返しの全部の和集合を書く行が、描けるほど速くない', examples: [] },
  { name: 'hline・hseg・hpolygon', call: R`\operatorname{hline}(p,q)`, definition: R`\{z\mid\operatorname{hdist}(p,z)+\operatorname{hdist}(z,q)=\operatorname{hdist}(p,q)\}`, what: '測地線', by: '図', state: 'まだ', why: '等号がぎりぎりでだけ成り立つ（左辺はいつも右辺以上）ので、線として見つけられない', examples: [] },
  { name: 'hangle', call: R`\operatorname{hangle}(a,b,c)`, definition: R`\left|\arg\frac{\varphi_b(c)}{\varphi_b(a)}\right|,\ \varphi_b(z)=\frac{z-b}{1-\overline bz}`, what: '双曲の角', by: '値', state: '通る',
    examples: [
      { short: R`\operatorname{hangle}\left(0.5,0,0.5i\right)`, long: R`\left|\arg\frac{0.5i}{0.5}\right|`, want: [Math.PI / 2], wrong: R`\left|\arg\frac{0.5}{0.5}\right|` },
      { short: R`\operatorname{hangle}\left(0.5,0.1,0.5i\right)`, long: R`\left|\arg\frac{\frac{0.5i-0.1}{1-0.1\cdot0.5i}}{\frac{0.5-0.1}{1-0.1\cdot0.5}}\right|`, want: [Math.PI - Math.atan(5) + Math.atan(0.05)], wrong: R`\left|\arg\frac{0.5i-0.1}{0.5-0.1}\right|` },
    ],
  },
  { name: 'weierstrass', call: R`\operatorname{weierstrass}(f,g)`, definition: R`\operatorname{Re}\int_0^z\left(\tfrac12f(1-g^2),\tfrac i2f(1+g^2),fg\right)d\zeta`, what: '極小曲面', by: '図', state: 'まだ', why: '上の端が動く複素の積分の曲面は、値を出さずに描かない', examples: [] },
  { name: 'tube', call: R`\operatorname{tube}(\gamma,r)`, definition: R`\{p\mid\exists t,\ \lVert p-\gamma(t)\rVert=r\}`, what: '管', by: '図', state: 'まだ', why: '「∃t の中の等式が t について解けません」と出る', examples: [] },
  {
    name: 'lk', call: R`\operatorname{lk}(\alpha,\beta)`, definition: R`\frac1{4\pi}\iint\frac{(\alpha-\beta)\cdot(\alpha'\times\beta')}{\lVert\alpha-\beta\rVert^3}\,ds\,dt`, what: '絡み数', by: '値', state: '通る',
    when: '式の中では、t が 0 から 2π まで動く閉じた曲線どうし（1 行にそれだけを書けば、範囲の欄で変えられる）',
    examples: [
      {
        rows: R`\alpha\left(t\right)=\left(\cos t,\sin t,0\right);;\beta\left(t\right)=\left(1+\cos t,0,\sin t\right)`, short: R`2\operatorname{lk}\left(\alpha,\beta\right)`,
        long: R`\frac{2}{4\pi}\int_0^{2\pi}\int_0^{2\pi}\frac{\left(\alpha\left(s\right)-\beta\left(t\right)\right)\cdot\left(\alpha'\left(s\right)\times\beta'\left(t\right)\right)}{\left\lVert\alpha\left(s\right)-\beta\left(t\right)\right\rVert^3}\,ds\,dt`,
        want: [-2], wrong: '0', near: 1e-4,
      },
    ],
  },
]

/** 例の、短い側の行（前の行も入れる。最後が見る行） */
export const shortRows = (e: Example): string[] => [...(e.rows ? e.rows.split(';;') : []), ...e.short.split(';;')]

/**
 * 例の、定義の側の行。`long` があればそれ、無ければ短い行を「定義を開く」で開いたもの（`T(x)=…;;T(1)` のように
 * 続きの行があるときは、初めの行を開く）
 */
export function definitionRows(e: Example): string[] {
  const before = e.rows ? e.rows.split(';;') : []
  if (e.long !== undefined) return [...before, ...e.long.split(';;')]
  const [row, ...rest] = e.short.split(';;')
  const got = openDefinition(row, sheetOf(before))
  if (!got || 'problem' in got) throw new Error(`${e.short}: ${got ? got.problem : '開ける命令が無い'}`)
  return [...before, ...got.rows, got.latex, ...rest]
}

/** 行の並びだけから作るシート（左辺の名前を、使われている名前にする） */
export function sheetOf(rows: readonly string[]): Sheet {
  const names = rows.flatMap((row) => {
    const m = /^\s*(\\?[A-Za-z]+(?:_\{?\w+\}?)?)\s*(?:\\left\s*)?[(=]/.exec(row)
    return m ? [m[1].replace(/[\\{}_]/g, '')] : []
  })
  return { rows, taken: new Set(names) }
}
