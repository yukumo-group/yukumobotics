// 已标记退役：保留本版界面。下一版由 REST API 提供控件描述，前端负责渲染。
function collectServos() {
  return [...form.querySelectorAll('.servo')].map(row => ({
    calibrated: row.querySelector('[data-servo$=".calibrated"]').checked,
    channel: Number(row.querySelector('[data-servo$=".channel"]').value),
    min_us: Number(row.querySelector('[data-servo$=".min_us"]').value),
    max_us: Number(row.querySelector('[data-servo$=".max_us"]').value),
    mid_us: Number(row.querySelector('[data-servo$=".mid_us"]').value),
    name: row.querySelector('[data-servo$=".name"]').value,
    description: row.querySelector('[data-servo$=".description"]').value,
  }));
}

function servoHead() {
  return `<div class="servo-head">${SERVO_HEADS.map(([, title]) =>
    `<span>${escapeHtml(title)}</span>`
  ).join('')}</div>`;
}

function servoCell(index, key, value) {
  const head = SERVO_HEADS.find(item => item[0] === key);
  return `<label class="cell"><span class="cell-label">${escapeHtml(head[1])}</span>
    <input data-servo="${index}.${key}" value="${escapeHtml(String(value))}"></label>`;
}

function renderServos(list) {
  const box = document.getElementById('servos');
  box.innerHTML = list.map((s, i) => `<div class="servo">
    <label><input type="checkbox" aria-label="已校准" data-servo="${i}.calibrated" ${s.calibrated ? 'checked' : ''}>已校准</label>
    ${servoCell(i, 'channel', s.channel)}
    ${servoCell(i, 'min_us', s.min_us)}
    ${servoCell(i, 'mid_us', s.mid_us)}
    ${servoCell(i, 'max_us', s.max_us)}
    ${servoCell(i, 'name', s.name)}
    ${servoCell(i, 'description', s.description)}
    <button type="button" data-del="${i}">删</button>
  </div>`).join('');
  box.querySelectorAll('.servo').forEach(row => {
    row.oninput = event => {
      const key = event.target.dataset.servo?.split('.')[1];
      if (['channel', 'min_us', 'mid_us', 'max_us'].includes(key)) {
        row.querySelector('[data-servo$=".calibrated"]').checked = false;
      }
    };
  });
  box.querySelectorAll('[data-del]').forEach(btn => btn.onclick = () => {
    cfg.servos = collectServos();
    cfg.servos.splice(Number(btn.dataset.del), 1);
    renderServos(cfg.servos);
  });
}
