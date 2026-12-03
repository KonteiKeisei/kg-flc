<script lang="ts">
	import * as Tabs from "$ui/tabs/index.js";

	import D20 from "$components/D20.svelte";
	import MainMenu from "$components/MainMenu.svelte";
	import ToolbarIncognito from "$components/ToolbarIncognito.svelte";

	const TAB =
		"px-4 data-active:bg-primary/15 data-active:text-foreground dark:data-active:bg-primary/15 dark:data-active:border-primary/50 data-active:border-primary/50 data-active:shadow-none!";
</script>

<header class="bg-background border-b">
	<div class="mx-auto grid h-18 max-w-3xl grid-cols-[1fr_auto_1fr] items-center gap-4 px-5">
		<div
			class="flex items-center gap-2.5"
			title="Keisei Lightweight Client">
			<!-- The logo's die, drawn: its artwork is too fine to read this small. -->
			<D20
				strokeWidth={20}
				class="neon text-primary h-12 w-10.5">
				<text
					x="620"
					y="664"
					text-anchor="middle"
					font-size="140"
					font-weight="700"
					stroke="none"
					class="fill-foreground">KG</text>
			</D20>
			<h1 class="text-foreground text-xl font-semibold tracking-[0.14em]">KLC</h1>
		</div>

		<Tabs.List class="h-10! border bg-transparent p-1">
			<Tabs.Trigger
				value="join"
				class={TAB}>Join Server</Tabs.Trigger>
			<Tabs.Trigger
				value="launch"
				class={TAB}>Launch Server</Tabs.Trigger>
		</Tabs.List>

		<div class="flex items-center justify-end gap-1">
			<ToolbarIncognito />
			<MainMenu />
		</div>
	</div>
</header>
