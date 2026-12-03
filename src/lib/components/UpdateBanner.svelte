<script lang="ts">
	import { open } from "@tauri-apps/plugin-shell";

	import { Button } from "$ui/button/index.js";
	import { nodeStatus } from "$scripts/nodelauncher.svelte.js";
	import { RELEASES_URL, updater } from "$scripts/updater.svelte.js";

	const busy = $derived(updater.state === "downloading" || updater.state === "installing");
</script>

{#if updater.state === "available" || busy}
	<div
		class="border-primary/50 bg-primary/10 border-b backdrop-blur-md"
		role="status">
		<div class="mx-auto flex max-w-3xl items-center gap-4 px-5 py-2.5 text-sm">
			<div class="min-w-0 flex-1">
				{#if updater.state === "installing"}
					<p class="text-foreground font-medium">Installing KLC {updater.version}</p>
					<p class="text-muted-foreground">KLC will close and open again.</p>
				{:else if busy}
					<p class="text-foreground font-medium">
						Downloading KLC {updater.version}{updater.progress === null
							? ""
							: `, ${updater.progress}%`}
					</p>
					<p class="text-muted-foreground">KLC will close when the download is done.</p>
				{:else}
					<p class="text-foreground font-medium">KLC {updater.version} is available</p>
					<p class={updater.error ? "text-destructive" : "text-muted-foreground"}>
						{updater.error ||
							(nodeStatus.value.launched
								? "Updating closes KLC, every open Foundry window and the server it is running."
								: "Updating closes KLC and every open Foundry window.")}
					</p>
				{/if}
			</div>
			{#if !busy}
				<Button
					variant="ghost"
					onclick={() => open(RELEASES_URL)}>What's new</Button>
				<Button onclick={() => updater.install()}>Update</Button>
			{/if}
		</div>
	</div>
{/if}
