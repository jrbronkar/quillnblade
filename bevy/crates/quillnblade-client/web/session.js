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
