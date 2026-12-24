import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const source = fs.readFileSync(path.join(here, '..', 'chrome', 'service-worker.js'), 'utf8');

function flush() {
    return new Promise((resolve) => setImmediate(resolve));
}

class FakeWebSocket {
    static CONNECTING = 0;
    static OPEN = 1;
    static CLOSING = 2;
    static CLOSED = 3;

    constructor(url) {
        this.url = url;
        this.readyState = FakeWebSocket.CONNECTING;
        this.sent = [];
        this.onopen = null;
        this.onmessage = null;
        this.onclose = null;
        this.onerror = null;
    }

    send(data) {
        if (this.readyState !== FakeWebSocket.OPEN) {
            throw new Error('WebSocket is not open');
        }
        this.sent.push(data);
    }

    open() {
        this.readyState = FakeWebSocket.OPEN;
        this.onopen?.({});
    }

    fail() {
        this.readyState = FakeWebSocket.CLOSED;
        this.onclose?.({});
    }

    message(data) {
        this.onmessage?.({ data });
    }
}

function createHarness(initialQueue = []) {
    const clock = { now: 1_700_000_000_000 };
    const storage = new Map();
    if (initialQueue.length > 0) storage.set('kokatai.pending', initialQueue);
    const sockets = [];
    const listeners = { tabsActivated: [], alarms: [], startup: [] };
    const timers = new Map();
    let nextTimer = 1;
    const icons = [];

    const chrome = {
        runtime: {
            lastError: null,
            onStartup: { addListener: (fn) => listeners.startup.push(fn) },
        },
        tabs: {
            onActivated: { addListener: (fn) => listeners.tabsActivated.push(fn) },
            onUpdated: { addListener: () => {} },
            query: (_query, callback) => callback([{
                url: 'https://example.com/',
                title: 'Example',
                favIconUrl: 'https://example.com/favicon.ico',
            }]),
        },
        windows: {
            onFocusChanged: { addListener: () => {} },
            getLastFocused: (_options, callback) => callback({ id: 1, focused: true }),
        },
        alarms: {
            create: () => {},
            onAlarm: { addListener: (fn) => listeners.alarms.push(fn) },
        },
        storage: {
            local: {
                get: (key, callback) => {
                    const value = storage.get(key);
                    callback(value === undefined ? {} : { [key]: structuredClone(value) });
                },
                set: (items, callback) => {
                    for (const [key, value] of Object.entries(items)) storage.set(key, structuredClone(value));
                    callback?.();
                },
            },
        },
        action: {
            setIcon: (details) => icons.push(details.path),
        },
    };

    class TestWebSocket extends FakeWebSocket {
        constructor(url) {
            super(url);
            sockets.push(this);
        }
    }

    const sandbox = {
        chrome,
        WebSocket: TestWebSocket,
        console: { log: () => {}, warn: () => {}, error: () => {} },
        Date: { now: () => clock.now },
        setInterval: (fn, ms) => {
            const id = nextTimer++;
            timers.set(id, { fn, ms });
            return id;
        },
        clearInterval: (id) => timers.delete(id),
    };
    vm.runInContext(source, vm.createContext(sandbox), { filename: 'service-worker.js' });

    return {
        clock,
        storage,
        sockets,
        listeners,
        icons,
        runIntervals(ms) {
            for (const [id, timer] of [...timers]) {
                if (timer.ms === ms && timers.has(id)) timer.fn();
            }
        },
    };
}

test('connection loss keeps the record and sends it after reconnecting', async () => {
    const h = createHarness();
    await flush();

    assert.equal(h.sockets.length, 1);
    assert.equal(h.sockets[0].url, 'ws://127.0.0.1:8908/TaiWebSentry');
    h.sockets[0].open();
    assert.equal(h.icons.at(-1), 'icons/socket-active.png');

    h.clock.now += 5_000;
    let socket = h.sockets[0];
    for (let i = 0; i < 5; i++) {
        socket.fail();
        if (i < 4) {
            h.runIntervals(10_000);
            socket = h.sockets.at(-1);
        }
    }

    const pending = h.storage.get('kokatai.pending');
    assert.equal(pending.length, 1);
    assert.equal(pending[0].Url, 'https://example.com/');
    assert.equal(pending[0].Duration, 5);

    h.runIntervals(10_000);
    socket = h.sockets.at(-1);
    socket.open();

    assert.equal(socket.sent.length, 1);
    assert.deepEqual(JSON.parse(socket.sent[0]), pending[0]);
    assert.deepEqual(h.storage.get('kokatai.pending'), []);
});

test('a record saved before a service worker restart is sent after connecting', async () => {
    const record = {
        Url: 'https://persisted.example/',
        Title: 'Persisted',
        Icon: '',
        Duration: 12,
        ActiveTime: 1_700_000_000,
    };
    const h = createHarness([record]);
    await flush();

    assert.equal(h.sockets.length, 1);
    h.sockets[0].open();

    assert.equal(h.sockets[0].sent.length, 1);
    assert.deepEqual(JSON.parse(h.sockets[0].sent[0]), record);
    assert.deepEqual(h.storage.get('kokatai.pending'), []);
});

test('alarm wakes a disconnected extension and starts a new connection attempt', async () => {
    const h = createHarness();
    await flush();

    h.sockets[0].fail();
    assert.equal(h.sockets.length, 1);
    assert.equal(h.listeners.alarms.length, 1);

    h.listeners.alarms[0]({ name: 'kokatai-reconnect' });
    await flush();

    assert.equal(h.sockets.length, 2);
});
