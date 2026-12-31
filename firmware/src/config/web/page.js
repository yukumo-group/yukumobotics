// 已标记退役：保留本版界面。下一版由 REST API 提供控件描述，前端负责渲染。
const form = document.getElementById('form');
const status = document.getElementById('status');
let cfg = null;
let tab = '';

const LABELS = {
  utterance: '语句',
  wake: '唤醒',
  wifi: 'Wi-Fi',
  asr: 'ASR',
  deepseek: 'DeepSeek',
  agent: 'Agent',
  speech: '语音',
  tts: '合成',
  led: 'LED',
  feedback: '反馈',
  web_port: '网页',
  secrets: '密钥',
  servos: '舵机',
  pins: '针脚',
  context: '上下文',
  tools: '工具',
};

const TAB_GROUPS = [
  { name: '接入', ids: ['secrets'] },
  { name: '硬件', ids: ['servos', 'led', 'feedback'] },
  { name: '对话', ids: ['deepseek', 'speech', 'tts', 'agent'] },
  { name: '听音', ids: ['utterance', 'wake', 'asr'] },
  { name: '网络', ids: ['wifi', 'web_port'] },
];

const ROLE_GROUPS = [
  { name: '触发', roles: ['Trigger'] },
  { name: '执行', roles: ['Actuator'] },
  { name: '模型', roles: ['Llm', 'Asr', 'Tts'] },
];

let modules = [];
let hardware = [];
let moduleFields = new Map();
let hardwareSettings = new Set();

function hint(id) {
  const text = HINTS[id];
  return text ? `<small class="hint">${escapeHtml(text)}</small>` : '';
}

function field(path, value, descriptor) {
  const id = path.join('.');
  descriptor = descriptor || moduleFields.get(id);
  let input;
  if (typeof value === 'boolean') {
    input = `<input data-path="${id}" type="checkbox" ${value ? 'checked' : ''}>`;
  } else if (typeof value === 'string' && (value.length > 80 || path[0] === 'prompts')) {
    input = `<textarea data-path="${id}">${escapeHtml(value)}</textarea>`;
  } else if (Array.isArray(value) && value.length === 3 && value.every(n => typeof n === 'number')) {
    input = `<input data-path="${id}" value="${value.join(',')}">`;
  } else {
    input = `<input data-path="${id}" value="${escapeHtml(String(value))}">`;
  }
  if (descriptor?.fixed != null) {
    input = input.replace('<input ', '<input readonly ');
  }
  const title = descriptor?.title || TITLES[id] || path[path.length - 1];
  return `<label><span class="field-title">${escapeHtml(title)}</span>${input}${descriptor?.hint ? `<small class="hint">${escapeHtml(descriptor.hint)}</small>` : hint(id)}</label>`;
}

function escapeHtml(text) {
  return text.replace(/[&<>"']/g, ch => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[ch]));
}

function labelOf(id) {
  return LABELS[id] || id;
}

function showTab(id) {
  tab = id;
  form.querySelectorAll('[data-tab]').forEach(btn => btn.classList.toggle('active', btn.dataset.tab === id));
  form.querySelectorAll('[data-panel]').forEach(panel => panel.classList.toggle('active', panel.dataset.panel === id));
  if (id === 'context') loadContext();
}

function sectionBody(section, value) {
  if (value && typeof value === 'object' && !Array.isArray(value)) {
    return Object.entries(value)
      .filter(([key]) => !hardwareSettings.has(`${section}.${key}`) && !(section === 'deepseek' && key === 'prompt'))
      .map(([key, item]) => field([section, key], item)).join('');
  }
  return field([section], value);
}

function panelHtml(section, data) {
  if (section === 'secrets') return secretsPanel(data.secrets || {});
  if (section === 'agent') {
    return `<section class="panel" data-panel="agent"><h2>Agent</h2>${field(['prompts', 'role'], (data.prompts || {}).role || '')}${sectionBody('agent', data.agent)}</section>`;
  }
  if (section === 'servos') {
    return `<section class="panel" data-panel="servos"><h2>舵机</h2><p>断开舵机电源后配置。逐轴确认通道、中位及机械限位后再勾选。未校准轴无 PWM。单位 µs，最小值 &lt; 中间 &lt; 最大值。保存后重启生效。</p><div class="servo-table">${servoHead()}<div id="servos"></div></div><button type="button" id="add">添加舵机</button></section>`;
  }
  return `<section class="panel" data-panel="${section}"><h2>${labelOf(section)}</h2>${sectionBody(section, data[section])}</section>`;
}

function groupsFromModules(data) {
  if (!modules.length) return TAB_GROUPS;
  const used = new Set(['secrets']);
  const groups = [{ name: '接入', ids: ['secrets'] }];
  for (const group of ROLE_GROUPS) {
    const ids = [];
    for (const module of modules) {
      if (!group.roles.includes(module.role)) continue;
      for (const section of module.sections) {
        if (!section || used.has(section)) continue;
        if (section !== 'servos' && !(section in data)) continue;
        used.add(section);
        ids.push(section);
      }
    }
    if (ids.length) groups.push({ name: group.name, ids });
  }
  const rest = TAB_GROUPS.flatMap(group => group.ids).filter(id => !used.has(id) && (id === 'servos' || id in data));
  if (rest.length) groups.push({ name: '其他', ids: rest });
  return groups;
}

function render(data) {
  cfg = data;
  cfg.devices = cfg.devices || {};
  cfg.pins = cfg.pins || {};
  const ids = [];
  let tabs = '';
  let panels = '';
  for (const group of groupsFromModules(data)) {
    const present = group.ids.filter(id => id === 'secrets' || id === 'servos' || id in data);
    if (!present.length) continue;
    tabs += `<div class="tab-group"><span class="tab-group-name">${group.name}</span>`;
    for (const section of present) {
      ids.push(section);
      tabs += `<button type="button" data-tab="${section}">${labelOf(section)}</button>`;
      panels += panelHtml(section, data);
    }
    tabs += '</div>';
  }
  const adv = advancedHtml(data);
  ids.push(...adv.ids);
  form.innerHTML = `<div class="tabs">${tabs}${adv.tabs}<button type="button" id="adv">高级设置</button></div>${panels}${adv.panels}`;
  form.querySelectorAll('[data-tab]').forEach(btn => btn.onclick = () => showTab(btn.dataset.tab));
  renderServos(data.servos || []);
  document.getElementById('add').onclick = () => {
    cfg.servos = collectServos();
    const channel = Array.from({length:16}, (_, n) => n).find(n => !cfg.servos.some(a => a.channel === n));
    if (channel === undefined) return;
    cfg.servos.push({channel,calibrated:false,min_us:1400,max_us:1600,mid_us:1500,name:`axis${channel}`,description:''});
    renderServos(cfg.servos);
  };
  bindAdvanced();
  showTab(ids.includes(tab) ? tab : ids[0]);
}

function secretsPanel(secrets) {
  const row = (key, extra) =>
    `<label><span class="field-title">${key}</span><input data-secret="${key}" ${extra}>${hint('secrets.' + key)}</label>`;
  return `<section class="panel" data-panel="secrets"><h2>密钥</h2>
    ${row('wifi_ssid', `value="${escapeHtml(secrets.wifi_ssid || '')}"`)}
    ${row('wifi_pass', 'type="password" placeholder="留空则保持原密码" autocomplete="new-password"')}
    ${row('voice_api_key', 'type="password" placeholder="留空则保持原密钥" autocomplete="new-password"')}
    ${row('deepseek_api_key', 'type="password" placeholder="留空则保持原密钥" autocomplete="new-password"')}
    ${row('aqtk10_dev_key', 'type="password" placeholder="留空则保持原密钥" autocomplete="new-password"')}
  </section>`;
}

function setPath(obj, path, raw, sample) {
  const keys = path.split('.');
  let cur = obj;
  for (let i = 0; i < keys.length - 1; i++) cur = cur[keys[i]];
  const key = keys[keys.length - 1];
  if (typeof sample === 'boolean') cur[key] = raw;
  else if (typeof sample === 'number') cur[key] = Number(raw);
  else if (Array.isArray(sample)) cur[key] = String(raw).split(',').map(n => Number(n.trim()));
  else cur[key] = raw;
}

function collect() {
  const next = JSON.parse(JSON.stringify(cfg));
  form.querySelectorAll('[data-path]').forEach(el => {
    const path = el.dataset.path;
    const sample = path.split('.').reduce((acc, key) => acc[key], cfg);
    const raw = el.type === 'checkbox' ? el.checked : el.value;
    setPath(next, path, raw, sample);
  });
  next.servos = collectServos();
  delete next.battery_startup_mv;
  next.secrets = {
    wifi_ssid: form.querySelector('[data-secret="wifi_ssid"]').value,
    wifi_pass: form.querySelector('[data-secret="wifi_pass"]').value,
    voice_api_key: form.querySelector('[data-secret="voice_api_key"]').value,
    deepseek_api_key: form.querySelector('[data-secret="deepseek_api_key"]').value,
    aqtk10_dev_key: form.querySelector('[data-secret="aqtk10_dev_key"]').value,
  };
  return next;
}

async function load() {
  try {
    const [data, declarations, groups] = await Promise.all(
      ['/api/config', '/api/modules', '/api/hardware'].map(async url => {
        const response = await fetch(url);
        if (!response.ok) throw new Error(url);
        return response.json();
      })
    );
    modules = declarations;
    hardware = groups;
    moduleFields = new Map(modules.flatMap(module => module.fields.map(field => [field.path, field])));
    hardwareSettings = new Set(groups.flatMap(group => group.settings.map(field => field.path)));
    render(data);
    status.textContent = '已读取';
  } catch (err) {
    status.textContent = '读取配置失败：' + err.message;
  }
}

document.getElementById('save').onclick = async () => {
  const res = await fetch('/api/config', { method: 'PUT', headers: {'Content-Type':'application/json'}, body: JSON.stringify(collect()) });
  status.textContent = await res.text();
};
document.getElementById('reload').onclick = load;
const resetDlg = document.getElementById('resetDlg');
document.getElementById('reset').onclick = () => resetDlg.showModal();
document.getElementById('resetCancel').onclick = () => resetDlg.close();
document.getElementById('resetOk').onclick = async () => {
  resetDlg.close();
  const res = await fetch('/api/config/reset', { method: 'POST' });
  status.textContent = await res.text();
  if (res.ok) await load();
};
load();
