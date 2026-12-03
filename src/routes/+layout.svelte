<script lang="ts">
	import { onMount } from "svelte";
	import "../app.css";

	import { ModeWatcher } from "mode-watcher";
	import { registerShortcuts } from "$scripts/shortcuts.svelte.js";
	import { updater } from "$scripts/updater.svelte.js";
	import D20 from "$components/D20.svelte";
	import Header from "$components/Header.svelte";
	import StatusBar from "$components/StatusBar.svelte";
	import UpdateBanner from "$components/UpdateBanner.svelte";
	import * as Tabs from "$ui/tabs/index.js";
	import * as Tooltip from "$ui/tooltip/index.js";

	onMount(() => {
		registerShortcuts().catch((error) => console.warn("Shortcuts are not available:", error));
		return updater.start();
	});

	let { children } = $props();
	let tab = $state<"join" | "launch">("join");
</script>

<ModeWatcher />

<Tooltip.Provider>
	<Tabs.Root
		bind:value={tab}
		class="relative isolate flex h-dvh flex-col gap-0 overflow-hidden">
		<D20
			strokeWidth={2.5}
			class="text-primary/20 dark:text-primary/15 pointer-events-none absolute -right-20 -bottom-10 -z-10 h-130" />
		<Header />
		<UpdateBanner />
		<div class="min-h-0 flex-1 [scrollbar-gutter:stable_both-edges] overflow-y-auto">
			{@render children?.()}
		</div>
		<StatusBar />
	</Tabs.Root>
</Tooltip.Provider>
