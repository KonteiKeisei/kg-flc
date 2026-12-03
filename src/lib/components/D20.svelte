<script lang="ts">
	// The die from the KLC logo as plain lines, using the logo's own corners. It takes its colour
	// and size from its class.
	import type { Snippet } from "svelte";
	import type { SVGAttributes } from "svelte/elements";

	let {
		strokeWidth = 8,
		children,
		...rest
	}: SVGAttributes<SVGSVGElement> & { strokeWidth?: number; children?: Snippet } = $props();
</script>

<svg
	viewBox="260 202 734 846"
	fill="none"
	stroke="currentColor"
	stroke-width={strokeWidth}
	stroke-linejoin="round"
	stroke-linecap="round"
	aria-hidden="true"
	{...rest}>
	<path d="M627 222 973 436V812L616 1028 280 812V436Z" />
	<path
		d="M406 497H838L616 857ZM627 222 406 497 280 436M627 222 838 497 973 436M406 497 280 812 616 857 973 812 838 497M616 857V1028" />
	{@render children?.()}
</svg>
