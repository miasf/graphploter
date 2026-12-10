<script lang="ts">
  // 3D のフラクタル（メンガーのスポンジ・マンデルバルブ）の行の ⚙ の「面の塗り方」（文書 3 の I2。deMaterial.ts の setDePaint）。
  // 既定は式の色を光線の歩数で暗くする（I3）。歩数か軌道の罠の値を、F8 の共通の配色の表（fractalColor.ts）に写して塗れる。
  // 塗り方を切り替えても下の項目の位置が動かないように、配色・写し方の項目は塗り方にかかわらずいつも出す（docs/ui-layout.md）
  import PaletteStrip from './PaletteStrip.svelte'
  import { DE_STEPS_PERIOD } from './deMaterial'
  import { PAINT_DEFAULTS, paintLook } from './fractalColor'
  import type { FractalOptions, PaletteSpec } from './types'

  let {
    fractal,
    onFractal,
  }: {
    fractal: FractalOptions | undefined
    onFractal: (patch: FractalOptions) => void
  } = $props()

  const look = $derived(paintLook(fractal))
  const main = $derived<PaletteSpec>(fractal?.palette ?? 'hue')
  const mode = $derived(fractal?.paint3d ?? 'solid')
  const period = $derived(typeof fractal?.period === 'number' && fractal.period > 0 ? fractal.period : DE_STEPS_PERIOD)
  const num = (v: number) => Number.isFinite(v)
</script>

<div class="paint">
  <div class="complex-mode">
    <span class="label">面の塗り方</span>
    <select
      value={mode}
      aria-label="3D のフラクタルの面の塗り方"
      onchange={(e) => {
        const v = e.currentTarget.value
        onFractal({ paint3d: v === 'steps' || v === 'trap' ? v : undefined })
      }}
    >
      <option value="solid">式の色（光線の歩数で暗く）</option>
      <option value="steps">光線の歩数を配色で</option>
      <option value="trap">軌道の罠を配色で</option>
    </select>
  </div>
  <div class="label">配色</div>
  <!-- 式の色のまま配色を選んだら、歩数で塗る（選んだ色がすぐ見えるように。IFS の点の配色と同じ） -->
  <PaletteStrip value={main} label="3D のフラクタルの面の配色" onChange={(s) => onFractal({ palette: s === 'hue' ? undefined : s, paint3d: fractal?.paint3d ?? 'steps' })} />
  <div class="checks">
    <label class="check">
      <input type="checkbox" checked={fractal?.reverse === true} onchange={(e) => onFractal({ reverse: e.currentTarget.checked ? true : undefined })} />
      向きを逆に
    </label>
    <label class="check">
      <input type="checkbox" checked={fractal?.clamp === true} onchange={(e) => onFractal({ clamp: e.currentTarget.checked ? true : undefined })} />
      端で止める（繰り返さない）
    </label>
    <label class="check">
      <input type="checkbox" checked={fractal?.log === true} onchange={(e) => onFractal({ log: e.currentTarget.checked ? true : undefined })} />
      対数の目盛り（歩数）
    </label>
  </div>
  <div class="grid2">
    <label>
      <span>歩数の周期</span>
      <input
        type="number"
        min="0"
        step="any"
        value={period}
        aria-label="歩数の周期（何歩で配色を 1 周するか）"
        onchange={(e) => {
          const v = e.currentTarget.valueAsNumber
          if (num(v) && v > 0) onFractal({ period: v === DE_STEPS_PERIOD ? undefined : v })
        }}
      />
      <span>歩</span>
    </label>
    <label>
      <span>罠の帯の数</span>
      <input
        type="number"
        min="0"
        step="any"
        value={look.bands}
        aria-label="罠の帯の数（距離 1 あたり）"
        onchange={(e) => {
          const v = e.currentTarget.valueAsNumber
          if (num(v) && v > 0) onFractal({ bands: v === PAINT_DEFAULTS.bands ? undefined : v })
        }}
      />
    </label>
    <label>
      <span>色のずれ</span>
      <input
        type="number"
        step="0.05"
        value={look.shift}
        aria-label="色のずれ（0〜1）"
        onchange={(e) => {
          const v = e.currentTarget.valueAsNumber
          if (num(v)) onFractal({ shift: v - Math.floor(v) || undefined })
        }}
      />
    </label>
    <label>
      <span>段の数</span>
      <input
        type="number"
        min="0"
        step="1"
        value={look.steps}
        aria-label="段の数（0 でなめらか）"
        onchange={(e) => {
          const v = Math.round(e.currentTarget.valueAsNumber)
          if (num(v)) onFractal({ steps: v >= 1 ? v : undefined })
        }}
      />
    </label>
  </div>
  <p class="hint">
    光線の歩数: 面に着くまでに進んだ回数（凹み・穴の奥・縁をかすめた所ほど多い）を「歩数の周期」で割って配色に写します（このときは歩数で暗くしません）。
    軌道の罠: 当たった点の軌道が原点に最も近づいた距離（マンデルバルブは z₁, z₂, … の |z| の最小。メンガーのスポンジは深さごとに小さな立方体の格子へ折り返した点の、格子の角からの距離の最小）を、
    距離 1 あたり「帯の数」回、配色を 1 周させて塗ります（凹みは歩数で暗くします）。光の当て方はどの塗り方でも同じです
  </p>
</div>

<style>
  .paint {
    display: grid;
    gap: 6px;
  }
  .label {
    color: var(--muted);
  }
  .complex-mode {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 8px;
  }
  .complex-mode .label {
    white-space: nowrap;
  }
  .complex-mode select {
    min-width: 0;
    max-width: 100%;
    font: inherit;
    padding: 2px 4px;
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    background: var(--bg);
    color: var(--text);
  }
  .check {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--text);
    cursor: pointer;
  }
  .checks {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 14px;
  }
  .grid2 {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 12px;
  }
  .grid2 label {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .grid2 span {
    color: var(--muted);
  }
  .grid2 input[type='number'] {
    width: 5em;
  }
  .hint {
    margin: 0;
    font-size: 11px;
    color: var(--muted);
  }
</style>
