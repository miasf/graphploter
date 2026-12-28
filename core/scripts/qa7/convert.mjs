// 検算の表（番号 <TAB> 分野 <TAB> 行（LaTeX。;; でつなぐ）<TAB> 答え <TAB> 理由）の行を、画面と同じ変換で計算エンジンの文にする。
//   node convert.mjs 表.tsv > 文.tsv      （番号 <TAB> 計算エンジンの文。変換の誤りは「!誤り」）
import { readFileSync } from 'node:fs'
import { latexToSetText } from '../../../web/src/lib/latex.ts'

for (const line of readFileSync(process.argv[2], 'utf8').split('\n')) {
  if (!line || line.startsWith('#')) continue
  const [id, , rows] = line.split('\t')
  let text
  try {
    text = rows.split(';;').map((r) => (r.startsWith('$') ? r : latexToSetText(r)).replace(/\s+/g, ' ').trim()).join(';;')
  } catch (e) {
    text = '!' + e.message.replace(/\s+/g, ' ')
  }
  console.log(`${id}\t${text}`)
}
