export function playerName() {
    return sessionStorage.getItem("quillnblade-name") || "Player";
}

export function playerSession() {
    const name = playerName();
    const key = "quillnblade-session:" + name;
    let id = localStorage.getItem(key);
    if (!id) {
        id = Array.from(crypto.getRandomValues(new Uint8Array(16)), byte =>
            byte.toString(16).padStart(2, "0")).join("");
        localStorage.setItem(key, id);
    }
    return id;
}

export async function sendGameRequest(body, timeoutMs) {
    const response = await fetch("/game", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body,
        signal: AbortSignal.timeout(timeoutMs),
    });
    if (!response.ok) throw new Error("Game relay unavailable");
    return response.text();
}

export function delay(ms) {
    return new Promise(resolve => setTimeout(resolve, ms));
}

export function browserBaseline() {
    return new URLSearchParams(window.location.search).has("baseline");
}

export function browserAssetRoot() {
    return window.quillnbladeAssetRoot || "assets";
}

export function useProceduralTraveler() {
    return new URLSearchParams(window.location.search).get("baseline") === "procedural";
}

export function reportBrowserBaseline(report, firstUpdate) {
    if (firstUpdate) {
        performance.mark("qnb-first-update");
        const load = performance.measure("qnb-client-startup", "qnb-client-load", "qnb-first-update");
        console.info("QNB browser startup", { milliseconds: load.duration, browser: navigator.userAgent });
        return;
    }
    const resources = performance.getEntriesByType("resource")
        .filter(entry => /quillnblade\.(js|wasm)|quillnblade_bg\.wasm|\/assets\//.test(entry.name))
        .map(({ name, transferSize, encodedBodySize }) => ({ name, transferSize, encodedBodySize }));
    console.info(report, resources);
}
