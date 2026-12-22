// サンプルの行を計算エンジンの文にして、1 行 1 式の表（TSV）で書き出す。core/examples/row_digest.rs が読み、変更の前と後で図が同じかを比べる。
//
//   node --experimental-strip-types --no-warnings scripts/sample-rows.mjs rows.tsv [--all] [--tests]
//
// 既定は、集合・量化・関係・論理の記号のある行と、そういう行と同じサンプルの中の行。--all は全部のサンプルの全部の行。
// --tests は、core のテストのファイルに書いてある式（集合・量化・関係・論理の記号のある文字列）も足す（定義なし。誤りの文も比べる）。
//
// 欄: 名前・次元・2D（1/0）・表示範囲（xmin,xmax,ymin,ymax,zmin,zmax）・パラメータの行（␞ 区切り）・ほかの行（␞ 区切り。定義）・式
import { readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { SAMPLE_GROUPS } from '../src/lib/samples.ts'
import { sampleRowText } from '../src/lib/sampleChecks.ts'
import { setRegions } from '../src/lib/latex.ts'

const args = process.argv.slice(2)
const out = args.find((a) => !a.startsWith('--'))
if (!out) throw Error('使い方: sample-rows.mjs <出力.tsv> [--all] [--tests]')
const LOGIC = /[⦃⦄∣∈∉∋∪∩∖△ᶜ∁∅ℝℤℕℂℚ∧∨¬⊕⊙⊼⊽⇒⇐⇔⊤⊥≠∼≼≺≽≻⊆⊂⊇⊃]|@(exists|forall|bigcup|bigcap|bigvee|bigwedge|class|ub|lb|maximal|minimal|cl|interior|ext)\(/u
const SEP = '␞'
const clean = (s) => s.replace(/[\t\r\n]+/g, ' ')
const lines = []
for (const g of SAMPLE_GROUPS) {
  for (const s of g.samples) {
    // 範囲の欄（積分の D など）は、変換のときに式へ入る
    setRegions(s.regions ?? {})
    const rows = s.items.map((i) => ({ text: clean(sampleRowText(i)), param: i.param !== undefined }))
    if (!args.includes('--all') && !rows.some((r) => LOGIC.test(r.text))) continue
    const half = s.view?.half ?? 10
    const xy = s.view?.xy ?? [-half, half, -half, half]
    const params = rows.filter((r) => r.param).map((r) => r.text)
    const defs = rows.filter((r) => !r.param).map((r) => r.text)
    rows.forEach((r, k) => {
      if (r.param) return
      const name = clean(`${g.title}/${s.label}#${k + 1}`)
      lines.push([name, s.view?.dims ?? s.dims ?? 3, s.flat ? 1 : 0, [...xy, -half, half].join(','), params.join(SEP), defs.join(SEP), r.text].join('\t'))
    })
  }
}
const samples = lines.length
if (args.includes('--tests')) {
  const dir = join(dirname(fileURLToPath(import.meta.url)), '..', '..', 'core', 'tests')
  const seen = new Set()
  for (const f of readdirSync(dir).filter((f) => f.endsWith('.rs')).sort()) {
    for (const m of readFileSync(join(dir, f), 'utf8').matchAll(/"((?:[^"\\\n]|\\.)*)"/g)) {
      const s = m[1]
      // 説明の文（かな・漢字のある文字列）と、書式の穴のある文字列は式でない
      if (s.includes('\\') || /[\u3040-\u30ff\u4e00-\u9fff]/.test(s) || /\{\w*\}/.test(s) || !LOGIC.test(s) || s.length < 3 || seen.has(s)) continue
      seen.add(s)
      lines.push([`${f}:${seen.size}`, 3, 1, '-5,5,-5,5,-5,5', '', '', s].join('\t'))
    }
  }
}
writeFileSync(out, lines.join('\n') + '\n')
console.log(`サンプルの行 ${samples}・テストの式 ${lines.length - samples}`)
