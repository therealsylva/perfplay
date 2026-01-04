export class Socket {
    constructor(url) {
        this.url = url;
        this.ws = null;
        this.listeners = {};
    }

    connect() {
        this.ws = new WebSocket(this.url);

        this.ws.onopen = () => {
            console.log('Connected to PerfPlay Backend');
            this.emit('connection_open');
        };

        this.ws.onmessage = (event) => {
            try {
                const msg = JSON.parse(event.data);
                this.emit(msg.type, msg.payload);
            } catch (e) {
                console.error('Invalid JSON received', e);
            }
        };

        this.ws.onclose = () => {
            console.log('Disconnected');
            this.emit('connection_close');
        };

        this.ws.onerror = (error) => {
            console.error('WebSocket Error', error);
            this.emit('error', { message: 'Connection failed. Is the Rust backend running?' });
        };
    }

    send(type, payload = {}) {
        if (this.ws && this.ws.readyState === WebSocket.OPEN) {
            const msg = { type, payload };
            this.ws.send(JSON.stringify(msg));
        } else {
            console.error('Socket is not open');
        }
    }

    on(event, callback) {
        if (!this.listeners[event]) this.listeners[event] = [];
        this.listeners[event].push(callback);
    }

    emit(event, data) {
        if (this.listeners[event]) {
            this.listeners[event].forEach(cb => cb(data));
        }
    }
}