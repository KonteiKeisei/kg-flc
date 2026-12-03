// Sample answers for everything the interface asks the native half (see preview.config.js here).
if (!window.__TAURI_INTERNALS__) {
	const scene = new URLSearchParams(location.search).get("scene") ?? "one";

	const one = [{ id: "a", label: "Keisei", url: "https://play.example.com", notes: "", order: 0 }];
	const many = [
		...one,
		{ id: "b", label: "Friday Night Group", url: "https://friday.example.com", order: 1 },
		{ id: "c", label: "Test World", url: "http://localhost:30000", order: 2 },
		{ id: "d", label: "Tomb Campaign", url: "https://example.forge-vtt.com/game", order: 3 }
	];
	const local = [
		{
			id: "n1",
			label: "Module testing",
			foundryPath: "C:\\Foundry\\resources\\app\\main.js",
			dataPath: "C:\\FoundryData",
			port: 30000,
			order: 0
		}
	];
	const statuses = {
		"play.example.com": { active: true, version: "13.351", system: "dnd5e", users: 0 },
		"friday.example.com": { active: true, version: "13.351", system: "pf2e", users: 5 }
	};

	const stores = {
		"servers.json": { servers: scene === "empty" ? [] : scene === "many" ? many : one },
		"nodeservers.json": { nodeservers: scene === "empty" ? [] : local },
		"settings.json": {
			incognito: false,
			cityMapCache:
				scene === "many" ? { "https://friday.example.com": { bytes: 12e6, pieces: 90 } } : {}
		}
	};
	const rids = [];
	const callbacks = new Map();
	let nextId = 1;
	let tiles = 0;
	let cities = { bytes: 31 * 1048576, pieces: 412 };
	const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

	const commands = {
		"plugin:store|load": ({ path }) => rids.push(path) - 1,
		"plugin:store|get": ({ rid, key }) => {
			const store = stores[rids[rid]] ?? {};
			return [store[key] ?? null, key in store];
		},
		"plugin:store|set": ({ rid, key, value }) => void ((stores[rids[rid]] ??= {})[key] = value),
		"plugin:app|version": () => "1.0.0",
		"asset_cache_stats": () => [(tiles += 40), tiles * 120000],
		"asset_cache_clear": () => (tiles = 0),
		"city_cache_sizes": () => (scene === "empty" ? {} : { "https://play.example.com": cities }),
		"city_cache_clear": async () => {
			await wait(800);
			return (cities = { bytes: 0, pieces: 0 });
		},
		"plugin:updater|check": async () => {
			await wait(600);
			if (scene !== "update") return null;
			return { rid: 99, currentVersion: "1.0.0", version: "1.1.0", body: "", rawJson: {} };
		},
		"plugin:updater|download": async ({ onEvent }) => {
			let index = 0;
			const send = (message) => callbacks.get(onEvent.id)?.({ index: index++, message });
			send({ event: "Started", data: { contentLength: 100 } });
			for (let i = 0; i < 20; i++) {
				await wait(150);
				send({ event: "Progress", data: { chunkLength: 5 } });
			}
			send({ event: "Finished" });
			return 100;
		},
		"plugin:updater|install": () => wait(1e9),
		"plugin:shell|spawn": () => 4242
	};

	window.__TAURI_INTERNALS__ = {
		metadata: { currentWindow: { label: "main" }, currentWebview: { label: "main" } },
		transformCallback(callback) {
			callbacks.set(nextId, callback);
			return nextId++;
		},
		unregisterCallback: (id) => callbacks.delete(id),
		convertFileSrc: (path) => path,
		invoke: async (command, args) => {
			if (!(command in commands)) console.info("[preview]", command, args);
			return commands[command]?.(args ?? {}) ?? null;
		}
	};
	window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener() {} };

	const realFetch = window.fetch.bind(window);
	window.fetch = async (input, init) => {
		const url = new URL(typeof input === "string" ? input : (input.url ?? input), location.href);
		if (!url.pathname.endsWith("/api/status")) return realFetch(input, init);
		await wait(400);
		const status = statuses[url.host];
		if (!status) throw new TypeError("Failed to fetch");
		return new Response(JSON.stringify(status), { status: 200 });
	};
}
