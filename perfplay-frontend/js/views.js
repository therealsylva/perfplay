import { store } from './store.js';
import { createBoardElement, getStatusMessage, createConfirmButton } from './game.js';

const container = document.getElementById('main-container');

export function renderView() {
    container.innerHTML = '';
    const { view, user, currentRoom } = store.state;
    
    console.log("PerfPlay Render: Switching to view:", view);

    if (view === 'LOGIN') renderLogin();
    else if (view === 'DASHBOARD') renderDashboard();
    else if (view === 'GAME') renderGame(currentRoom);
}

function renderLogin() {
    const card = document.createElement('div');
    card.className = 'card';
    card.innerHTML = `
        <h2 class="text-center">PerfPlay</h2>
        <p class="text-center">Minimalist Tic-Tac-Toe</p>
        <input type="text" id="username-input" placeholder="Username" autocomplete="off">
        <input type="password" id="password-input" placeholder="Password" autocomplete="off">
        <button id="btn-login" class="primary">Login</button>
        <button id="btn-register">Create Account</button>
    `;

    container.appendChild(card);

    const loginBtn = document.getElementById('btn-login');
    if (loginBtn) {
        loginBtn.onclick = () => {
            const username = document.getElementById('username-input').value.trim();
            const password = document.getElementById('password-input').value.trim();
            if (username && password) {
                store.socket.send('login', { username, password });
            } else {
                window.showError('Username and password required');
            }
        };
    }

    const registerBtn = document.getElementById('btn-register');
    if (registerBtn) {
        registerBtn.onclick = () => {
            const username = document.getElementById('username-input').value.trim();
            const password = document.getElementById('password-input').value.trim();
            if (username && password) {
                store.socket.send('register', { username, password });
            } else {
                window.showError('Username and password required');
            }
        };
    }
}

function renderDashboard() {
    const { user } = store.state;
    
    // Header
    const header = document.createElement('div');
    header.innerHTML = `
        <div style="display:flex; justify-content:space-between; align-items:center; margin-bottom:20px;">
            <h3>Hello, ${user.username}</h3>
            <button id="btn-logout" style="width:auto; padding:5px 10px; font-size:12px;">Logout</button>
        </div>
    `;
    container.appendChild(header);

    // Stats
    const statsCard = document.createElement('div');
    statsCard.className = 'card';
    statsCard.innerHTML = `
        <h4>Statistics</h4>
        <div class="stat-row"><span>Wins</span><span class="stat-val">${user.wins}</span></div>
        <div class="stat-row"><span>Losses</span><span class="stat-val">${user.losses}</span></div>
    `;
    container.appendChild(statsCard);

    // Actions
    const actionCard = document.createElement('div');
    actionCard.className = 'card';
    actionCard.innerHTML = `
        <h4>Multiplayer</h4>
        <p>Create a room or join a friend via Room Key.</p>
        <button id="btn-create-room" class="primary">Create Room</button>
        <div style="margin: 15px 0; border-top: 1px solid #30363d;"></div>
        <input type="text" id="room-code-input" placeholder="Enter Room Key" style="text-transform:uppercase;">
        <button id="btn-join-room">Join Room</button>
    `;
    container.appendChild(actionCard);

    // BINDINGS - With Debugging
    const createBtn = document.getElementById('btn-create-room');
    if (createBtn) {
        createBtn.onclick = () => {
            console.log("PerfPlay Debug: Create Room button clicked");
            console.log("PerfPlay Debug: Store object:", store);
            console.log("PerfPlay Debug: Store.socket:", store.socket);
            
            try {
                store.socket.send('create_room');
                console.log("PerfPlay Debug: Send command executed successfully");
            } catch (e) {
                console.error("PerfPlay Debug: Error sending message:", e);
            }
        };
    } else {
        console.error("PerfPlay Debug: Create Room button NOT FOUND!");
    }

    const joinBtn = document.getElementById('btn-join-room');
    if (joinBtn) {
        joinBtn.onclick = () => {
            console.log("PerfPlay Debug: Join Room button clicked");
            const code = document.getElementById('room-code-input').value.trim();
            if(code) {
                console.log("PerfPlay Debug: Joining room", code);
                store.socket.send('join_room', { room_id: code });
            } else {
                console.error("PerfPlay Debug: Room code empty");
                window.showError('Room Key required');
            }
        };
    }
    
    const logoutBtn = document.getElementById('btn-logout');
    if (logoutBtn) {
        logoutBtn.onclick = () => {
            window.location.reload();
        };
    }
}

function renderGame(room) {
    if (!room) return;

    const card = document.createElement('div');
    card.className = 'card';
    
    const header = document.createElement('div');
    header.innerHTML = `
        <div style="display:flex; justify-content:space-between; align-items:center; margin-bottom:10px;">
            <span style="font-size:12px; color:#8b949e;">ROOM: <strong style="color:#fff">${room.id.toUpperCase()}</strong></span>
            <button id="btn-leave" style="width:auto; padding:5px 10px; font-size:12px;">Leave</button>
        </div>
        <h3 class="text-center" id="game-status">${getStatusMessage(room)}</h3>
    `;
    card.appendChild(header);

    card.appendChild(createBoardElement(room));

    const confirmBtn = createConfirmButton(room);
    if (confirmBtn) {
        card.appendChild(confirmBtn);
    }

    if (room.status === 'waiting') {
        const invite = document.createElement('div');
        invite.className = 'mt-4 text-center';
        invite.innerHTML = `<p>Share this key with a friend:</p><h2 style="letter-spacing:5px; cursor:pointer;" onclick="navigator.clipboard.writeText('${room.id}')">${room.id}</h2>`;
        card.appendChild(invite);
    }

    container.appendChild(card);

    document.getElementById('btn-leave').onclick = () => {
        store.setState({ view: 'DASHBOARD', currentRoom: null, selectedCell: null });
    };
}

window.showError = function(msg) {
    const toast = document.getElementById('toast');
    if (toast) {
        toast.textContent = msg;
        toast.classList.remove('hidden');
        setTimeout(() => toast.classList.add('hidden'), 3000);
    }
}