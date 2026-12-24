//  ws心跳间隔
const TEN_SECONDS_MS = 10 * 1000;
//  检查当前网页的间隔
const CHECK_MS = 1000;
//  一直停在同一个网页时，每隔这么久记一次（关掉浏览器最多丢这么多）
const RECORD_MS = 60 * 1000;
//  重连失败次数进入睡眠状态
const RECONNECTFAIL_SLEEP = 5;
//  没送出去的记录最多留多少条
const FAIL_MAX = 500;
//  Tai WS服务器URL
const WSURL = 'ws://127.0.0.1:8908/TaiWebSentry';
//  定时唤醒 service worker 的 alarm 名称
const RECONNECT_ALARM = 'kokatai-reconnect';
//  待补发记录在 chrome.storage.local 中的键
const QUEUE_KEY = 'kokatai.pending';

let webSocket = null;
let isConnected = false;
let isConnecting = false;
let reconnectTimerId = null;
let keepAliveTimerId = null;
//  是否处于睡眠状态（来源Tai通知）
let isSleep = false;
//  正在计时的网页 { url, title, icon, startTime }；null：浏览器不在前台，或不计时
let activePage = null;
//  重连失败次数
let reconnectFail = 0;
//  没送出去的记录，连上后补发
let notifyFailList = [];
//  最近一次检查的编号
let lastCheck = 0;
let initPromise = null;

/**
 * 初始化插件（入口）
 * 只执行一次：先从本地存储恢复待补发记录，再建立连接。
 */
function init() {
    if (initPromise) return initPromise;
    initPromise = (async () => {
        await loadQueue();
        try {
            chrome.alarms.create(RECONNECT_ALARM, { periodInMinutes: 1 });
        } catch (e) {
            console.warn('Failed to create reconnect alarm', e);
        }
        connect();
        checkPage();
        setInterval(checkPage, CHECK_MS);
    })();
    return initPromise;
}

/**
 * 读取上次没送出去的记录
 */
function loadQueue() {
    return new Promise((resolve) => {
        try {
            chrome.storage.local.get(QUEUE_KEY, (items) => {
                if (chrome.runtime.lastError) {
                    resolve();
                    return;
                }
                const saved = items && items[QUEUE_KEY];
                if (Array.isArray(saved)) {
                    notifyFailList = saved.slice(-FAIL_MAX);
                }
                resolve();
            });
        } catch (e) {
            console.warn('Failed to load pending records', e);
            resolve();
        }
    });
}

/**
 * 把待补发记录写入本地存储，service worker 被回收后也能继续补发
 */
function saveQueue() {
    try {
        chrome.storage.local.set({ [QUEUE_KEY]: notifyFailList }, () => {
            // 读取 lastError，避免控制台出现未检查的扩展错误
            void chrome.runtime.lastError;
        });
    } catch (e) {
        console.warn('Failed to save pending records', e);
    }
}

/**
 * 连接Tai
 */
function connect() {
    if (isConnecting || (webSocket && (webSocket.readyState === WebSocket.CONNECTING || webSocket.readyState === WebSocket.OPEN))) {
        return;
    }
    isConnecting = true;
    let ws;
    try {
        ws = new WebSocket(WSURL);
    } catch (e) {
        isConnecting = false;
        console.warn('Failed to create WebSocket', e);
        onDisconnected();
        return;
    }
    webSocket = ws;
    ws.onopen = () => {
        if (webSocket !== ws) return;
        isConnecting = false;
        isConnected = true;
        isSleep = false;
        reconnectFail = 0;
        clearReconnectTimer();
        chrome.action.setIcon({ path: 'icons/socket-active.png' });
        keepAlive();
        console.log('Connected to Tai');
        drainQueue();
    };
    ws.onmessage = (event) => {
        if (webSocket !== ws) return;
        console.log(event.data);
        if (event.data === 'sleep') {
            //  Tai：离开 / 锁屏 / 暂停 / 睡眠，结算当前网页并停止计时
            isSleep = true;
            endPage();
            console.log('Tai: away, stop counting');
        } else if (event.data === 'wake') {
            //  Tai：恢复计时，从现在起重新统计当前网页（不用等切换标签页）
            isSleep = false;
            console.log('Tai: back, count again');
            checkPage();
        }
    };
    ws.onclose = () => {
        if (webSocket !== ws) return;
        webSocket = null;
        isConnected = false;
        isConnecting = false;
        clearKeepAlive();
        chrome.action.setIcon({ path: 'icons/socket-inactive.png' });
        console.warn('Lost the connection to Tai');
        onDisconnected();
    };
    ws.onerror = () => {
        if (webSocket === ws) {
            console.warn('WebSocket connection error');
        }
    };
}

/**
 * 连接断开后的统一处理：累计失败次数，连续失败后暂停计时，并安排重连
 */
function onDisconnected() {
    reconnectFail++;
    if (reconnectFail >= RECONNECTFAIL_SLEEP && !isSleep) {
        isSleep = true;
        endPage();
    }
    startAutoReConnect();
}

function clearReconnectTimer() {
    if (reconnectTimerId !== null) {
        clearInterval(reconnectTimerId);
        reconnectTimerId = null;
    }
}

function startAutoReConnect() {
    if (reconnectTimerId !== null) return;
    reconnectTimerId = setInterval(() => {
        if (!isConnected) {
            console.log('Connecting to Tai again');
            connect();
        }
    }, TEN_SECONDS_MS);
}

/**
 * 保持心跳，防止插件掉线
 */
function clearKeepAlive() {
    if (keepAliveTimerId !== null) {
        clearInterval(keepAliveTimerId);
        keepAliveTimerId = null;
    }
}

function keepAlive() {
    clearKeepAlive();
    keepAliveTimerId = setInterval(() => {
        if (isConnected && webSocket && webSocket.readyState === WebSocket.OPEN) {
            console.log('ping');
            try {
                webSocket.send('ping');
            } catch (e) {
                console.warn('Ping failed', e);
            }
        } else {
            clearKeepAlive();
        }
    }, TEN_SECONDS_MS);
}

/**
 * 补发待发送记录。发送失败的记录留在队首，下次连接继续发。
 */
function drainQueue() {
    if (!isConnected || !webSocket || webSocket.readyState !== WebSocket.OPEN) return;
    let sent = false;
    while (notifyFailList.length > 0) {
        try {
            webSocket.send(JSON.stringify(notifyFailList[0]));
        } catch (e) {
            console.warn('Failed to send pending record', e);
            break;
        }
        notifyFailList.shift();
        sent = true;
    }
    if (sent) saveQueue();
}

//  Chrome functions

//  切换标签页、网页加载、切换窗口时马上检查一次，不等下一秒
chrome.tabs.onActivated.addListener(() => checkPage());
chrome.tabs.onUpdated.addListener((tabId, changeInfo, tab) => {
    if (tab.active) checkPage();
});
chrome.windows.onFocusChanged.addListener(() => checkPage());

//  service worker 可能被浏览器回收：用 alarm 定时唤醒，保证 Tai 恢复后能重连
chrome.alarms.onAlarm.addListener((alarm) => {
    if (alarm.name !== RECONNECT_ALARM) return;
    init().then(() => {
        if (!isConnected) connect();
    });
});

//  浏览器启动时唤醒 service worker，初始化连接与定时器
chrome.runtime.onStartup.addListener(() => {
    init();
});

/**
 * 用户正在看的标签页：有焦点的那个浏览器窗口里选中的那一个
 * @returns {Promise<ChromeTab|null>} null：浏览器不在前台
 */
function getFocusedTab() {
    return new Promise((resolve) => {
        chrome.windows.getLastFocused({}, (w) => {
            //  没有打开的窗口时会有 lastError，读一下避免报错
            if (chrome.runtime.lastError || !w || !w.focused) return resolve(null);
            chrome.tabs.query({ active: true, windowId: w.id }, (tabs) => {
                resolve(chrome.runtime.lastError || !tabs ? null : tabs[0] ?? null);
            });
        });
    });
}


//  Tai functions

/**
 * 看一眼用户现在在看哪个网页，和正在计时的不一样就结算、换成新的
 */
async function checkPage() {
    const check = ++lastCheck;
    const tab = await getFocusedTab();
    //  等结果时又开始了一次检查，以新的为准
    if (check !== lastCheck) return;
    const url = !isSleep && tab && tab.url ? tab.url : '';

    if (!url || !activePage || activePage.url !== url) {
        endPage();
        if (url) {
            activePage = { url, title: tab.title, icon: tab.favIconUrl, startTime: Date.now() };
        }
        return;
    }
    //  标题和图标在网页加载完才有
    activePage.title = tab.title || activePage.title;
    activePage.icon = tab.favIconUrl || activePage.icon;
    if (Date.now() - activePage.startTime >= RECORD_MS) {
        const page = activePage;
        const seconds = endPage();
        activePage = { ...page, startTime: page.startTime + seconds * 1000 };
    }
}

/**
 * 结算正在计时的网页并通知 Tai
 * @returns {Number} 记了多少秒
 */
function endPage() {
    if (!activePage) return 0;
    const { url: Url, title: Title, icon: Icon, startTime } = activePage;
    activePage = null;
    const Duration = Math.floor((Date.now() - startTime) / 1000);
    if (Duration <= 0) return 0;
    notifyTai({ Url, Title, Icon, Duration, ActiveTime: Math.floor(startTime / 1000) });
    return Duration;
}

/**
 * 通知Tai更新数据
 * @param {*} data 统计数据 { Url, Title, Icon, Duration, ActiveTime }
 */
function notifyTai(data) {
    console.log('notify', data);
    if (isConnected && webSocket && webSocket.readyState === WebSocket.OPEN) {
        try {
            webSocket.send(JSON.stringify(data));
            return;
        } catch (e) {
            console.warn('Failed to send record', e);
        }
    }
    notifyFailList.push(data);
    if (notifyFailList.length > FAIL_MAX) notifyFailList.shift();
    saveQueue();
    console.log('failList', notifyFailList);
}

init();
