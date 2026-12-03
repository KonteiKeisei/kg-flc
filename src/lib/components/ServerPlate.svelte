<script lang="ts">
	// A server's die, with its first letter on the front face. Lit when the server can be joined.
	import D20 from "$components/D20.svelte";

	let { label, lit = false } = $props<{ label: string; lit?: boolean }>();

	const letter = $derived(
		(Array.from(label.trim())[0] as string | undefined)?.toUpperCase() ?? "?"
	);
</script>

<D20
	strokeWidth={18}
	class={[
		"h-15 w-13 shrink-0 transition-colors duration-500",
		lit ? "neon text-primary" : "text-muted-foreground/35"
	]}>
	<text
		x="621"
		y="682"
		text-anchor="middle"
		font-size="190"
		font-weight="600"
		stroke="none"
		class={lit ? "fill-foreground" : "fill-muted-foreground"}>{letter}</text>
</D20>
