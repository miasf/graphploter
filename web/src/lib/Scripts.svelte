<script lang="ts">
  // 計算エンジンの説明の文。`T_{ijk}`・`Γ^k` は下付き・上付きの字で出す（行の高さは変えない）
  import { scriptPieces } from './noteText'
  let { text }: { text: string } = $props()
</script>

{#each scriptPieces(text) as p, k (k)}{#if p.at === 'sub'}<sub>{p.text}</sub>{:else if p.at === 'sup'}<sup>{p.text}</sup>{:else}{p.text}{/if}{/each}

<style>
  sub,
  sup {
    font-size: 0.8em;
    line-height: 0;
  }
</style>
