// 範囲を書かない ∃k \vec b=k\vec a の k は、番号でなく実数の倍率（latex.ts の量化の頭が使う）

const ARROWS = new Set(['\\vec', '\\overrightarrow', '\\mathbf', '\\boldsymbol', '\\bm'])
const SPACES = new Set(['\\,', '\\ ', '\\;', '\\:', '\\!', '\\quad', '~', ' '])

/** 文の中で、文字 `v` がどこかでベクトルに掛かっているか（k\vec a・m\overrightarrow{AB}） */
export function scalesVector(toks: readonly string[], v: string): boolean {
  return toks.some((t, k) => {
    if (t !== v || toks[k - 1] === '_' || toks[k - 1] === '^') return false
    let j = k + 1
    while (SPACES.has(toks[j] ?? '') || toks[j] === '\\cdot') j++
    return ARROWS.has(toks[j] ?? '')
  })
}
