<script lang="ts">
	import * as Tooltip from "$ui/tooltip/index.js";
	import { HatGlassesIcon } from "@lucide/svelte";

	import { buttonVariants } from "$ui/button/index.js";
	import { cn } from "$lib/utils.js";
	import { incognito } from "$scripts/settings.svelte.js";
</script>

<Tooltip.Root>
	<Tooltip.Trigger
		onclick={() => (incognito.current = !incognito.current)}
		aria-label="Incognito"
		aria-pressed={incognito.current}
		class={cn(
			buttonVariants({ variant: "ghost", size: incognito.current ? "lg" : "icon-lg" }),
			incognito.current && "bg-primary/15 text-primary hover:bg-primary/20 hover:text-primary"
		)}>
		<HatGlassesIcon class="size-5" />
		{#if incognito.current}Incognito{/if}
	</Tooltip.Trigger>
	<Tooltip.Content>
		<div class="max-w-64">
			<p class="font-semibold">Incognito is {incognito.current ? "on" : "off"}</p>
			<p>
				When it's on, new Foundry windows open with a separate, fresh login. Use it to join the same
				server as a second user, such as a player next to your GM window.
			</p>
		</div>
	</Tooltip.Content>
</Tooltip.Root>
