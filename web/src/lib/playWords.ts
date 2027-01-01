// ▶（再生）のボタンの説明。どの ▶ も、押したときに起こることを同じ言い方で書く（kc16）。
// 動き方は 3 つ: 端まで動いて止まる・端まで行ったら初めの端から繰り返す・2 つの端の間を往復する

/** 端まで動いて止まる ▶: 途中で押せば今の所から、終わりの端で押せば初めの端から */
export function playOnce(playing: boolean, from: string, to: string, seconds?: number): string {
  if (playing) return '止める'
  return `今の所から ${to} まで動かして止まる（${to} のときは ${from} から${seconds === undefined ? '' : `。端から端まで ${seconds} 秒`}）`
}

/** いつも初めの端から動く ▶（累積関数の x₀・射影と断面の札の断面） */
export function playFromStart(playing: boolean, from: string, to: string, more = ''): string {
  return playing ? '止める' : `${from}から${to}まで動かして止まる${more && `（${more}）`}`
}

/** 近いほうの端でなく、決まった向きの端まで動く ▶（座標系の移行） */
export function playToward(playing: boolean, to: string, seconds: number): string {
  return playing ? '止める' : `今の所から ${to} まで動かして止まる（端から端まで ${seconds} 秒）`
}

/** 最大値まで行ったら最小値から繰り返す ▶（パラメータのスライダー） */
export function playAround(playing: boolean): string {
  return playing ? '止める' : '今の値から最大値まで動かし、最小値に戻って繰り返す'
}

/** 2 つの端の間を往復する ▶（断面の値・断面の位置・面の傾き）。seconds は片道 */
export function playBounce(playing: boolean, seconds: number, from = '最小値', to = '最大値'): string {
  return playing ? '止める' : `${from}と${to}の間を往復する（片道 ${seconds} 秒）`
}
