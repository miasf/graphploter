// 線形の系の平衡点の種類の文（文書 18 の PP6。core/src/linear_kind.rs の `LinearClass::text`）を出しうる行の、説明の高さを先に取る
// （文書 18 の区切りの決めごと 2）。種類で文の長さが違い、説明が 2 行 ⇄ 3 行に変わって下の行が動くので、
// 種類の文を一番長い種類の文に替えた「見えない写し」を同じ場所に重ね、説明の高さを写しの高さ以上にする（その幅で決まる）。

/** 説明の中の種類の文（「原点: 安定な渦状点（τ = −2、Δ = 5、固有値 −1 ± 2i）」・「平衡点: すべての点（行列が 0）」）。
 *  括弧の中に括弧（「（重解）」）が入るので、閉じ括弧の後が「 · 」か終わりの所までを取る */
const KIND_RE = /(?:原点|平衡点): .*?）(?= · |$)/

/** 値の長さの目安。τ・Δ はスライダーの書く桁（小数 2 桁）、固有値は num_text の小数 6 桁まで。どちらも絶対値が 10 未満の値で一番長い形。
 *  桁の多い値（τ = −12.345）では、この高さを超えて 1 行増えることがある */
const T = '−1.23'
const E = '−1.234567'
const I = '1.234567'

/** 種類ごとに一番長くなる文（「すべての点」は直線より短い）。名前・形は `LinearClass::text` と同じで、符号は種類で決まる所は合わせる */
export const LONGEST_KIND_TEXTS = [
  `原点: 不安定な渦状点（τ = ${T}、Δ = 1.23、固有値 ${E} ± ${I}i）`,
  `原点: 不安定な結節点（τ = ${T}、Δ = 1.23、固有値 ${E}, ${E}）`,
  `原点: 鞍点（τ = ${T}、Δ = ${T}、固有値 ${E}, ${E}）`,
  `原点: 不安定な退化した結節点（τ² = 4Δ の境目。τ = ${T}、Δ = 1.23、固有値 ${E}（重解））`,
  `原点: 渦心点（中心。τ = 0 の境目。τ = 0、Δ = 1.23、固有値 ±${I}i）`,
  `原点: 平衡点が原点を通る直線に並ぶ（Δ = 0 の境目。τ = ${T}、Δ = 0、固有値 ${T}, 0）`,
]

/** 説明の中の種類の文（無ければ undefined） */
export function kindText(info: string | undefined): string | undefined {
  return info ? KIND_RE.exec(info)?.[0] : undefined
}

/** 点・三角形などの数（「17,461 個の点」）を、写しでは 7 文字（「000,000」）までのばす。数が変わって折り返しが変わらないように */
function padCounts(s: string): string {
  return s.replace(/\d[\d,]*(?= 個)/g, (d) => (d.length >= 7 ? d : '0'.repeat(7 - d.length) + d))
}

/**
 * 説明の高さを取るための見えない写し。種類の文があれば、それを一番長い種類の文に替えたもの。
 * 種類の文が無くても、この式で前に出ていた（`seen`）なら、後ろに足したもの（パラメータで 1 次式でなくなったときも縮めない）。
 * どちらでもなければ undefined（写しを置かない）
 */
export function kindGhosts(info: string | undefined, seen: boolean): string[] | undefined {
  if (!info) return undefined
  const m = KIND_RE.exec(info)
  if (m) {
    const head = padCounts(info.slice(0, m.index))
    const tail = padCounts(info.slice(m.index + m[0].length))
    return LONGEST_KIND_TEXTS.map((k) => head + k + tail)
  }
  if (!seen) return undefined
  const ms = /^(.*?)( · \d+ ms.*)$/s.exec(info)
  const body = padCounts(ms ? ms[1] : info)
  return LONGEST_KIND_TEXTS.map((k) => `${body} · ${k}${ms ? padCounts(ms[2]) : ''}`)
}

/**
 * スライダーを使う群の行（文書 42 の ST5。core/src/groups.rs）の、説明の高さを取る写し。元の並び「剰余類 {1, 5, 9}（元 3 個）」・
 * 「左 {…}、右 {…}」はスライダーで長さが変わるので、元を 24 個並べた長さにする。元の並びの無い文は undefined
 */
export function groupGhosts(info: string | undefined, sliders: string[]): string[] | undefined {
  if (!info || sliders.length === 0) return undefined
  const ms = / · \d+ ms.*$/s.exec(info)?.[0] ?? ''
  const at = info.indexOf('{')
  const truth = TRUTH_RE.test(info)
  if (at < 0 && !truth) return undefined
  return [`${truth ? '成り立たない（偽）。左 ' : info.slice(0, at)}{${Array(24).fill('00').join(', ')}}（元 00 個）${ms}`]
}

/** 真偽の行の説明（core/src/judge.rs の `report`） */
const TRUTH_RE = /^(?:成り立つ（真）|成り立たない（偽）|真か偽か、|真偽は決められません|調べた \d+ 個の値では成り立つ|調べた点では成り立つ|見えている範囲では成り立つ)/

/** 値を近似で求めることのある記法。スライダーの値で「成り立つ（真）」⇄「…決められません」が替わる */
const APPROXIMATED = /\\(?:sup|inf|max|min|lim|limsup|liminf|sum|prod|i{1,3}nt|subseteq?|supseteq?)(?![a-zA-Z])|\\operatorname\{(?:sup|inf|max|min)\}/
/** 決められないときの、いちばん長い理由（core/src/claim/doubt.rs・claim/sets.rs） */
const UNDECIDED = '真か偽か、和・積の項が途中で変わる式で、足した番号までの値からの見積もりなので決められません'
const UNCOVERED = '調べた点では成り立つ（表示範囲の格子で確かめました。反例は見つからなかったが、すべての点で成り立つかは決められません）'

/**
 * スライダー `sliders` を使う真偽の行の、説明の高さを取る写し（文書 31 の LF8）。真と偽・例と反例の有る無しで、説明が 1 行 ⇄ 2 行に変わって
 * 下の行（動かしているスライダーも）が動くので、値と反例を長く書いた文の高さにする。真偽の行でないか、スライダーを使わなければ undefined
 */
export function truthGhosts(info: string | undefined, sliders: string[], latex = ''): string[] | undefined {
  if (!info || sliders.length === 0 || !TRUTH_RE.test(info)) return undefined
  const ms = / · \d+ ms.*$/s.exec(info)?.[0] ?? ''
  const closed = closedGhosts(info, sliders, ms)
  if (closed) return closed
  const worded = wordedGhosts(info, sliders)
  if (worded) return worded
  const both = stokesGhosts(info, sliders, ms)
  if (both) return both
  // 行列の等式 p(A) = O（文書 37 の LN4）: 違う成分と、多項式に入れたという注
  const given = /（[^（）]*に行列を入れました（[^（）]*））/.exec(info)?.[0]
  if (given) return [`成り立たない（偽）（(1, 2) 成分の差が −1.234567）${given}${ms}`]
  // 積分・級数・極限の等式（文書 41 の CG3）: 左右の値と、文字の条件つきの答え「（p > 1 のとき 1/(p − 1)、p ≤ 1 のとき +∞）」
  const cases = /（[^（）]* のとき [^（）]*、[^（）]* のとき [^（）]*）/.exec(info)?.[0]
  if (cases) return [`成り立たない（偽）（左 −1.234…、右 −1.234…）（${sliders.map((n) => `${n} = −1.25`).join('、')} のとき）${cases}${ms}`]
  const head = `成り立たない（偽）（${sliders.map((n) => `${n} = −1.25`).join('、')} のとき）。反例: `
  const open = !APPROXIMATED.test(latex) ? [] : /\\su[bp]set/.test(latex) ? [`${UNCOVERED}${ms}`] : [`${UNDECIDED}${head.slice(9, -5)}${ms}`]
  return [`${head}ε = 1/2、n = −1${ms}`, ...open, ...matrixGhosts(info).map((t) => `${head}${t}${ms}`)]
}

/**
 * 性質を言葉で書いた行（core/src/property_words.rs）: 「（定義 … で答えます）」はどの値でも同じなので、その前の反例・外れる点を長く書いた文にする。
 * 反例の文字は、定義の ∀ の文字（直線の平行・垂直は点 3 つ・4 つ）
 */
function wordedGhosts(info: string, sliders: string[]): string[] | undefined {
  const tail = /（定義 .* で答えます）.*$/s.exec(info)?.[0]
  if (!tail) return undefined
  const head = `成り立たない（偽）（${sliders.map((n) => `${n} = −1.25`).join('、')} のとき）`
  if (tail.includes('値の決まるどの')) return [`${head}（x = 1 で 左 − 右 = −12.345678）${tail}`]
  // 計算した答えの行は、いちばん長いわけの文で
  if (/^[^（]*（真）|^[^（]*（偽）/.test(info) && /（(?:固有|実数でない|複素数の範囲)/.test(info)) return [`${head}（固有値がすべて実数で、固有ベクトルが一次独立に次数の数だけあります）${tail}`]
  const letters = tail.includes('一方の 2 点の差') ? (tail.includes('内積') ? 'pqrs' : 'pqr').split('').map((v) => [v, '(−1/2, −1/2)']) : (/∀([^(（∈∃]*)/.exec(tail)?.[1] ?? 'x').split(',').map((v) => [v.trim(), '−1/2'])
  return [`${head}。反例: ${letters.map(([v, at]) => `${v} = ${at}`).join('、')}${tail}`]
}

/** 閉形式・完全形式の行（core/src/views/closed_forms.rs。文書 39 の WF8）: 真（η の式）・閉じていない・穴を回る積分の、どの答えでも同じ高さにする写し */
function closedGhosts(info: string, sliders: string[], ms: string): string[] | undefined {
  if (!/^(?:成り立つ（真）|成り立たない（偽）)。(?:.* = .* なら d.* = ω|dω = 0|閉じて|dω)/.test(info)) return undefined
  const when = `（${sliders.map((n) => `${n} = −1.25`).join('、')} のとき）`
  return [`成り立たない（偽）。閉じていないので、完全でもありません。dω = −1.25 dx∧dy${when}${ms}`, `成り立たない（偽）。閉じていますが、点 (−1, 0) のまわりの円 (x + 1)² + y² = 1 を回る積分が −1.25π で、0 でない${when}${ms}`]
}

/** ストークスの等式の行（core/src/forms/stokes.rs。文書 39 の WF3）の、左右の値を書いた説明 */
const BOTH_RE = /^(?:成り立つ（真）|成り立たない（偽）|真か偽か、[^。（]*)[。（]左 = /
const WIDE = '−12.345678'

/** 真偽が変わっても、値の桁が変わっても同じ高さにする写し */
function stokesGhosts(info: string, sliders: string[], ms: string): string[] | undefined {
  if (!BOTH_RE.test(info)) return undefined
  const when = `（${sliders.map((n) => `${n} = −1.25`).join('、')} のとき）`
  return [`成り立つ（真）。左 = ${WIDE}、右 = ${WIDE}（左右を別々に計算）${when}${ms}`, `成り立たない（偽）。左 = ${WIDE}、右 = ${WIDE}（差 ${WIDE}）${when}${ms}`]
}

/** 寄与の並び「r = 2 → 4π、(x − 0.1)² + y² = 1 → 1.77063…（合計 …）」の、値・半径・中心の数を長くそろえた文。輪の内の縁は、つぶれたときの断り書きも */
function wideShares(text: string): string {
  const wide = text
    .replace(/(→ |合計 )[^、（）]+/g, `$1${WIDE}`)
    .replace(/\br = [^→、（）]+ →/g, 'r = 20√399/399 →')
    .replace(/(\([a-z] [−+] )[\d./]+\)/g, '$112/25)')
  const rings = wide.match(/\br = /g)?.length ?? 0
  return rings > 1 && !wide.includes('1 点に縮んだ縁') ? wide.replace('（合計 ', '（1 点に縮んだ縁）（合計 ') : wide
}

/** 縁の上の積分の値の行（文書 39）の説明: 縁の片の寄与・曲線の本数・範囲に中身が無い断り書き */
const EDGE_VALUE_RE = /^数の値（(?:縁の片ごとの寄与: |境界は \d+ 本の曲線|集合に内部（面積のある所）が見つかりません)/
/** 行ごとの、前に出た一番長い写しと、その式 */
const edgeSeen = new Map<number, { latex: string; ghost: string }>()

/**
 * スライダーを使う、縁の上の積分の値の行の写し。範囲の形が変わると、寄与の並び ⇄ 曲線の本数 ⇄ 「中身が無い」と文が替わるので、
 * 寄与の並びが 1 度でも出た行は、それを長くそろえた高さを保つ（式を書き換えたら忘れる）。ちがう行は undefined
 */
export function edgeValueGhosts(id: number, latex: string, info: string | undefined, sliders: string[]): string[] | undefined {
  if (!info || sliders.length === 0 || !EDGE_VALUE_RE.test(info)) return undefined
  const old = edgeSeen.get(id)
  const seen = old?.latex === latex ? old.ghost : ''
  if (info.startsWith('数の値（縁の片')) {
    const ghost = wideShares(info.replace(/ · \d+ ms/, ' · 1000 ms'))
    if (ghost.length > seen.length) edgeSeen.set(id, { latex, ghost })
    return seen.length > ghost.length ? [ghost, seen] : [ghost]
  }
  return seen ? [seen] : undefined
}

/** 上の行の、式の下の注（縁の片ごとの寄与・定理が使えるか）の写し。スライダーで値の桁・理由の文が変わっても、折り返しの数を変えない */
export function edgeNoteGhost(note: string): string | undefined {
  if (/^(?:縁の)?片ごとの寄与: /.test(note)) return wideShares(note)
  if (/ストークスの定理/.test(note)) return `範囲の中の点 (−1.23, −1.23) で形式の係数が決まらないので、ストークスの定理は使えません。穴の大きさは 0 で、内の縁（r = 0）は 1 点に縮んでいます`
  return undefined
}

/** 閉形式・完全形式の行（文書 39 の WF8）の、確かめ方の注の写し。スライダーで答えが変わっても、いちばん長い注の高さにする */
export function closedNoteGhost(note: string): string | undefined {
  if (!/^(?:もう一度微分|ω = dη なら|d\(dη\) = 0|[^ ]+ は、範囲の 1 点から|[^ ]+ が見つからない)/.test(note)) return undefined
  return 'もう一度微分して ω に戻ることと、範囲のどの点でも η が決まることを、式のまま確かめました。η は、dζ（ζ は 0 次の形式）を足した分だけ決まりません'
}

/**
 * 行列を動く文（文書 35 の DT2。core/src/judge/matrices.rs）の反例の写し。大きさ n をスライダーで動かすと、真（成分の文字の数）と
 * 偽（行列で書いた反例）の間で長さが変わるので、3 次の行列を書いた高さにする。行列の数は、反例の名前の数か、文字の数 ÷ 大きさの 2 乗
 */
function matrixGhosts(info: string): string[] {
  const letters = /成分の文字 (\d+) 個/.exec(info)
  const shown = /例: (.*\[\[.*)$/s.exec(info)
  const near = info.includes('行列を') && info.includes('組入れて')
  if (!letters && !shown && !near) return []
  const n = Number(/ = (\d+)[、 ]/.exec(info)?.[1] ?? 2)
  const count = shown ? shown[1].split(' = ').length - 1 : Math.round(Number(letters?.[1] ?? 0) / (n * n))
  return [Array.from({ length: Math.min(4, Math.max(1, count)) }, () => 'A = [[−1, 0, 0], [0, −1, 0], [0, 0, −1]]').join('、')]
}

/** 条件で決める写像の行の説明（core/src/implicit_maps/say.rs。文書 36 の RG5） */
const CONDITION_RE = /^([^\s（]+)(?: の定義: | は 1 つに決まりません| の条件を満たす )/
/** 行ごとの、前に出た説明（長いもの） */
const conditionSeen = new Map<number, string>()

/**
 * 条件で決める写像の行の、説明の高さを取る写し。「y ≥ 0 を足す」を押す・スライダーを動かすと、4 通りの答えの間で長さが変わるので、
 * その行で前に出た長い説明と、スライダーを使う行なら 2 つ以上ある例の説明の高さにする。ちがう行は undefined
 */
export function conditionGhosts(id: number, info: string | undefined, sliders: string[]): string[] | undefined {
  const m = info ? CONDITION_RE.exec(info) : null
  if (!info || !m) return undefined
  const seen = conditionSeen.get(id)
  if (!seen || seen.length < info.length) conditionSeen.set(id, info)
  const long = `${m[1]} は 1 つに決まりません（y が 2 つ以上ある x がある。x = −4 のとき y は 約 −1.234567、約 −0.123456、約 1.234567） · 1,000 個の点 · 100 ms`
  const out = [...(seen && seen !== info ? [seen] : []), ...(sliders.length > 0 ? [long] : [])]
  return out.length > 0 ? out : undefined
}

/** 部分空間・商空間・1 次関係の行の説明（core/src/space/say.rs。文書 37 の LN5）: 「U∩W = span{…}（1 次元、ℝ³ の中）」「…（1 次元）」 */
const SPACE_RE = /^(.+?)(?: = (?:span\{.*\}|\{0\}|.+ の全体))?（\d+ 次元(?:、ℝ[²³] の中)?）( · \d+ ms.*)?$/s

/**
 * スライダーを使う、部分空間の行の説明の高さを取る写し。スライダーで次元が変わると基底の本数が変わるので、
 * 全体より 1 つ少ない本数の基底を書いた高さにする。ちがう行・スライダーを使わない行は undefined
 */
export function spaceGhosts(info: string | undefined, sliders: string[]): string[] | undefined {
  const m = info && sliders.length > 0 ? SPACE_RE.exec(info) : null
  if (!info || !m) return undefined
  const size = info.includes('ℝ³') ? 3 : 2
  const vector = `(${Array(size).fill('−1/2').join(', ')})`
  return [`${m[1]} = span{${Array(size - 1).fill(vector).join(', ')}}（${size - 1} 次元、ℝ³ の中）${m[2] ?? ''}`]
}

/** 外積の行（文書 40 の EA5。core/src/views/exterior/）の文の、数を全部長い形に替えた写し。つかんでいる間に桁が変わっても、折り返しの数を変えない。
 *  `terms` なら、係数 1 を省いた項 e₁ にも数を書く */
export function wideNumbers(text: string, terms = false): string {
  const wide = text.replace(/−?\d+(?:\.\d+)?(?:\/\d+)?/g, (d) => (d.length >= 6 ? d : '−12.34'))
  return terms ? wide.replace(/(?<![∧\d.] ?)e(?=[₀-₉])/g, '−12.34 e') : wide
}

/** 外積の値の行の説明（「数の値（外積 5 e₁∧e₂。…）」・「点（外積 e₁∧e₂ + 3 e₁∧e₃。…）」）の写し: 平面は 1 項、空間は 3 項の全部を書いた高さにする */
export function exteriorGhosts(info: string | undefined): string[] | undefined {
  const m = info ? /（外積 [^。]*。/.exec(info) : null
  if (!info || !m) return undefined
  const all = info.includes('3 成分は') ? ['e₁∧e₂', 'e₁∧e₃', 'e₂∧e₃'] : ['e₁∧e₂']
  return [info.replace(m[0], `（外積 ${all.map((e) => `−12.34 ${e}`).join(' − ')}。`)]
}

/** 外積の図の注の写し。4 次元の元は、戻せる・戻せないで文の長さが違うので、長いほうの高さにする */
export function exteriorNoteGhost(note: string): string {
  const vector = `(${Array(4).fill('−12.34').join(', ')})`
  if (/^(?:1 枚の面に|0 には、張る面)/.test(note)) return `1 枚の面に戻せる: 1 本目 = ${vector}、2 本目 = ${vector}（同じ面を張る組は、ほかにもある）`
  return wideNumbers(note)
}

/**
 * 2 枚の行列の混ぜ方・スライダー 2 つの平面・成分の格子の注の写し（core/src/views/tensor_picture/）: 値の桁と、つぶれた・裏返したの文で長さが変わるので、
 * 長いほうの高さにする。ほかの注なら undefined
 */
export function mixNoteGhost(note: string): string | undefined {
  const n = '−12.345678'
  if (/単位(?:円|球)を.*に写します/.test(note)) return `${note.split('は、')[0]}は、単位円を半径 ${n}, ${n} の楕円に写します。0 に写る向き（核）は (${n}, 1) の向き。つぶれる`
  if (/^det .*(?:倍です|裏返し（負）|そのまま（正）)/.test(note)) return `${note.split(/ [=≈] /)[0]} = ${n}: 面積は ${n} 倍、向きはそのまま（正）`
  if (/^今の点 \(/.test(note)) return `今の点 (${n}, ${n}) では、左辺 ${n}、右辺 ${n} で、成り立ちません`
  if (/ について足す: | [=≈] .* \+ /.test(note)) return note.replace(/[−\d./]+/g, (d) => (d.length >= 7 ? d : '−12.345'))
  return undefined
}

/** 鎖の行（core/src/forms/chains.rs。文書 39）の説明。片が 2 個以上なら、貼った面に向きが付くかの文が続く */
const CHAIN_RE = /^(\S+ の定義（鎖: 向きのついた 2 次元の片 (\d+) 個.*?使えます)(?:。.*)?(）(?: · \d+ ms.*)?)$/s

/** スライダーを使う鎖の行の写し。ひねる回数で、貼った辺が合う・合わない・向きを変えれば合うの文が替わるので、長いものの高さにする */
export function chainGhosts(info: string | undefined, sliders: string[]): string[] | undefined {
  const m = info && sliders.length > 0 ? CHAIN_RE.exec(info) : null
  if (!m || Number(m[2]) < 2) return undefined
  const flips = Array.from({ length: Math.min(3, Math.floor(Number(m[2]) / 2)) }, (_, k) => `${k + 2} 番目の片`).join('、')
  return [
    '貼った辺をたどると、片の向きをどう選んでも打ち消し合わない辺が残るので、貼って作った面には向きが付きません（メビウスの帯など）',
    `今の向きのままでは、貼った辺に打ち消し合わないものがあります。${flips} の向きを逆（重みを −1 倍）にすればすべて打ち消し合うので、向きは付きます`,
  ].map((t) => `${m[1]}。${t}${m[3]}`)
}
