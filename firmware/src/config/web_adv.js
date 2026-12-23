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

function advancedPanel(section, data) {
  const prompts = data.prompts || {};
  if (section === 'pins') {
    return `<section class="panel" data-panel="pins"><h2>针脚</h2>
      <p class="note">改错针脚可能导致设备失效。保存后需重启。</p>
      ${sectionBody('pins', data.pins || {})}</section>`;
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
