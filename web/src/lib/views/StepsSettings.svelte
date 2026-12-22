<script lang="ts">
  // 関数の列 F_{n+1}(x) = …（FV11）は、見せる段の数と、前の段をうすく残すか。
  // 反復の歩みの ⚙ の項目（文書 25 の FV4）: 方法（descent は重ねる・orbit は選ぶ）・等高線・番号・小さなグラフの量
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く）。出す行は features.ts が決める
  // 項目は、ほかの項目の値で出し入れしない（押した所の位置が動かないように。docs/ui-layout.md）
  import NumberInput from '../NumberInput.svelte'
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()

  const descent = $derived(/\\operatorname\{descent\}/.test(item.latex))
  /** 関数の列の行（引数 2 つの列は、面の行に重ねる絵として届く） */
  const functions = $derived(/関数の列/.test(item.kind ?? '') || item.scene?.over === true)
  /** 入り切り（既定の値と同じなら消す） */
  const on = (key: string, initial: boolean) => (item.view?.[key] === undefined ? initial : item.view[key] === true || item.view[key] === 'true')
  const put = (key: string, value: boolean, initial: boolean) => onView({ [key]: value === initial ? undefined : value })

  const METHODS = [
    ['gradient', '勾配降下', true],
    ['momentum', '慣性つき（前の 1 歩の向きを残す）', false],
    ['newton', 'ニュートン法（2 階の微分も使う）', false],
    ['coordinate', '座標ごと（1 歩に 1 つの座標だけ）', false],
  ] as const
  const beta = $derived(Number(item.view?.beta ?? 0.9))
  const graph = $derived(String(item.view?.graph ?? 'auto'))
</script>

{#snippet check(key: string, label: string, initial: boolean)}
  <label class="check">
    <input type="checkbox" checked={on(key, initial)} onchange={(e) => put(key, e.currentTarget.checked, initial)} />
    {label}
  </label>
{/snippet}

{#if functions}
<div class="steps-settings">
  <div class="line">
    <span class="label">見せる段の数</span>
    <NumberInput value={Number(item.view?.stages ?? 8)} label="見せる段の数" onChange={(v) => onView({ stages: Math.max(1, Math.floor(v)) === 8 ? undefined : Math.max(1, Math.floor(v)) })} />
  </div>
  {@render check('faint', 'これまでの段をうすく残す', true)}
</div>
{:else}
<div class="steps-settings">
  {#if descent}
    <div role="group" aria-label="方法を重ねる">
      <span class="label">方法を重ねる（色で分ける）</span>
      {#each METHODS as [key, label, initial] (key)}
        {@render check(key, label, initial)}
      {/each}
      <div class="line">
        <span class="label">慣性の強さ β（慣性つきだけ）</span>
        <NumberInput value={beta} label="慣性の強さ β" onChange={(v) => onView({ beta: v === 0.9 ? undefined : v })} />
      </div>
    </div>
    {@render check('contours', 'f の形をうすく敷く（1 変数はグラフ、2 変数は等高線）', true)}
  {:else}
    <label class="line">
      <span class="label">方法</span>
      <select value={item.view?.method === 'newton' ? 'newton' : 'map'} onchange={(e) => onView({ method: e.currentTarget.value === 'newton' ? 'newton' : undefined })}>
        <option value="map">写像を繰り返す p ↦ G(p)</option>
        <option value="newton">G(p) = 0 をニュートン法で解く</option>
      </select>
    </label>
  {/if}
  {@render check('links', '点を線で結ぶ（切ると、点の集まる形が見える）', true)}
  {@render check('numbers', '歩みの番号', true)}
  <label class="line">
    <span class="label">小さなグラフ</span>
    <select value={graph} onchange={(e) => onView({ graph: e.currentTarget.value === 'auto' ? undefined : e.currentTarget.value })}>
      <option value="auto">自動</option>
      {#if descent}<option value="value">f の値</option>{/if}
      <option value="step">1 歩の長さ</option>
      <option value="coords">座標</option>
    </select>
  </label>
  {@render check('log', '小さなグラフの縦を対数にする', false)}
</div>
{/if}

<style>
  .steps-settings {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .check {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .line {
    display: flex;
    align-items: center;
    gap: 8px;
  }
</style>
