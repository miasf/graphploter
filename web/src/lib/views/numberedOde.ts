// 番号の付いた連立の微分方程式 \dot x_i = x_{i+1} - x_{i-1}（計算エンジンは core/src/views/states/numbered.rs）の行を見分ける。
//
// 式の行・端の条件 x_0 = x_n・初めの条件 x(0) = e_1 は、何行も集まって 1 つの連立を決める。どの行も名前 x の行として扱い
// （App.svelte の axiomRows）、同じ名前の定義の 2 つ目とは数えず、1 行を直したら x を使う行を全部計算し直す。

const NAME = String.raw`(?:[A-Za-z]|\{\w+\}|theta|phi|rho|sigma|tau|mu|nu|psi)`
/** 動く番号の文字の付いた導関数の式の頭 `x_(i)''=`・`@diff(t,2) x_(i) =`（行の始まりか、カンマの後）。座標の文字 p_x・p_q・p_r は名前の一部（odeSystems.ts） */
const EQUATION = new RegExp(String.raw`(?:^|,)\s*(?:@diff\(t(?:,\d+)?\)\s*(${NAME})_\([a-df-psu-w]\)|(${NAME})\s*_\([a-df-psu-w]\)\s*['′]+)\s*(?:\(t\))?\s*=(?!=)`, 'g')
/** 成分の頭 `x_(i)'(0)=`・`x_0=`・`x(0)=`（名前・番号・導関数の印・括弧の中） */
const HEAD = new RegExp(String.raw`^\s*(?:@diff\(t(?:,\d+)?\)\s*)?(${NAME})\s*(?:_(\d+|\([^()]*\)))?\s*(['′]*)\s*(?:\(([^()=]*)\))?\s*=(?!=)`)

const plain = (name: string) => name.replace(/[{}]/g, '').replace(/^vec_/, '')

/** 式の一覧（計算エンジンの式の文。読めない行は null）の、番号つきの連立の行の名前（ほかの行は null） */
export function numberedOdeNames(texts: readonly (string | null)[]): (string | null)[] {
  const families = new Set<string>()
  for (const t of texts) {
    if (!t?.includes('_(') || !/['′]|@diff\(t/.test(t)) continue
    for (const m of t.matchAll(EQUATION)) families.add(plain(m[1] ?? m[2]))
  }
  if (families.size === 0) return texts.map(() => null)
  // 初めの時刻: 全部の番号を決める条件の時刻。無ければ、番号 1 つの条件の時刻（0 があれば 0）。ほかの時刻の x_2(1) = 0.2 は、値を確かめる行
  const whole = new Set<string>()
  const single = new Set<string>()
  for (const t of texts) {
    const m = t === null ? null : HEAD.exec(t)
    const at = m?.[4]?.replace(/\s+/g, '')
    if (!m || at === undefined || at === 't' || !families.has(plain(m[1]))) continue
    ;(m[2] === undefined || /^\([a-z]\)$/.test(m[2]) ? whole : single).add(at)
  }
  const times = whole.size > 0 ? whole : single.has('0') ? new Set(['0']) : single
  return texts.map((t) => {
    const m = t === null || /[<>⦃]/.test(t.split('=')[0]) ? null : HEAD.exec(t)
    if (!m || !families.has(plain(m[1]))) return null
    const [, name, index, primes, arg] = m
    const timed = arg === undefined || arg.trim() === 't'
    // x = …・x(t) = … は別の行。x_i(t) = … は、解の式の主張
    if (index === undefined && (arg === undefined || arg.trim() === 't')) return null
    if (primes === '' && timed && !t!.trimStart().startsWith('@diff') && /^\(\s*[a-z]\s*\)$/.test(index ?? '')) return null
    if (!timed && index !== undefined && !/^\([a-z]\)$/.test(index) && !times.has(arg!.replace(/\s+/g, ''))) return null
    return plain(name)
  })
}
