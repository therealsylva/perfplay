import { Socket } from './socket.js';

// Configuration - Dynamic URL
const WS_URL = `ws://${window.location.hostname}:8080/ws`;

// --- DEBUGGING ---
console.log("PerfPlay Debug: Attempting to connect to:", WS_URL);
// ------------------

export const store = {
    socket: new Socket(WS_URL),
    state: {
        user: null,
        currentRoom: null,
        view: 'LOGIN',
        selectedCell: null
    },

    setState(updates) {
        Object.assign(this.state, updates);
        render();
    }
};

// Global Render Trigger
let renderCallback = null;
export function setRenderCallback(cb) {
    renderCallback = cb;
}

function render() {
    if (renderCallback) renderCallback();
}