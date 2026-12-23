// 時間と周波数の図（文書 30 の DF8）の ⚙ の、部品を読み込まない決まり（テストからも使う）

/** どれかがあれば、この機能を使っている行 */
export const TF_ON = ['tfMap', 'tfAcf', 'tfWith'] as const

/** 窓の幅の棒の刻み（10⁻⁴ から 10⁴ まで、10 倍を 20 に分ける。音の短い窓から数列の長い窓まで 1 本の棒で選べるように） */
const PER_TEN = 20
const LEAST = -4
export const WIDTH_STEPS = 8 * PER_TEN

/** 棒の位置 → 窓の幅（有効数字 2 桁） */
export const widthOfStep = (k: number): number => Number((10 ** (LEAST + k / PER_TEN)).toPrecision(2))

/** 窓の幅 → 棒の位置（いちばん近い刻み） */
export const stepOfWidth = (w: number): number => (w > 0 ? Math.min(WIDTH_STEPS, Math.max(0, Math.round((Math.log10(w) - LEAST) * PER_TEN))) : 0)
