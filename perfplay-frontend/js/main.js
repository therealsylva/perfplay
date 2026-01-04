import { store, setRenderCallback } from './store.js';
import { renderView } from './views.js';

// Create floating X and O symbols
function createFloatingSymbols() {
    const body = document.body;
    const symbols = ['X', 'O'];

    for (let i = 0; i < 15; i++) {
        const symbol = document.createElement('div');
        symbol.className = `floating-symbol ${symbols[i % 2].toLowerCase()}`;
        symbol.textContent = symbols[i % 2];
        symbol.style.left = Math.random() * 100 + 'vw';
        symbol.style.top = Math.random() * 100 + 'vh';
        symbol.style.animationDelay = Math.random() * 10 + 's';
        symbol.style.fontSize = (2 + Math.random() * 3) + 'rem';
        body.appendChild(symbol);
    }
}

// Connect to backend
store.socket.connect();

// Register the render loop
setRenderCallback(renderView);

// Create background symbols
createFloatingSymbols();

// --- Socket Event Handlers ---

store.socket.on('connection_open', () => {
    renderView();
});

store.socket.on('connection_close', () => {
    window.showError('Disconnected from server');
});

store.socket.on('error', (payload) => {
    window.showError(payload.message);
});

store.socket.on('registered', (user) => {
    store.setState({ user, view: 'DASHBOARD' });
});

store.socket.on('logged_in', (user) => {
    store.setState({ user, view: 'DASHBOARD' });
});

store.socket.on('room_created', (payload) => {
    // FIX: Create a temporary room object and switch view to 'GAME'
    // This allows the user to see the big "Waiting for opponent" screen with the Key
    const waitingRoom = {
        id: payload.room_id,
        host: store.state.user.id,
        guest: null,
        board: [null, null, null, null, null, null, null, null, null], // Empty board
        turn: 'X',
        status: 'waiting',
        winner: null
    };
    store.setState({ currentRoom: waitingRoom, view: 'GAME', selectedCell: null });
});

store.socket.on('game_start', (room) => {
    store.setState({ currentRoom: room, view: 'GAME', selectedCell: null });
});

store.socket.on('game_update', (room) => {
    store.setState({ currentRoom: room, selectedCell: null });
    if (room.status === 'finished') {
        // Optional: Refresh logic could go here
    }
});