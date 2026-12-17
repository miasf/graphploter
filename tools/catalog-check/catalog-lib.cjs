// 式・概念集の一覧の 1 項目から、画面に貼る行・次元・表示範囲を決める関数（catalog-check/run.cjs と shelf.mjs が使う）。
// 元は run.cjs の中にあった（文書 23 の ST0 で外に出した。動きは同じ）。
//   modeOf(e)       → { flat, dims }（設定の欄が 2D/3D/4D で始まればそれ、無ければ式の文字から）
//   settingOf(e)    → { half, center?, params, ranges }（設定の欄の箱・中心・パラメータ・範囲）
//   inputOf(e, set) → 画面に貼る行（パラメータの行が先、媒介変数の範囲は組の行の後ろの括弧に）
//   tupleSize(latex) → 一番外の組の成分の数

/** 一番外の組の成分の数（(a, b, c) なら 3。組でなければ 0） */
function tupleSize(latex) {
  const s = latex.trim().replace(/^\\left\s*/, '')
  if (!s.startsWith('(')) return 0
  let depth = 0
  let commas = 0
  for (let k = 0; k < s.length; k++) {
    const c = s[k]
    if (c === '(' || c === '{' || c === '[') depth++
    else if (c === ')' || c === '}' || c === ']') {
      depth--
      if (depth === 0) return k >= s.length - 8 || /^\s*(\\right\)|\)|\\ |,)/.test(s.slice(k)) ? commas + 1 : 0
    } else if (c === ',' && depth === 1 && s[k - 1] !== '\\') commas++  // \, は細い空白で、成分の区切りではない
  }
  return 0
}

const GREEK = { ε: '\\varepsilon', π: '\\pi', θ: '\\theta', φ: '\\varphi', λ: '\\lambda', μ: '\\mu', σ: '\\sigma', ω: '\\omega', α: '\\alpha', β: '\\beta', γ: '\\gamma', δ: '\\delta', ρ: '\\rho' }
const tex = (s) => s.replace(/[επθφλμσωαβγδρ]/g, (c) => GREEK[c] + ' ').replace(/√\(?([\d.]+)\)?/g, '\\sqrt{$1}').trim()
// 範囲の名前に使える 1 文字（座標 x・y・z・w は範囲ではなく表示の箱なので除く）
const NAME1 = 'a-vA-Zεπθφλμσωαβγδρ'

/**
 * 設定の欄から: 表示範囲の半分（箱 ±N）、窓の中心（中心 (a,b)）、パラメータの最初の値（n=8,24,64 → n=8 の行）、
 * 範囲（t∈[0,2π]・r∈[-2,2]・0≤t≤1。1 文字の名前ならギリシャ文字も）。w=c=… の断面（4D）は読まない
 */
function settingOf(e) {
  const st = e.setting || ''
  const box = /箱 ?±([\d.]+)/.exec(st)
  const cm = /中心 ?[(（]\s*([-\d.]+)\s*,\s*([-\d.]+)\s*[)）]/.exec(st)
  const params = []
  for (const m of st.matchAll(/(?:^|[・、\s])([a-zA-Zεπθφλμσωαβγδ])=([^・、。]+)/g)) {
    if (/^[xyzw]$/.test(m[1]) || /=/.test(m[2])) continue
    const first = m[2].split(',')[0].trim()
    if (!first || /[[\]∈]/.test(first)) continue
    params.push(`${tex(m[1])}=${tex(first)}`)
  }
  const ranges = []
  // 「u,v∈[a,b]」の組を先に取り除いてから、1 つずつの「名前∈[a,b]」を読む（カンマの後ろの v∈[…] も読めるように）
  let rest = st
  rest = rest.replace(new RegExp(`([${NAME1}]),([${NAME1}])∈\\[([^,\\]]+),([^\\]]+)\\]`, 'g'), (_, a, b, lo, hi) => {
    for (const v of [a, b]) ranges.push(`${tex(lo)}\\le ${tex(v)}\\le ${tex(hi)}`)
    return ' '
  })
  for (const m of rest.matchAll(new RegExp(`(?<![${NAME1}])([${NAME1}])∈\\[([^,\\]]+),([^\\]]+)\\]`, 'g'))) ranges.push(`${tex(m[2])}\\le ${tex(m[1])}\\le ${tex(m[3])}`)
  for (const m of rest.matchAll(new RegExp(`([-\\d.π/]+)≤([${NAME1}])≤([-\\d.π/]+)`, 'g'))) ranges.push(`${tex(m[1])}\\le ${tex(m[2])}\\le ${tex(m[3])}`)
  return {
    half: box ? Number(box[1]) : 5,
    center: cm ? [Number(cm[1]), Number(cm[2])] : undefined,
    params,
    ranges,
  }
}

/** 式の文字だけを残す（命令・\text{…}・\operatorname{…} の中身を除く）。w などの 1 文字の名前を探すため */
function bareLetters(s) {
  return s
    .replace(/\\(?:operatorname|mathrm|text|mathbf|boldsymbol|mathcal)\s*\{[^}]*\}/g, ' ')
    .replace(/\\[a-zA-Z]+/g, ' ')
}

function modeOf(e) {
  const st = (e.setting || '').trim()
  const m = /^(\d)D/.exec(st)
  if (m) return { flat: m[1] === '2', dims: Math.max(3, Number(m[1])) }
  const all = e.lines.join(' ')
  const complex = /複素/.test(e.chapter + e.section + e.title)
  const bare = bareLetters(all.replace(/\\(zeta|mathbb\{Z\}|Z)/g, ''))
  const usesZ = /(^|[^a-zA-Z])z([^a-zA-Z]|$)/.test(bare)
  // w は、前が i・r などの文字でもよい（(x+iw)）。w_2・w_3 は 5D・6D
  const usesW = /(^|[^a-vx-zA-Z])w([^a-zA-Z]|$)/.test(bare)
  const wDims = /w_\{?3\}?/.test(bare) ? 6 : /w_\{?2\}?/.test(bare) ? 5 : usesW ? 4 : 0
  // 球座標: ρ を使う、または φ を r か θ と一緒に使う（φ だけの行は、群・関数の名前のこともあるので平らのまま。
  // φ_1(x)・φ(x) のように添字・括弧の続くものは関数の名前なので数えない）
  const usesRho = /\\(?:rho|varrho)(?![a-zA-Z_(])/.test(all)
  const usesPhi = /\\(?:phi|varphi)(?![a-zA-Z_(])/.test(all)
  const usesTheta = /\\theta(?![a-zA-Z_(])/.test(all)
  const usesR = /(^|[^a-zA-Z\\])r([^a-zA-Z]|$)/.test(bare)
  const size = Math.max(0, ...e.lines.map(tupleSize))
  if (size >= 4 || wDims) return { flat: false, dims: Math.max(4, size, wDims) }
  if (usesRho || (usesPhi && (usesR || usesTheta)) || size >= 3) return { flat: false, dims: 3 }
  if (!complex && usesZ) return { flat: false, dims: 3 }
  return { flat: true, dims: 3 }
}

/** 画面に貼る行（パラメータの行を先に、媒介変数の範囲は組の行の後ろの括弧に） */
function inputOf(e, set) {
  return [...set.params, ...e.lines.map((l) => (set.ranges.length && tupleSize(l) >= 2 ? `${l}\\ (${set.ranges.join(',')})` : l))]
}

module.exports = { tupleSize, settingOf, modeOf, inputOf }
