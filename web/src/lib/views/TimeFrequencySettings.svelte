<script lang="ts">
  // 時間と周波数の図・尺度の図・自己相関の ⚙ の項目（文書 30 の DF8）。計算の側は core/src/views/time_frequency.rs（鍵の名前の一覧はその頭）
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く）。出す行は features.ts の signalKind が決める
  // どの関数の行にも出るので、欄はひとまとめに畳んでおく。開いた中では、使わない項目も消さずに薄くする
  // （図を選び直しても、ほかの項目の位置が動かない。docs/ui-layout.md）
  import { untrack } from 'svelte'
  import EditableValue from '../EditableValue.svelte'
  import { signalKind } from './features'
  import { stepOfWidth, TF_ON, widthOfStep, WIDTH_STEPS } from './timeFrequency'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  const kind = $derived(signalKind(item) ?? 'function')
  const terms = $derived(kind === 'terms')
  /** 使っている行は、開いた形から始める（その後は自分で開け閉めする） */
  let open = $state(untrack(() => TF_ON.some((k) => item.view?.[k])))

  const text = (key: string, initial: string) => String(item.view?.[key] ?? initial)
  const num = (key: string, initial: number) => {
    const v = Number(item.view?.[key] ?? initial)
    return Number.isFinite(v) ? v : initial
  }
  const put = (key: string, value: string | number, initial: string | number) => onView({ [key]: value === initial ? undefined : value })

  const map = $derived(text('tfMap', ''))
  const stft = $derived(map === 'stft')
  const cwt = $derived(map === 'cwt')
  const width = $derived(num('tfWidth', 1))
  const color = $derived(text('tfScale', 'db') === 'linear' ? 'linear' : text('tfZero', 'max') === 'one' ? 'one' : 'max')
  const acf = $derived(item.view?.tfAcf === true)
  const related = $derived(acf || text('tfWith', '').trim() !== '')
  const setColor = (v: string) => onView({ tfScale: v === 'linear' ? 'linear' : undefined, tfZero: v === 'one' ? 'one' : undefined })
</script>

{#snippet value(key: string, label: string, initial: number, off: boolean, hint = '')}
  <div class="row" class:off>
    <span class="name" title={hint || undefined}>{label}</span>
    <EditableValue chars={8} value={num(key, initial)} {label} onChange={(v) => put(key, v, initial)} {...field(`view.${key}`)} />
  </div>
{/snippet}

{#snippet choice(key: string, label: string, options: readonly (readonly [string, string])[], off: boolean)}
  <label class="row" class:off>
    <span class="name">{label}</span>
    <select value={text(key, options[0][0])} onchange={(e) => put(key, e.currentTarget.value, options[0][0])}>
      {#each options as [v, name] (v)}<option value={v}>{name}</option>{/each}
    </select>
  </label>
{/snippet}

<details class="tf-settings" bind:open>
  <summary>時間と周波数・自己相関</summary>
  {@render choice('tfMap', '色の図', [['', '出さない'], ['stft', '時間と周波数（窓をずらす）'], ['cwt', '尺度の図（ウェーブレット）']], false)}
  {#if kind === 'curve'}
    {@render choice('tfPart', '調べる値', [['y', '縦の成分 y(t)'], ['x', '横の成分 x(t)'], ['xy', '2 つをまとめて x + iy（回る向きが周波数の符号）']], !stft && !cwt && !related)}
  {/if}
  <div class="row" class:off={!stft}>
    <span class="name">窓の幅</span>
    <input
      type="range"
      min="0"
      max={WIDTH_STEPS}
      step="1"
      value={stepOfWidth(width)}
      aria-label="窓の幅（狭いほど時間が、広いほど周波数が細かい）"
      oninput={(e) => onView({ tfWidth: widthOfStep(e.currentTarget.valueAsNumber) })}
    />
    <EditableValue chars={6} value={width} label="窓の幅" onChange={(v) => v > 0 && onView({ tfWidth: v })} {...field('view.tfWidth')} />
  </div>
  {@render choice('tfWindow', '窓の種類', [['hann', 'ハン（ふつうはこれ）'], ['gauss', 'ガウス（時間と周波数の広がりの積が最小）'], ['rect', '四角（切り取るだけ。裾が広がる）']], !stft)}
  {@render value('tfUnit', '縦の 1 の周波数', 1, !stft, '速い波（音など）は、大きくすると図に収まります')}
  {@render choice('tfWave', '当てる波', [['morlet', 'モルレー（波の数が決まる）'], ['mexican', 'メキシカンハット（山 1 つ）']], !cwt)}
  {@render value('tfCycles', '波の速さ ω₀', 6, !cwt || text('tfWave', 'morlet') !== 'morlet', 'モルレーだけ。大きいほど周波数が、小さいほど時間が細かい')}
  <label class="row" class:off={!stft && !cwt}>
    <span class="name">色の目盛り</span>
    <select value={color} onchange={(e) => setColor(e.currentTarget.value)}>
      <option value="max">dB（0 = 図の中の最大値）</option>
      <option value="one">dB（0 = 大きさ 1）</option>
      <option value="linear">そのままの大きさ</option>
    </select>
  </label>
  {@render value('tfFloor', '見せる幅（dB）', 60, (!stft && !cwt) || color === 'linear')}
  <p class="hint">図の点を動かすか図を押すと、その時刻の窓とスペクトルを式の下に表示します</p>
  <label class="row">
    <input type="checkbox" checked={acf} onchange={(e) => onView({ tfAcf: e.currentTarget.checked || undefined })} />
    自己相関（式の下のグラフ）
  </label>
  <label class="row">
    <span class="name">相互相関の相手</span>
    <input type="text" value={text('tfWith', '')} placeholder="ほかの行の名前（g・b）" autocapitalize="off" autocomplete="off" spellcheck="false" onchange={(e) => onView({ tfWith: e.currentTarget.value.trim() || undefined })} />
  </label>
  {@render value('tfLag', 'ずらす長さ', 0, !related, '0 は自動')}
  {@render choice('tfDivide', '相関の割り方', [['', '自動'], ['n', '全部の個数で割る'], ['overlap', '重なる組の数で割る']], !related)}
  <label class="row" class:off={!related}>
    <input type="checkbox" checked={item.view?.tfDraw === true} onchange={(e) => onView({ tfDraw: e.currentTarget.checked || undefined })} />
    相関を図にも重ねる（横がずらす長さ）
  </label>
  {#if terms}
    {@render value('tfN', '使う項の数', 0, map === '' && !related, '初めの項から。0 は見えている項（少なければ 256 個）')}
  {:else}
    <div class="row" class:off={map === '' && !related}>
      <span class="name" title="左右が同じなら、見えている範囲">調べる区間</span>
      <EditableValue chars={5} value={num('tfFrom', 0)} label="調べる区間の左の端" onChange={(v) => put('tfFrom', v, 0)} {...field('view.tfFrom')} />
      <span>〜</span>
      <EditableValue chars={5} value={num('tfTo', 0)} label="調べる区間の右の端" onChange={(v) => put('tfTo', v, 0)} {...field('view.tfTo')} />
    </div>
  {/if}
</details>

<style>
  summary {
    min-height: 32px;
    line-height: 32px;
    font-size: 13px;
    cursor: pointer;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    font-size: 13px;
  }
  .name {
    flex: 0 0 8em;
  }
  .row select,
  .row input[type='text'],
  .row input[type='range'] {
    flex: 1 1 0;
    min-width: 0;
  }
  .off {
    opacity: 0.5;
  }
  .hint {
    margin: 0;
    font-size: 12px;
    color: var(--muted);
  }
</style>
