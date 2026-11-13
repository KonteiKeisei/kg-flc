// KG FLC: injected into every Foundry window before page scripts run.
(() => {
	if (window.__kgFlcInit) return;
	window.__kgFlcInit = true;

	// --- Exact camera/mic selection -------------------------------------------
	// Foundry and LiveKit request the chosen device as a *preference*
	// (`deviceId: "abc"` or `{ ideal: "abc" }`). Chromium is then free to pick a
	// different camera that better matches the requested resolution, which is
	// why the Insta360 Virtual Camera got swapped for the raw Insta360 Link 2.
	// Here a preferred device becomes a required one. If that device can't be
	// opened, the original request is retried so you never end up with no video.
	const md = navigator.mediaDevices;
	if (md && typeof md.getUserMedia === "function") {
		const original = md.getUserMedia.bind(md);

		const pin = (track) => {
			if (!track || typeof track !== "object") return track;
			let id = track.deviceId;
			if (id && typeof id === "object" && !Array.isArray(id)) {
				if (id.exact !== undefined) return track;
				id = id.ideal;
			}
			if (Array.isArray(id)) id = id.length === 1 ? id[0] : undefined;
			if (typeof id !== "string" || !id || id === "default") return track;
			return { ...track, deviceId: { exact: id } };
		};

		const patched = async function getUserMedia(constraints) {
			if (!constraints || typeof constraints !== "object") return original(constraints);
			const pinned = { ...constraints, video: pin(constraints.video), audio: pin(constraints.audio) };
			try {
				return await original(pinned);
			} catch (err) {
				if (err && (err.name === "OverconstrainedError" || err.name === "NotFoundError")) {
					console.warn("[KG FLC] exact device unavailable, falling back", err);
					return original(constraints);
				}
				throw err;
			}
		};

		try {
			Object.defineProperty(md, "getUserMedia", { value: patched, configurable: true, writable: true });
		} catch {
			md.getUserMedia = patched;
		}
	}
})();
