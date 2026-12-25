// The pictures, one for each thing that Dardo can do. The titles and all the words come from the language.
/** `kind`: `half` for two beside each other, `tall`. */
const card = (key, inner, kind = '') => `<section class="card ${kind}" data-picture="${key}"><h2><span>${t(key + '.title')}</span></h2>${inner}</section>`;
const rows = (cells, columns) => `<div class="cells" style="grid-template-columns:${columns}">${cells.join('')}</div>`;

const budget = () => {
  const cell = (text, kind = '') => `<div class="${kind}">${text}</div>`;
  const line = (name, a, b, kind = '') => [cell(name, kind), cell(a, 'number ' + kind), cell(b, 'number ' + kind)];
  const lines = [line('', t('sheet.january'), t('sheet.february'), 'head'), line(t('sheet.rent'), number(1200), number(1200)), line(t('sheet.printing'), '482', '310', ''), line(t('sheet.travel'), '640', '525'), line(t('sheet.photos'), '350', '350')];
  lines[2][1] = `<div class="number lit" data-id="printing">482</div>`;
  return app(t('sheet.name'), [60, 244, 640, 540], rows(lines.flat(), '1.3fr 1fr 1fr'));
};
const chat = ([x, y, wide, high], typed, sent) => app(t('chat.name'), [x, y, wide, high], `<div style="display:flex;flex-direction:column;justify-content:flex-end;gap:12px;height:${high - 52}px;padding:0 30px 26px">
  <div class="bubble">${t('chat.table')}</div><div class="bubble">${t('chat.close')}</div>${sent ? `<div class="bubble" style="background:var(--blue);color:#fff;align-self:flex-end">${sent}</div>` : ''}
  <div style="display:flex;gap:14px;margin-top:8px"><div style="flex:1;height:62px;border-radius:31px;background:var(--soft);padding:0 26px;line-height:62px;font-size:24px;white-space:nowrap;overflow:hidden">${typed}<span class="caret"></span></div>
  <div style="width:62px;height:62px;border-radius:50%;background:var(--blue);display:grid;place-items:center">${svg(32, 32, '0 0 24 24', '<path d="M12 19V5M6 11l6-6 6 6" stroke="#fff" stroke-width="2.200" stroke-linecap="round" stroke-linejoin="round"/>')}</div></div></div>`);
const bottle = svg(90, 106, '0 0 56 66', '<path d="M19 4h18v10l4 8v36a4 4 0 0 1-4 4H19a4 4 0 0 1-4-4V22l4-8z" fill="#3f7bff"/><path d="M19 4h18v10H19z" fill="#1d3f9e"/><path d="M15 34h26v16H15z" fill="#fff"/><path d="M28 37c3 4 4 5.500 4 7a4 4 0 0 1-8 0c0-1.500 1-3 4-7z" fill="#3f7bff"/>');

/** Dardo's own window, as its own code draws it. A language that it is not written in sees the English one. */
const itself = () => `<img class="itself" src="window/${['en', 'es'].includes(language) ? language : 'en'}-${look}.webp">`;

/** What it asks before it pays, as its own code draws it: the example `payments` of mac/stage, `readme`. All of it is as
 * large as the arrow of these pictures, and its arrow points at the button. */
const PAYS = ['en', 'es'], TIMES = 1.36;
const pays = () => `<div class="at" data-to="pay"><img style="position:absolute;left:${-54 * TIMES + 34}px;top:${-46 * TIMES + 16}px;width:${480 * TIMES}px" src="window/pay-${language}-${look}.webp"></div>`;
const ink = `<div style="display:flex;gap:30px;align-items:center;padding-bottom:12px;border-bottom:1px solid var(--line)">${bottle}<div><h3>${t('shop.ink')}</h3><p style="color:var(--dim)">${t('shop.again')}</p></div></div>`;
const shop = () => PAYS.includes(language)
  ? app(t('shop.name'), [90, 236, 780, 760], `<div class="inside" style="padding-top:16px">${ink}
    <div class="line" style="border:0;align-items:center"><span class="button" data-id="pay" style="margin:0">${t('shop.pay')}</span><span>${t('shop.total')} <b style="font-size:29px;margin-left:16px">${t('shop.price')}</b></span></div></div>`) + pays()
  : app(t('shop.name'), [130, 236, 700, 540], `<div class="inside" style="padding-top:16px">${ink}
    <div class="line" style="border:0"><span>${t('shop.total')}</span><b style="font-size:29px">${t('shop.price')}</b></div><span class="button" data-id="pay" style="margin-top:0">${t('shop.pay')}</span></div>`) + dardo('pay', null, asks(t('pay.asks')), { state: 'waits' });

const CARDS = [
  () => card('list', budget() + list(470, 470, [['done', t('list.one')], ['now', t('list.two')], ['', t('list.three')]]) + dardo('printing')),

  () => card('pay', shop(), PAYS.includes(language) ? 'tall' : ''),

  () => card('mouse', app(t('form.name'), [150, 236, 540, 300], `<div class="inside"><div class="field"><span>${t('form.who')}</span>Laura Vidal</div><div class="field"><span>${t('form.people')}</span>12<span class="caret"></span></div></div>`)
    + dardo(300, 392, says(t('mouse.says')), { alone: true }) + app(t('notes.name'), [36, 548, 520, 300], `<div class="inside"><h3>${t('notes.title')}</h3><p style="margin-top:10px">${t('notes.text')}<span class="caret" style="background:#e0a200"></span></p></div>`) + pointer(452, 726), 'half'),

  () => card('write', chat([50, 322, 620, 444], t('write.typed')) + dardo(84, 198, hears(t('write.heard'), Number(t('write.sure')))), 'half'),

  () => card('cancel', app(t('mail.new'), [110, 250, 740, 520], `<div class="inside" style="padding-top:10px"><div class="field"><span>${t('mail.to')}</span>Ana Torres</div><div class="field"><span>${t('mail.subject')}</span>${t('mail.budget')}</div><p style="margin:20px 0 26px">${t('mail.text')}</p><span class="button" data-id="send">${t('mail.send')}</span></div>`) + dardo(480, 446, stops(t('cancel.says')))),

  () => card('where', app(t('settings.name'), [50, 236, 620, 600], `<div class="inside">${[['settings.sleep'], ['settings.bright'], ['settings.colour'], ['settings.night', 'night']].map(([key, id], i) => `<div class="line" style="height:92px"><span>${t(key)}</span><span class="switch${i % 2 ? '' : ' on'}"${id ? ` data-id="${id}"` : ''}></span></div>`).join('')}</div>`) + ring('night', 122, 88) + dardo(446, 648, says(t('where.says'))), 'half'),

  () => card('word', app(t('mail.name'), [110, 400, 580, 420], `<div class="inside">${[['Ana', 'mail.first', '#ef87a2'], ['Pablo', 'mail.second', '#e0a35d'], ['Laura', 'mail.third', '#a08af0']].map(([who, key, colour]) => `<div style="display:flex;gap:18px;align-items:center;height:100px;border-bottom:1px solid var(--line)"><span style="width:58px;height:58px;border-radius:50%;background:${colour};color:#fff;font-weight:700;font-size:26px;display:grid;place-items:center">${who[0]}</span><div><b style="font-size:27px;line-height:34px;display:block">${who}</b><span style="font-size:23px;line-height:31px;color:var(--dim)">${t(key)}</span></div></div>`).join('')}</div>`) + `<div class="glass pill" style="left:50px;top:240px;height:112px;border-radius:56px;padding:0 50px;font-size:58px;font-weight:600">${t('word.short')}<i data-id="after" style="position:absolute;right:-6px;top:84px"></i></div>` + dardo('after', null, says(t('word.says'))), 'half'),

  () => card('home', `<div class="glass" style="left:90px;right:90px;top:268px;height:330px;border-radius:44px"></div>
    <div class="at" style="left:136px;top:330px;width:270px;text-align:center;color:var(--title);font:600 28px/36px var(--letters)"><div style="height:130px;display:grid;place-items:center">${svg(210, 110, '0 0 210 110', [24, 52, 88, 104, 66, 40, 78, 96, 58, 30].map((high, i) => `<rect x="${i * 21}" y="${55 - high / 2}" width="11" height="${high}" rx="5.500" fill="${['#58D3FF', '#52BEFF', '#4BA8FF', '#4592FF', '#3F7BFF', '#5D68FF', '#7C54FF', '#9A5BF0', '#C167E2', '#E874D2'][i]}"/>`).join(''))}</div>${t('home.voice')}</div>
    <div class="at" style="left:136px;top:510px;width:270px;text-align:center;color:var(--quiet);font:500 24px/30px var(--letters)">${t('home.stays')}</div>
    <div class="at" style="left:430px;top:372px">${svg(72, 48, '0 0 72 48', '<path d="M4 24h60M46 6l20 18-20 18" stroke="#6d86ff" stroke-width="6" stroke-linecap="round" stroke-linejoin="round"/>')}</div>
    <div class="at" style="left:528px;top:330px;width:310px;text-align:center;color:var(--title);font:600 28px/36px var(--letters)"><div style="height:130px;display:grid;place-items:center"><span style="background:var(--button);border-radius:22px;padding:16px 26px;font-size:28px;white-space:nowrap">${t('home.words')}</span></div>${t('home.text')}</div>
    <div class="at" style="left:528px;top:510px;width:310px;text-align:center;color:var(--quiet);font:500 24px/30px var(--letters)">${t('home.goes')}</div>`),

  () => card('window', itself()),
];

const logo = () => `<section class="logo" data-picture="logo">${svg(150, 150, '1.6 1.6 26.6 26.6', `<defs><linearGradient id="logo" x1="2.8" y1="2.8" x2="23.8" y2="23.8" gradientUnits="userSpaceOnUse">${LIGHTS.listens.map((colour, i) => `<stop offset="${i / 4}" stop-color="${colour}"/>`).join('')}</linearGradient></defs><path d="${BODY}" fill="url(#logo)"/><path d="${NEEDLE}" fill="${look === 'dark' ? '#0d1117' : '#fff'}"/>`)}<b>Dardo</b></section>`;
CARDS.unshift(logo);

/* How it works, on the ground of the page: three signs, and what each of them means. */
const steps = () => {
  const line = `<linearGradient id="steps" x1="0" y1="0" x2="1" y2="1"><stop stop-color="#58D3FF"/><stop offset=".5" stop-color="#3F7BFF"/><stop offset="1" stop-color="#9A5BF0"/></linearGradient>`;
  const sign = (inner) => svg(168, 132, '0 0 168 132', `<defs>${line}</defs>${inner}`);
  const signs = [
    sign([30, 62, 100, 118, 78, 46, 86, 104, 60, 32].map((high, i) => `<rect x="${4 + i * 16.500}" y="${66 - high / 2}" width="9" height="${high}" rx="4.500" fill="${['#58D3FF', '#52BEFF', '#4BA8FF', '#4592FF', '#3F7BFF', '#5D68FF', '#7C54FF', '#9A5BF0', '#C167E2', '#E874D2'][i]}"/>`).join('')),
    sign('<path d="M14 40V26a14 14 0 0 1 14-14h16M124 12h16a14 14 0 0 1 14 14v14M154 92v14a14 14 0 0 1-14 14h-16M44 120H28a14 14 0 0 1-14-14V92" stroke="url(#steps)" stroke-width="8" stroke-linecap="round"/><path d="M38 66c12-20 28-30 46-30s34 10 46 30c-12 20-28 30-46 30S50 86 38 66z" stroke="url(#steps)" stroke-width="8" stroke-linejoin="round"/><circle cx="84" cy="66" r="13" fill="#3F7BFF"/>'),
    sign('<circle cx="84" cy="66" r="54" stroke="url(#steps)" stroke-width="8"/><path d="M60 67l17 17 32-35" stroke="url(#steps)" stroke-width="10" stroke-linecap="round" stroke-linejoin="round"/>'),
  ];
  const then = svg(48, 48, '0 0 56 56', '<path d="M10 28H44M30 14L44 28L30 42" stroke="#6d86ff" stroke-width="5" stroke-linecap="round" stroke-linejoin="round"/>');
  return `<section class="steps" data-picture="how">${['say', 'look', 'do'].map((step, i) => `${i ? `<i>${then}</i>` : ''}<div>${signs[i]}<h4>${t('how.' + step)}</h4><p>${t(`how.${step}.text`)}</p></div>`).join('')}</section>`;
};
CARDS.splice(1, 0, steps);
