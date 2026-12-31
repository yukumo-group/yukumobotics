// 已标记退役：保留本版界面。下一版前端通过设备 REST API 实现遥控。
const statusEl = document.getElementById('status');
const msgEl = document.getElementById('msg');
const speedEl = document.getElementById('speed');
const speedVal = document.getElementById('speedVal');
let holdTimer = 0;
let holdCmd = '';

async function post(body) {
  const res = await fetch('/api/cart', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
  });
  const text = await res.text();
  if (!res.ok) {
    throw new Error(text || ('HTTP ' + res.status));
  }
  return text;
}

async function refresh() {
  try {
    const res = await fetch('/api/cart');
    const data = await res.json();
    const name = data.name ? ' · ' + data.name : '';
    const reply = data.last_reply ? ' · ' + data.last_reply : '';
    const err = data.error ? ' · ' + data.error : '';
    statusEl.textContent = 'BLE ' + data.ble + name + reply + err;
  } catch (err) {
    statusEl.textContent = '状态读取失败';
  }
}

async function send(body) {
  try {
    msgEl.textContent = await post(body);
  } catch (err) {
    msgEl.textContent = String(err.message || err);
    stopHold();
  }
}

function stopHold() {
  if (holdTimer) {
    clearInterval(holdTimer);
    holdTimer = 0;
  }
  if (holdCmd) {
    holdCmd = '';
    send({ cmd: 'STOP' });
  }
}

function startHold(cmd) {
  stopHold();
  holdCmd = cmd;
  const tick = () => send({ cmd: holdCmd || 'STOP' });
  tick();
  holdTimer = setInterval(tick, 150);
}

document.querySelectorAll('[data-hold]').forEach((btn) => {
  const cmd = btn.getAttribute('data-hold');
  btn.addEventListener('pointerdown', (ev) => {
    ev.preventDefault();
    btn.setPointerCapture(ev.pointerId);
    startHold(cmd);
  });
  btn.addEventListener('pointerup', stopHold);
  btn.addEventListener('pointercancel', stopHold);
  btn.addEventListener('lostpointercapture', stopHold);
});

document.getElementById('stop').onclick = () => {
  holdCmd = '';
  if (holdTimer) {
    clearInterval(holdTimer);
    holdTimer = 0;
  }
  send({ cmd: 'STOP' });
};
document.getElementById('motor').onclick = () => {
  send({
    cmd: 'MOTOR',
    left: Number(document.getElementById('left').value),
    right: Number(document.getElementById('right').value),
  });
};
document.getElementById('rgb').onclick = () => {
  send({
    cmd: 'RGB',
    r: Number(document.getElementById('r').value),
    g: Number(document.getElementById('g').value),
    b: Number(document.getElementById('b').value),
  });
};
document.getElementById('connect').onclick = () => send({ cmd: 'CONNECT' });
document.getElementById('beep').onclick = () => send({ cmd: 'BEEP', freq: 1000, ms: 180 });
document.getElementById('ping').onclick = () => send({ cmd: 'PING' });
speedEl.oninput = () => {
  speedVal.textContent = speedEl.value;
};
speedEl.onchange = () => send({ cmd: 'SPEED', speed: Number(speedEl.value) });
window.addEventListener('pagehide', stopHold);
window.addEventListener('beforeunload', stopHold);
refresh();
setInterval(refresh, 1000);
