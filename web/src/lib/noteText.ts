// メモの行（文章だけの行）の字: 地の文と `$…$` の数式に分ける・サンプルの題から説明を作る

/** 文を、地の文と数式に分ける。閉じていない `$` は、ただの字のまま */
export function mathPieces(text: string): { text: string; math: boolean }[] {
  const parts = text.split('$')
  if (parts.length % 2 === 0) {
    const rest = parts.pop()!
    parts[parts.length - 1] += `$${rest}`
  }
  return parts.map((t, k) => ({ text: t, math: k % 2 === 1 })).filter((p) => p.text !== '')
}

/** 計算エンジンの説明の文を、地の文と添字に分ける（`T_{ijk}`・`Γ^k`・`x_{n+1}`。`_`・`^` の書き方のまま出さない） */
export function scriptPieces(text: string): { text: string; at: '' | 'sub' | 'sup' }[] {
  if (!/[_^]/.test(text)) return [{ text, at: '' }]
  const out: { text: string; at: '' | 'sub' | 'sup' }[] = []
  let from = 0
  for (const m of text.matchAll(/(?<=[^\s_^])([_^])(?:\{([^{}$]{1,24})\}|([A-Za-z0-9])(?![A-Za-z0-9]))/g)) {
    if (m.index > from) out.push({ text: text.slice(from, m.index), at: '' })
    out.push({ text: m[2] ?? m[3], at: m[1] === '_' ? 'sub' : 'sup' })
    from = m.index + m[0].length
  }
  if (from < text.length) out.push({ text: text.slice(from), at: '' })
  return out
}

/** 括弧の説明がこれより短ければ、題だけで足りる（「（3 変数）」など） */
const SHORT = 12

/** サンプルの題「題 — 説明」「題（説明）」から作るメモの文（題の行と、説明の行）。説明が無ければ空 */
export function sampleNote(label: string): string {
  const k = label.indexOf(' — ')
  if (k >= 0) return `${label.slice(0, k).trim()}\n${label.slice(k + 3).trim()}`
  if (!label.endsWith('）')) return ''
  let depth = 0
  for (let i = label.length - 1; i >= 0; i--) {
    if (label[i] === '）') depth++
    else if (label[i] === '（' && --depth === 0) {
      const about = label.slice(i + 1, -1)
      return i > 0 && about.length >= SHORT ? `${label.slice(0, i).trim()}\n${about}` : ''
    }
  }
  return ''
}
