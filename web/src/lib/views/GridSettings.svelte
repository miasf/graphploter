<script lang="ts">
  // 格子の漸化式の ⚙ の項目（文書 25 の FV22）: 段の数・変わらなくなるまで・広さ・端・色・升の字・▶
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く。読む側は core/src/views/grid.rs）。出す行は features.ts が決める。
  // 項目は、ほかの項目の値で出し入れしない（押した所の位置が動かないように。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  const kind = $derived(item.kind ?? '')
  /** 端から埋めた表の行・初めの段や端の行（絵の無い行）・升が横 1 列の格子か */
  const table = $derived(/端から埋めた表/.test(kind))
  const quiet = $derived(/初めの段|端の行/.test(kind))
  const single = $derived(/横に \d+ 個の升/.test(kind))
  const chosen = (key: string) => String(item.view?.[key] ?? '')
  const choose = (key: string, value: string) => onView({ [key]: value || undefined })
  /** 数の設定（計算エンジンが覚えさせた広さは文で入っている） */
  const num = (key: string, fallback: number) => {
    const v = Number(item.view?.[key] ?? fallback)
    return Number.isFinite(v) ? v : fallback
  }
</script>

{#snippet number(key: string, label: string, fallback: number, least = -Infinity)}
  <EditableValue chars={6} value={num(key, fallback)} {label} onChange={(v) => onView({ [key]: Math.max(least, Math.round(v)) })} {...field(`view.${key}`)} />
{/snippet}

{#snippet select(key: string, label: string, options: [string, string][])}
  <label class="row">
    <span class="name">{label}</span>
    <select value={chosen(key)} onchange={(e) => choose(key, e.currentTarget.value)}>
      {#each options as [value, text] (value)}<option {value}>{text}</option>{/each}
    </select>
  </label>
{/snippet}

{#snippet check(key: string, label: string, initial: boolean)}
  <label class="row">
    <input
      type="checkbox"
      checked={item.view?.[key] === undefined ? initial : String(item.view[key]) === 'true'}
      onchange={(e) => onView({ [key]: e.currentTarget.checked === initial ? undefined : e.currentTarget.checked })}
    />
    <span>{label}</span>
  </label>
{/snippet}

{#if quiet}
  <p class="hint">広さ・段の数・色は、段の行（表なら {'D(i, j) = …'} の行）の ⚙ にあります</p>
{:else if table}
  <div class="row"><span class="name">行の数</span>{@render number('rows', '行の数', 11, 1)}</div>
  <div class="row"><span class="name">列の数</span>{@render number('cols', '列の数', 11, 1)}</div>
  {@render select('play', '埋める ▶', [['', '決まる順（左上から）'], ['rows', '行ごと'], ['cols', '列ごと'], ['none', '出さない']])}
  {@render select('color', '色', [['', '自動'], ['class', '値ごと'], ['value', '大きさ'], ['log', '桁の大きさ']])}
  {@render check('numbers', 'マスに値を書く', true)}
{:else}
  <div class="row"><span class="name">段の数</span>{@render number('steps', '段の数', 40, 0)}</div>
  {@render check('settle', '変わらなくなるまで進める（繰り返しに入ったら止まる）', false)}
  <div class="row">
    <span class="name">広さ（横）</span>{@render number('i0', '横の番号の始まり', -10)}<span>〜</span>{@render number('i1', '横の番号の終わり', 10)}
  </div>
  {#if !single}
    <div class="row">
      <span class="name">広さ（縦）</span>{@render number('j0', '縦の番号の始まり', -10)}<span>〜</span>{@render number('j1', '縦の番号の終わり', 10)}
    </div>
  {/if}
  {@render select('edge', '端の外', [['', '0 とみなす'], ['wrap', '反対側につなぐ（輪）'], ['copy', '端の値を写す']])}
  {@render select('color', '色', [['', '自動'], ['class', '値ごと'], ['value', '大きさ'], ['log', '桁の大きさ']])}
  {#if single}
    {@render check('play', '段を順に出す ▶', true)}
    {@render check('up', '段を下から上へ積む', false)}
  {:else}
    {@render select('mark', '変わった升の印', [['', '自動（少ないとき）'], ['on', '出す'], ['off', '出さない']])}
  {/if}
  {@render check('numbers', '升に値を書く', true)}
{/if}

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
  }

  .name {
    flex: 0 0 7em;
  }

  .row select {
    flex: 1 1 0;
    min-width: 0;
  }
</style>
