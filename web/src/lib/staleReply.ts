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
  return asked.definitions !== now.definitions
}
