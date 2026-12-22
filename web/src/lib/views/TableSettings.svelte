<script lang="ts">
  // 格子の絵と表の ⚙ の項目（文書 25 の FV5）: 並べ方・1 段の幅・番号の始まり・色・マスの字・順に出す
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く。読む側は core/src/views/table.rs）。出す行は features.ts が決める
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()

  /** 整数の点の行（{(x, y) ∈ ℤ² | …}）には、表の項目は要らない */
  const table = $derived(/\\operatorname\{table\}/.test(item.latex))
  /** 選んだ値（無ければ既定の空の文） */
  const chosen = (key: string) => String(item.view?.[key] ?? '')
  /** 既定に戻したら鍵ごと消す（保存する図を小さく保つ） */
  const choose = (key: string, value: string) => onView({ [key]: value || undefined })
  /** 「1 から N まで」の並べ方だけの項目を使える行か（引数の形は計算エンジンが見る。ここでは種類の文で） */
  const lined = $derived(/並べた/.test(item.kind ?? ''))
  /** 番号つきの集合の段・表・行列 */
  const rows = $derived(/の表/.test(item.kind ?? '') && !lined)
</script>

{#snippet select(key: string, label: string, options: [string, string][], disabled = false)}
  <label class="row">
    <span class="name">{label}</span>
    <select value={chosen(key)} {disabled} onchange={(e) => choose(key, e.currentTarget.value)}>
      {#each options as [value, text] (value)}<option {value}>{text}</option>{/each}
    </select>
  </label>
{/snippet}

{#if table}
  <!-- 使えない項目も場所を取ったまま薄くする（選んでも、ほかの項目が動かない） -->
  {@render select('layout', '並べ方', [['', '1 段の幅ごと'], ['spiral', '四角のらせん'], ['golden', '黄金角の渦'], ['circle', '円周を等分'], ['triangle', '三角']], !lined)}
  <label class="row">
    <span class="name">1 段の幅</span>
    <input
      type="text"
      value={chosen('width')}
      placeholder="数かスライダーの名前"
      disabled={!lined}
      onchange={(e) => choose('width', e.currentTarget.value.trim())}
    />
  </label>
  {@render select('color', '色', [['', '自動'], ['class', '値ごと（余りなど）'], ['value', '大きさ'], ['log', '桁の大きさ']])}
  {@render select('write', 'マスの字', [['', '番号'], ['value', '値']], !lined)}
  {@render select('play', '順に出す ▶', [['', 'しない'], ['rows', rows ? '行ごと' : '番号の順'], ...(rows ? ([['cols', '列ごと']] as [string, string][]) : [])])}
  <label class="row">
    <input type="checkbox" checked={item.view?.numbers !== false} onchange={(e) => onView({ numbers: e.currentTarget.checked ? undefined : false })} />
    <span>マスに字を書く</span>
  </label>
  <label class="row">
    <input type="checkbox" checked={item.view?.zero === true} onchange={(e) => onView({ zero: e.currentTarget.checked || undefined })} />
    <span>番号を 0 から始める</span>
  </label>
  <label class="row">
    <input type="checkbox" checked={item.view?.up === true} disabled={!rows} onchange={(e) => onView({ up: e.currentTarget.checked || undefined })} />
    <span>行を下から上へ並べる</span>
  </label>
{/if}

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
  }

  .name {
    flex: 0 0 6em;
  }

  .row select,
  .row input[type='text'] {
    flex: 1 1 0;
    min-width: 0;
  }

  .row:has(:disabled) {
    opacity: 0.5;
  }
</style>
