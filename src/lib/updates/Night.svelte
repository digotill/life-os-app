<!-- What the user asked last night, and the answer. A long one starts short. -->
<script lang="ts">
  let { n }: { n: { question: string; answer: string } } = $props();
  const SHORT = 420;
  const long = $derived(n.answer.length > SHORT * 1.3);
  let all = $state(false);
  const cut = $derived(long && !all ? n.answer.slice(0, SHORT).replace(/\s+\S*$/, "") + " …" : n.answer);
</script>

<div class="pane bare night">
<p class="q">{n.question}</p>
<p class="a">{cut}</p>
{#if long}<button class="btn sm" aria-expanded={all} onclick={() => (all = !all)}>{all ? "Show less" : "Show all"}</button>{/if}
</div>

<style>
  p { margin: 0; overflow-wrap: anywhere; }
  .q { font-family: var(--serif); font-size-adjust: none; font-style: italic; font-size: 30px; line-height: 1.2; text-wrap: balance; }
  .a { margin: 14px 0 12px; max-width: 72ch; font-size: 16.5px; line-height: 1.55; white-space: pre-line; }
  @media (max-width: 720px) { .q { font-size: 23px; } .a { margin-top: 10px; font-size: 16px; } }
</style>
