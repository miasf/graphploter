// 今あるサンプルの行を、行に分けた組（jointRows.ts）として読み替えない。実行: npm test
import { declaredWith, resolveDeclarations } from './declarations.ts'
import { resolveJoints } from './jointRows.ts'
import { sampleRowText } from './sampleChecks.ts'
import { SAMPLE_GROUPS } from './samples.ts'

let changed = 0
let seen = 0
for (const g of SAMPLE_GROUPS)
  for (const s of g.samples) {
    const text = (i: (typeof s.items)[number]) => {
      try {
        return i.param ? null : sampleRowText(i)
      } catch {
        return null
      }
    }
    const { bound } = resolveDeclarations(s.items.map((i, id) => ({ id, text: text(i) })))
    const sliders = new Set(s.items.flatMap((i) => (i.param ? [i.latex.split('=')[0].replace(/[\\{}_\s]/g, '')] : [])))
    const out = resolveJoints(
      s.items.map((i, id) => ({ id, latex: i.param ? null : i.latex })),
      (n) => sliders.has(n.replace(/[{}_]/g, '')),
      () => false,
      (id, name) => {
        for (const b of Object.values(bound.get(id) ?? {})) {
          const found = typeof b === 'string' ? null : declaredWith(b.text, name)
          if (found && typeof b !== 'string') return { row: b.row, ...found }
        }
        return null
      },
    )
    seen++
    if (out.joints.size + out.members.size + out.hints.size + out.offers.size === 0) continue
    changed++
    console.log(`NG  ${g.title}/${s.label}: ${JSON.stringify([[...out.joints.values()].map((j) => j.source), [...out.hints], [...out.offers]])}`)
  }
if (changed > 0 || seen < 100) throw new Error(`${seen} 個のうち ${changed} 個のサンプルの読みが変わる`)
console.log(`jointSamples: ${seen} 個のサンプルの読みは変わらない`)
