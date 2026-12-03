// The maps kept on this PC. KG Realms tiles are kept by KLC itself (src-tauri/src/asset_cache.rs).
// KG Cities keeps its maps in the game page, one cache per server, so KLC only learns that size, or
// clears it, while that server is open (src-tauri/src/city_cache.rs). In between it shows the last
// size it was told.
import { invoke } from "@tauri-apps/api/core";

import { PersistedStore, STORE_FILES } from "$scripts/storage.svelte.js";

type CitySize = { bytes: number; pieces: number };
type CitySizes = Record<string, CitySize>;

const CHECK_EVERY = 5000;

const citySizes = new PersistedStore<CitySizes>(STORE_FILES.settings, "cityMapCache", {});

class MapCache {
	realms = $state({ files: 0, bytes: 0 });
	/** Servers open now, whose city maps can be cleared. */
	#open = $state<string[]>([]);
	#checking = false;

	/** City maps per server: { origin, host, bytes, open }. */
	cities = $derived(
		Object.entries(citySizes.current)
			.filter(([, size]) => size.bytes > 0)
			.map(([origin, size]) => ({
				origin,
				host: origin.replace(/^https?:\/\//, ""),
				bytes: size.bytes,
				open: this.#open.includes(origin)
			}))
			.sort((a, b) => a.host.localeCompare(b.host))
	);

	total = $derived(this.realms.bytes + this.cities.reduce((sum, c) => sum + c.bytes, 0));

	/** Keep the sizes current: maps are saved while they load in a Foundry window. */
	start() {
		const refresh = () => void this.refresh();
		refresh();
		const timer = setInterval(() => document.hidden || refresh(), CHECK_EVERY);
		window.addEventListener("focus", refresh);
		return () => {
			clearInterval(timer);
			window.removeEventListener("focus", refresh);
		};
	}

	async refresh() {
		if (this.#checking) return;
		this.#checking = true;
		try {
			const [files, bytes] = await invoke<[number, number]>("asset_cache_stats");
			this.realms = { files, bytes };
			const sizes = await invoke<CitySizes>("city_cache_sizes");
			this.#open = Object.keys(sizes);
			this.#remember(sizes);
		} catch (error) {
			console.warn("Could not read the map cache sizes:", error);
		} finally {
			this.#checking = false;
		}
	}

	async clearRealms() {
		await invoke("asset_cache_clear");
		await this.refresh();
	}

	async clearCities(origin: string) {
		this.#remember({ [origin]: await invoke<CitySize>("city_cache_clear", { origin }) });
	}

	#remember(sizes: CitySizes) {
		const known = citySizes.current;
		const changed = Object.entries(sizes).some(
			([origin, size]) => size.bytes !== (known[origin]?.bytes ?? 0)
		);
		if (changed) citySizes.current = { ...known, ...sizes };
	}
}

export const mapCache = new MapCache();
