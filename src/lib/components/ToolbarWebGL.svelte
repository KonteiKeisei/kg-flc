<script lang="ts">
	import * as Popover from "$ui/popover/index.js";

	function checkWebGL() {
		const gl = document.createElement("canvas").getContext("webgl2", {
			powerPreference: "high-performance"
		});
		return {
			webgl: !!gl,
			fast: gl?.getContextAttributes()?.powerPreference === "high-performance"
		};
	}

	const { webgl, fast } = checkWebGL();
</script>

<Popover.Root>
	<Popover.Trigger class="status-button">
		<span class={["size-2 rounded-full", webgl ? "bg-online" : "bg-destructive"]}></span>
		{webgl ? "Graphics OK" : "No 3D graphics"}
	</Popover.Trigger>
	<Popover.Content
		class="w-72 text-sm"
		align="end">
		<p class="font-semibold">Graphics</p>
		<p>
			{webgl
				? "WebGL2 is available, so Foundry can draw its scenes."
				: "WebGL2 is not available, so Foundry can't draw its scenes. Update your graphics driver."}
		</p>
		<p class="text-muted-foreground">
			High-performance GPU: {fast ? "available" : "not available"}
		</p>
	</Popover.Content>
</Popover.Root>
