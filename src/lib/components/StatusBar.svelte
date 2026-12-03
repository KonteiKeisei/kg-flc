<script lang="ts">
	import { getVersion } from "@tauri-apps/api/app";

	import * as Popover from "$ui/popover/index.js";
	import * as Kbd from "$ui/kbd/index.js";

	import ToolbarCache from "$components/ToolbarCache.svelte";
	import ToolbarWebGl from "$components/ToolbarWebGL.svelte";
	import { updater } from "$scripts/updater.svelte.js";

	const HOTKEYS = [
		["Toggle fullscreen", "F11"],
		["Zoom in", "+"],
		["Zoom out", "-"],
		["Reset zoom", "0"]
	];

	const updateText = $derived(
		{
			idle: "",
			checking: "Checking for updates",
			current: "Up to date",
			available: `${updater.version} available`,
			downloading: "Downloading update",
			installing: "Installing update",
			failed: updater.error
		}[updater.state]
	);
</script>

<footer class="bg-background text-muted-foreground border-t text-xs">
	<div class="mx-auto flex h-10 max-w-3xl items-center gap-1 px-5">
		<p
			class="mr-auto min-w-0 truncate"
			title={updateText}>
			{#await getVersion() then version}
				<span class="text-foreground font-medium">KLC {version}</span>
			{/await}
			<span class={["ml-2", updater.state === "failed" && "text-destructive"]}>{updateText}</span>
		</p>

		<ToolbarCache />

		<Popover.Root>
			<Popover.Trigger class="status-button">Shortcuts</Popover.Trigger>
			<Popover.Content
				class="w-64 text-sm"
				align="end">
				<p class="font-semibold">In a Foundry window</p>
				<dl class="grid gap-2">
					{#each HOTKEYS as [name, key] (name)}
						<div class="flex items-center justify-between">
							<dt>{name}</dt>
							<dd>
								<Kbd.Group><Kbd.Root>Ctrl</Kbd.Root><Kbd.Root>{key}</Kbd.Root></Kbd.Group>
							</dd>
						</div>
					{/each}
				</dl>
			</Popover.Content>
		</Popover.Root>

		<ToolbarWebGl />
	</div>
</footer>
