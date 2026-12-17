// 式・概念集の読み取り（文書 21。`docs/plan-catalog-reading.md`）の、LaTeX → 計算エンジンの文。実行: npm test
// 意味（真偽・恒等式の塗り・メッシュ）は core/tests/claim.rs・core/tests/catalog_reading.rs。各ステップがここに足す
import { latexToText } from './latex.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const text = (latex: string) => latexToText(latex).replace(/\s+/g, '')

// ---- RD8: 主張の行（≈ は計算エンジンの主張の行が許す差で比べる。D9） ----
check('\\approx', text(String.raw`\pi\approx3.14`), 'pi≈3.14')
check('≈ の鎖', text(String.raw`\sqrt{2}\approx1.414\approx1.41`), 'sqrt(2)≈1.414≈1.41')
check('≈ とカンマ', text(String.raw`e\approx2.718,\quad\pi\approx3.14`), 'e≈2.718,pi≈3.14')
// 898: 極限の主張は = のまま（±∞ も）
check('極限の主張', text(String.raw`\lim_{x\to+0}x\ln x=0,\quad\lim_{x\to-0}\frac{1}{x}=-\infty`), '@lim(x,0,1)xlnx=0,@lim(x,0,-1)((1)/(x))=-∞')
// 923: ÷ は計算エンジンの /
check('割り算の書き方の並び', text(String.raw`\frac{a}{b}=a/b=a\div b=ab^{-1}`), '((a)/(b))=a/b=a/b=ab^(-1)')
// ≠ の主張
check('\\ne', text(String.raw`1\ne2`), '1≠2')

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexCatalog.test.ts: すべて成功')
