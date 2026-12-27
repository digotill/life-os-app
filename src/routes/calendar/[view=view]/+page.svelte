<!-- The calendar. The view is the address: /calendar/day, /week, /month and /year. The page itself is lib/calendar/CalendarPage.svelte. -->
<script lang="ts">
  import { page } from "$app/state";
  import { goto } from "$app/navigation";
  import CalendarPage from "$lib/calendar/CalendarPage.svelte";
  import { viewOf } from "$lib/calendar/view";

  const quiet = { keepFocus: true, noScroll: true };
</script>

<CalendarPage
  view={viewOf(page.params.view)}
  onview={(v) => goto(`/calendar/${v}`, quiet)}
  fresh={page.url.searchParams.has("new")}
  onfresh={() => goto(page.url.pathname, { ...quiet, replaceState: true })}
/>
