// 計算の返事が誤りのとき、その誤りが「頼んだ後に、ほかの行（スライダー・定義）ができた」ことで古くなっているかを見る。
// サンプルを開いた直後は、スライダーの行より先に頼んだ式の返事が「変数 'c' はここでは使えません」「初項が 2 つ要ります」で届くことがあり、
// そのまま出すと、頼み直しの返事が来るまで（▶ で始まるサンプルでは 1 秒ほど）誤りが赤く出る。

/** 1 行について、続けて何回まで誤りを出さずに頼み直すか（定義を書き換え続けている間も、いつかは誤りを出す） */
export const MAX_HOLDS = 3

/**
 * 誤りの返事が古いか。`asked` は頼んだときの、`now` は今の、使えるスライダーの名前と定義の文
 */
export function staleError(error: string, asked: { params: object; definitions: string }, now: { params: object; definitions: string }): boolean {
  const missing = /変数 '(\w+)' はここでは使えません/.exec(error)?.[1]
  if (missing && missing in now.params && !(missing in asked.params)) return true
  // 名前の分からない誤りは、スライダーが出入りしていれば古い「n の値が決まっていません」「長さが決まりません」
  const names = (p: object) => Object.keys(p).sort().join(' ')
  return (!missing && names(asked.params) !== names(now.params)) || asked.definitions !== now.definitions
}

/**
 * 行の LaTeX が名前 `name`（計算エンジンの名前: z・b2・Gamma）を書いているか。座標と同じ字の名前（z・w）や、決めていない文字は、
 * 決める行ができる前に計算すると「使った名前」に残らない（z は座標、b はどの値でもよい文字と読む）。決める行ができたら、
 * 書いてある行を全部計算し直すために、文字だけで広めに見分ける（違う行を計算し直しても、答えは変わらない）
 */
export function writesName(latex: string, name: string): boolean {
  // x_4=⋯=x_{100}=a（番号の座標を切る行）は、番号の付いた x か |x| を書いた行に効く
  if (name.startsWith('x_tied')) return writesName(latex, 'x')
  const m = /^([A-Za-z])(\d*)$/.exec(name)
  if (!m) return latex.includes(name.replace(/^(?:hat|vec|bar|tilde)_/, '').replace(/^(\w{2,}?)\d+$/, '$1'))
  const letters = latex.replace(/\\[A-Za-z]+/g, ' ')
  return m[2] === '' ? letters.includes(m[1]) : new RegExp(`${m[1]}_(?:\\{\\s*)?${m[2]}`).test(letters)
}

/** 計算エンジンが座標と同じ文字の列ベクトル x = (1, 0)ᵀ に付けた名前 vecx（core/src/textbook/column_letters.rs）を、行に書いた文字 x に */
export const columnLetter = (name: string): string => /^vec([xyz])$/.exec(name)?.[1] ?? name
