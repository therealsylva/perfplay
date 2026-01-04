import { store } from './store.js';

export function createBoardElement(room) {
    const board = document.createElement('div');
    board.className = 'game-board';

    const myTurn = isMyTurn(room);

    room.board.forEach((cell, index) => {
        const cellEl = document.createElement('div');
        let cellClass = `cell ${cell ? cell.toLowerCase() : ''} ${cell ? 'taken' : ''}`;
        
        if (store.state.selectedCell === index) {
            cellClass += ' selected';
        }
        
        cellEl.className = cellClass;

        // Interaction only if game is active, cell is empty, and it's my turn
        if (!cell && room.status === 'playing' && myTurn) {
            cellEl.onclick = () => {
                store.setState({ selectedCell: index });
            };
        }

        board.appendChild(cellEl);
    });

    return board;
}

export function createConfirmButton(room) {
    const myTurn = isMyTurn(room);
    if (!myTurn || store.state.selectedCell === null || room.status !== 'playing') {
        return null;
    }

    const confirmBtn = document.createElement('button');
    confirmBtn.className = 'primary';
    confirmBtn.textContent = 'Confirm Move';
    confirmBtn.style.marginTop = '16px';
    confirmBtn.onclick = () => {
        const selectedCell = store.state.selectedCell;
        store.setState({ selectedCell: null });
        store.socket.send('make_move', {
            room_id: room.id,
            index: selectedCell
        });
    };

    const cancelBtn = document.createElement('button');
    cancelBtn.textContent = 'Cancel';
    cancelBtn.style.marginTop = '8px';
    cancelBtn.onclick = () => {
        store.setState({ selectedCell: null });
    };

    const container = document.createElement('div');
    container.appendChild(confirmBtn);
    container.appendChild(cancelBtn);

    return container;
}

export function getStatusMessage(room) {
    if (room.status === 'waiting') return 'Waiting for opponent...';
    if (room.status === 'finished') {
        if (room.winner) return `Game Over. Winner: ${room.winner}`;
        return 'Game Over. Draw.';
    }

    const myTurn = isMyTurn(room);
    if (myTurn) {
        return `Your turn (${room.turn})`;
    } else {
        return `Opponent's turn (${room.turn})`;
    }
}

function isMyTurn(room) {
    if (!store.state.user || !room) return false;
    if (room.turn === 'X') {
        return room.host === store.state.user.id;
    } else {
        return room.guest === store.state.user.id;
    }
}
