// What the pictures are made of. A place is x and y in the card, or the name of something in it (`data-id`).
const asked = new URLSearchParams(location.search);
const look = asked.get('look') || 'dark', language = asked.get('language') || 'en';
document.documentElement.className = look;
document.documentElement.lang = language;

/** A text of the language: `docs/readme/texts/LANGUAGE.md` has them all. */
const t = (key) => {
  const text = window.TEXT[key];
  if (text === undefined) throw new Error('no text is called ' + key);
  return text;
};
/** A number as the language writes it. */
const number = (value, digits = 0) => value.toLocaleString(language, { minimumFractionDigits: digits });
/** What stands between two stars matters. */
const marked = (text) => text.replace(/\*(.+?)\*/g, '<em>$1</em>');

const svg = (wide, high, box, inner) => `<svg width="${wide}" height="${high}" viewBox="${box}" fill="none">${inner}</svg>`;
const BODY = 'M3 3C3.26 2.74 3.62 2.63 3.98 2.7C12.16 4.24 19.86 7.65 26.5 12.67C27.16 13.17 27.4 14.06 27.07 14.82C26.73 15.58 25.92 16.02 25.1 15.87C22.21 15.37 19.29 15.04 16.36 14.9C15.97 14.88 15.58 15.02 15.3 15.3C15.02 15.58 14.88 15.97 14.9 16.36C15.04 19.29 15.37 22.21 15.87 25.1C16.02 25.92 15.58 26.73 14.82 27.07C14.06 27.4 13.17 27.16 12.67 26.5C7.65 19.86 4.24 12.16 2.7 3.98C2.63 3.62 2.74 3.26 3 3Z';
const NEEDLE = 'M6.39 6.39C8.27 7.42 10.57 9.01 14.72 13.16C20.03 18.48 20.89 20.46 22.8 22.8C20.46 20.89 18.48 20.03 13.16 14.72C9.01 10.57 7.42 8.27 6.39 6.39Z';
const LIGHTS = { listens: ['#E6FBFF', '#58D3FF', '#3F7BFF', '#7C54FF', '#E874D2'], waits: ['#FFF8E8', '#FFDC93', '#FFB648', '#FF8A55', '#F0689E'] };

let drawn = 0;
/** Dardo's arrow in its light. */
const arrow = (x, y, state = 'listens', times = 1.75) => {
  const colours = LIGHTS[state], id = `arrow${++drawn}`, side = 72 * times;
  const body = colours.map((colour, i) => `<stop offset="${i / 4}" stop-color="${colour}"/>`).join('');
  const glow = [.55, .28, .09, 0].map((much, i) => `<stop offset="${i / 3}" stop-color="${colours[i > 1 ? 2 : 1]}" stop-opacity="${much}"/>`).join('');
  return `<div class="at" style="left:${x - side / 2}px;top:${y - side / 2}px">${svg(side, side, '-21 -21 72 72', `<defs>
    <linearGradient id="${id}" x1="2.8" y1="2.8" x2="23.8" y2="23.8" gradientUnits="userSpaceOnUse">${body}</linearGradient>
    <radialGradient id="${id}glow" cx="15" cy="15" r="32" gradientUnits="userSpaceOnUse">${glow}</radialGradient></defs>
    <circle cx="15" cy="15" r="32" fill="url(#${id}glow)"/><path d="${BODY}" fill="url(#${id})" stroke="#fff" stroke-opacity=".55" stroke-width=".75" stroke-linejoin="round"/><path d="${NEEDLE}" fill="#fff"/>`)}</div>`;
};
/** The pointer of the Mac: its tip is at the place. */
const pointer = (x, y) => `<div class="at" style="left:${x - 3}px;top:${y - 3}px">${svg(32, 45, '0 0 20 28', '<path d="M2 2v18.500l4.400-4.200 2.900 6.800 3.500-1.500-2.900-6.700h6.100z" fill="#000" stroke="#fff" stroke-width="1.700" stroke-linejoin="round"/>')}</div>`;

const glass = (kind, inner) => ({ kind, inner });
const says = (text) => glass('pill answer', `<span>${marked(text)}</span>`);
const hears = (text, heard) => glass('pill', `<span>${text.slice(0, heard)}<span class="faint">${text.slice(heard)}</span></span>`);
const asks = (text) => glass('asks', `<span>${text}</span><u>${t('word.no')}</u><u class="yes">${t('word.yes')}</u>`);
const stops = (what) => glass('stops', `<p>${what}</p><p>${t('word.cancel').replace(/\*(.+?)\*/, '<u>$1</u>')}</p>`);
/** The arrow beside the pointer, and what it shows. All of it moves to the left when the words are too long for the card. */
const dardo = (x, y, shown, { state, alone } = {}) => {
  const at = typeof x === 'string' ? `data-to="${x}"` : `style="left:${x}px;top:${y}px"`;
  return `<div class="at" data-fits ${at}>${shown ? `<div class="glass ${shown.kind}" style="left:70px;top:56px">${shown.inner}</div>` : ''}${arrow(49, 46, state)}${alone ? '' : pointer(0, 0)}</div>`;
};
const ring = (id, wide, high) => `<div class="at" data-to="${id}"><div class="at" style="left:${-wide / 2}px;top:${-high / 2}px;width:${wide}px;height:${high}px;border-radius:${high / 2}px;border:5px solid #58d3ff;box-shadow:0 0 0 7px rgb(124 84 255 / .45), 0 0 44px rgb(88 211 255 / .6)"></div></div>`;
/** Puts everything in its place, once the letters are there: the words of a language can be long. */
const settle = () => {
  const inCard = (one) => [one.closest('.card'), one.closest('.card').getBoundingClientRect(), one.getBoundingClientRect()];
  // Whatever belongs to something in the card goes to its middle.
  for (const one of document.querySelectorAll('[data-to]')) {
    const [card, all] = inCard(one), on = card.querySelector(`[data-id="${one.dataset.to}"]`);
    if (!on) throw new Error('nothing is called ' + one.dataset.to);
    const its = on.getBoundingClientRect();
    one.style.left = `${its.left - all.left + its.width / 2}px`;
    one.style.top = `${its.top - all.top + its.height / 2}px`;
  }
  // What Dardo shows stays in the card, with some air beside it.
  for (const one of document.querySelectorAll('[data-fits]')) {
    const [, all] = inCard(one), shown = one.querySelector('.glass') || one;
    const over = shown.getBoundingClientRect().right - (all.right - 26);
    // A long question goes to the left under the arrow, alone: the pointer stays on the button.
    if (over > 0 && shown.classList.contains('asks')) [shown.style.left, shown.style.top] = [`${70 - over}px`, '80px'];
    else if (over > 0) one.style.left = `${one.offsetLeft - over}px`;
  }
  // A line of a title stays one line.
  for (const title of document.querySelectorAll('.card h2 span')) {
    const [, all] = inCard(title);
    for (let size = parseFloat(getComputedStyle(title).fontSize); title.getBoundingClientRect().width > all.width - 60; size -= 1) title.style.fontSize = `${size}px`;
  }
};

const app = (name, [x, y, wide, high], inner) => `<div class="window" style="left:${x}px;top:${y}px;width:${wide}px;height:${high}px"><div class="bar"><i style="background:#ff5f57"></i><i style="background:#febc2e"></i><i style="background:#28c840"></i><b>${name}</b></div>${inner}</div>`;
const CHECK = svg(27, 27, '0 0 24 24', '<path d="M5 12.500l4.500 4.500L19 7.500" stroke="currentColor" stroke-width="2.600" stroke-linecap="round" stroke-linejoin="round"/>');
const NOW = svg(27, 27, '1 1 28 28', `<path d="${BODY}" fill="#3F7BFF"/><path d="${NEEDLE}" fill="#fff"/>`);
const list = (x, y, tasks) => `<div class="glass list" data-fits style="left:${x}px;top:${y}px">${tasks.map(([state, text]) => `<div class="task ${state}">${{ done: CHECK, now: NOW }[state] || '<i></i>'}<span>${text}</span></div>`).join('')}</div>`;
