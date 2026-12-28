// 数列・多項式の作用素の行（文書 37 の LN7。core/src/views/operators/read.rs の head・sides と同じ見分けを、字の形だけで）

const NAME = String.raw`(?:([A-Za-z])(?:_?(\d+))?|\{(\w+)\}|(@lap))`

/**
 * 計算エンジンの文が、作用素・数列の内積を決める行なら、その名前（隠した行・まだ計算していない行を、定義としてほかの行へ渡すため）。
 * ちがえば null。S(a)=…・D(p)=… は、ふつうの関数の定義の形なので App.svelte の DEF_HEAD が見る
 *
 * - `T @falling(a,n)=…`（T(a)_n = …）・`@falling(Ta,n)=…`（(Ta)_n = …）
 * - `(Tf)(x)=…`
 * - `(T_(a)f)(x)=…`・`T_(a)(f)(x)=…`（番号の付いた作用素。core/src/textbook/operator_families.rs の head。右辺がその関数を使うものだけ）
 * - `S(a_1,a_2,…)=(…)`
 * - `@dot(f,g)=…`（内積の決まり。名前は、計算エンジンと同じ inner）
 */
export function operatorDefinition(text: string): string | null {
  const of = (m: RegExpExecArray | null, at = 1) => (m ? (m[at + 3] ? 'Delta' : (m[at] ?? m[at + 2]) + (m[at + 1] ?? '')) : null)
  const arg = String.raw`(?:[A-Za-z]|\{\w+\})`
  if (/^@dot\s*\(\s*[A-Za-z]\s*,\s*[A-Za-z]\s*\)\s*=(?!=)\s*@(?:int|sum)\(/.test(text)) return 'inner'
  const letters = String.raw`(?:[A-Za-z]|\{?[a-z]+\}?)`
  const index = String.raw`_\(\s*${letters}(?:\s*,\s*${letters})*\s*\)\s*`
  const value = String.raw`\s*\(\s*[a-z]\s*\)\s*=(?!=)([^]*)$`
  const greek = String.raw`\{?(alpha|beta|gamma|delta|epsilon|eta|theta|lambda|mu|nu|rho|sigma|tau|phi|psi|omega)\}?`
  text = text.replace(/^\(\s*\{([A-Z])_([a-z]+)\}/, '($1_({$2})')
  const family =
    new RegExp(String.raw`^\(\s*(?:([A-Z])|${greek})${index}([a-z])\s*\)${value}`).exec(text) ??
    new RegExp(String.raw`^([A-Z])()${index}(?:\(\s*(?=[a-z]\s*\)))?([a-z])\s*\)?${value}`).exec(text)
  if (family && new RegExp(String.raw`(?<![{@][A-Za-z]*)${family[3]}(?![A-Za-z}])`).test(family[4])) return family[1] ?? family[2]
  return (
    of(new RegExp(String.raw`^${NAME}\s*@falling\(\s*${arg}\s*,[^()=]*\)\s*=(?!=)`).exec(text)) ??
    of(new RegExp(String.raw`^@falling\(\s*${NAME}\s*${arg}\s*,[^()=]*\)\s*=(?!=)`).exec(text)) ??
    of(new RegExp(String.raw`^\(\s*([A-Z])()()()\s*[a-z]\s*\)\s*\(\s*[a-z]\s*\)\s*=(?!=)`).exec(text)) ??
    of(new RegExp(String.raw`^${NAME}\s*\(\s*[A-Za-z]_\d+\s*,[^()=]*…\s*\)\s*=(?!=)`).exec(text))
  )
}
