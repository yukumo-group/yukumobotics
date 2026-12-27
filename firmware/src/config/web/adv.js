const ADV_GROUPS = [
  { name: '高级', ids: ['pins', 'tools', 'context'] },
];

function advancedHtml(data) {
  let tabs = '';
  let panels = '';
  const ids = [];
  for (const group of ADV_GROUPS) {
    tabs += `<div class="tab-group advanced"><span class="tab-group-name">${group.name}</span>`;
    for (const section of group.ids) {
      ids.push(section);
      tabs += `<button type="button" data-tab="${section}">${labelOf(section)}</button>`;
      panels += advancedPanel(section, data);
    }
    tabs += '</div>';
  }
  return { tabs, panels, ids };
}

const PIN_GROUPS = [
  { id: 'general', title: 'General', enable: null, pins: ['i2c_sda', 'i2c_scl', 'i2c_baud_khz'] },
  { id: 'ws2812', title: 'WS2812', enable: 'ws2812', pins: ['led'], disabled: '状态灯' },
  { id: 'boot', title: 'BOOT', enable: 'boot', pins: ['boot'], disabled: 'BOOT 取消本轮' },
  { id: 'inmp441', title: 'INMP441', enable: 'inmp441', pins: ['inmp441_sck', 'inmp441_ws', 'inmp441_sd'], disabled: '唤醒、录音和识别' },
  { id: 'max98357a', title: 'MAX98357A', enable: 'max98357a', pins: ['max98357a_bclk', 'max98357a_lrc', 'max98357a_din', 'max98357a_sd'], disabled: '播报' },
  { id: 'pca9685', title: 'PCA9685', enable: 'pca9685', pins: ['pca9685_oe'], disabled: 'pose 和 animation' },
  { id: 'mpr121', title: 'MPR121', enable: 'mpr121', pins: ['mpr121_irq'], disabled: '触摸反馈' },
  { id: 'mpu6050', title: 'MPU6050', enable: 'mpu6050', pins: ['mpu6050_int'], disabled: '姿态探测' },
  { id: 'ld017', title: 'LD017', enable: 'ld017', pins: ['ld017_a_out', 'ld017_b_out', 'ld017_b_sda', 'ld017_b_scl'], disabled: '雷达反馈' },
];

function pinsPanel(data) {
  const pins = data.pins || {};
  const devices = data.devices || {};
  const groups = PIN_GROUPS.map(group => {
    const on = !group.enable || devices[group.enable] !== false;
    const enable = group.enable
      ? `<label><input data-path="devices.${group.enable}" data-device="${group.id}" type="checkbox" ${on ? 'checked' : ''}>启用</label>`
      : '';
    const offHint = group.disabled
      ? `<p class="device-off">将禁用：${escapeHtml(group.disabled)}</p>`
      : '';
    const fields = group.pins.map(key => field(['pins', key], pins[key])).join('');
    return `<div class="device-group${on ? '' : ' off'}" data-device-group="${group.id}"><div class="device-head"><h3>${escapeHtml(group.title)}</h3>${enable}</div>${offHint}${fields}</div>`;
  }).join('');
  return `<section class="panel" data-panel="pins"><h2>针脚</h2>
    <p class="note">按设备编组。General 是共用 I2C，不算外围设备。GPIO1、18、47 始终保留。改错针脚可能导致设备失效。</p>
    ${groups}</section>`;
}

function syncDeviceGroup(box) {
  const group = box.closest('[data-device-group]');
  if (group) group.classList.toggle('off', !box.checked);
}

function advancedPanel(section, data) {
  const prompts = data.prompts || {};
  if (section === 'pins') {
    return pinsPanel(data);
  }
  if (section === 'context') {
    return `<section class="panel" data-panel="context"><h2>上下文</h2>
      <p class="note">这里只管理当前对话历史。清空会丢掉多轮记忆。</p>
      <div class="history-bar"><span class="field-title">当前对话</span><button type="button" id="clear-context">清空历史</button></div>
      <pre id="history" class="history">当前没有对话历史</pre></section>`;
  }
  return `<section class="panel" data-panel="tools"><h2>工具</h2>
    <p class="note">每个工具一份 prompt，发给模型决定何时调用。下一轮生效。</p>
    ${field(['prompts', 'speak'], prompts.speak || '')}
    ${field(['prompts', 'set_led'], prompts.set_led || '')}
    ${field(['prompts', 'pose'], prompts.pose || '')}
    ${field(['prompts', 'animation'], prompts.animation || '')}</section>`;
}

function bindAdvanced() {
  const toggle = document.getElementById('adv');
  if (localStorage.getItem('fumo-adv') === '1') document.body.classList.add('show-adv');
  toggle.classList.toggle('active', document.body.classList.contains('show-adv'));
  toggle.onclick = () => {
    const on = document.body.classList.toggle('show-adv');
    localStorage.setItem('fumo-adv', on ? '1' : '0');
    toggle.classList.toggle('active', on);
    if (!on && ['pins', 'tools', 'context'].includes(tab)) showTab('secrets');
  };
  const clear = document.getElementById('clear-context');
  if (clear) {
    clear.onclick = async () => {
      const res = await fetch('/api/context', { method: 'POST' });
      status.textContent = await res.text();
      loadContext();
    };
  }
  form.querySelectorAll('[data-device]').forEach(box => {
    box.onchange = () => syncDeviceGroup(box);
  });
}

async function loadContext() {
  const box = document.getElementById('history');
  if (!box) return;
  try {
    const res = await fetch('/api/context');
    const items = await res.json();
    box.textContent = items.length
      ? items.map(item => `${item.role}：${item.text}`).join('\n')
      : '当前没有对话历史';
  } catch (err) {
    box.textContent = '读不到对话历史';
  }
}
