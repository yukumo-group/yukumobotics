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
    ${servoCell(i, 'channel', s.channel)}
    ${servoCell(i, 'min_us', s.min_us)}
    ${servoCell(i, 'max_us', s.max_us)}
    ${servoCell(i, 'mid_us', s.mid_us)}
    ${servoCell(i, 'name', s.name)}
    ${servoCell(i, 'description', s.description)}
    <button type="button" data-del="${i}">删</button>
  </div>`).join('');
  box.querySelectorAll('[data-del]').forEach(btn => btn.onclick = () => {
    cfg.servos.splice(Number(btn.dataset.del), 1);
    renderServos(cfg.servos);
  });
}
