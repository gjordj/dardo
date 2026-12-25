// The charts. They have no ground of their own: the page shows through.
const SHORT = { dark: { bar: '#5b8cff', other: '#6b7385' }, light: { bar: '#2f62f0', other: '#a3abbb' } }[look];
/** One bar, `share` of the width long, with its value behind it. */
const bar = (share, value, isOurs, wide, high = 34) => `<div style="display:flex;align-items:center;height:${high + 6}px"><div style="width:${Math.max(share * wide, 6)}px;height:${high}px;border-radius:0 7px 7px 0;background:${isOurs ? SHORT.bar : SHORT.other}"></div><span class="value"${isOurs ? ' style="font-weight:700"' : ''}>${value}</span></div>`;
const chart = (key, inner) => `<section class="chart" data-picture="${key}">${inner}</section>`;

const speed = () => {
  const pair = (key, ours, before, say) => `<div><h4>${t(key)}</h4>${[ours, before].map((value, i) => bar(value / Math.max(ours, before), say(value), !i, 290)).join('')}</div>`;
  const right = (value) => t('speed.of').replace('{right}', value);
  const megabytes = (value) => t('speed.megabytes').replace('{much}', value);
  return chart('speed', `<div class="legend"><i style="background:${SHORT.bar}"></i>${t('speed.dardo')}<i style="background:${SHORT.other}"></i>${t('speed.before')}</div><div class="pairs">
    ${pair('speed.written', .97, 1.32, (value) => `${number(value)} s`)}${pair('speed.right', 27, 25, right)}
    ${pair('speed.spoken', 1.9, 1.8, (value) => `${number(value)} s`)}${pair('speed.questions', 8, 28, String)}
    ${pair('speed.listens', 22, 119, (value) => `${number(value)} ms`)}${pair('speed.memory', 597, 648, megabytes)}</div>`);
};
const hours = () => chart('hours', `<h4 style="font-size:34px;line-height:44px;margin-bottom:22px">${t('compare.hours')}</h4>
  ${[[168, '168', 0], [25, '25', 500], [10, '10', 200], [5, '5', 100]].map(([much, value, price]) => `<p class="who">${price ? t('compare.hours.skydive').replace('{price}', price) : t('compare.hours.dardo')}</p>${bar(much / 168, value, !price, 820, 38)}`).join('')}`);
// Seconds from the last word to the moment when Dardo says that it is done: the median of the tries.
const JOBS = [['scroll', .4], ['message', 1.5], ['where', 1.5], ['cart', 1.7], ['sudoku', 9.3], ['meeting', 11.5], ['buy', 12.1], ['creators', 14.6]];
const jobs = () => chart('jobs', JOBS.map(([key, after]) => `<div class="job"><h4>${t(`jobs.${key}`)}</h4>${bar(after / 15, `${number(after, 1)} s`, true, 800, 26)}</div>`).join(''));
// Seconds until the page or the window was as it should be: the median of those tries that got there, and how many did.
const RACE = [
  ['web', [['scroll', .64, 3, .5, 3], ['type', .11, 3, .03, 3], ['click', 1.29, 3, .32, 1], ['switch', 1.07, 3, 0, 0], ['next', 1.41, 3, 0, 0], ['search', 1.3, 3, 0, 0], ['open', 1.27, 3, 0, 0], ['choose', 1.07, 3, 0, 0]]],
  ['mac', [['scroll', .07, 3, 0, 3], ['type', .1, 3, .01, 3], ['click', .28, 3, .02, 3], ['save', .28, 3, .03, 3], ['switch', 1.07, 3, 0, 0], ['choose', 1.36, 3, 4.69, 1]]],
];
const race = () => {
  const dots = (right, isOurs) => [0, 1, 2].map((n) => `<i class="${n < right ? 'is' : ''}" style="--of:${isOurs ? SHORT.bar : SHORT.other}"></i>`).join('');
  const tries = (after, right, isOurs) => `<span class="tries">${dots(right, isOurs)}<b>${right ? `${after < .01 ? `< ${number(.01)}` : number(after, 2)} s` : ''}</b></span>`;
  const row = ([key, ours, oursRight, theirs, theirsRight]) => `<p><span>${t(`race.${key}`)}</span>${tries(ours, oursRight, true)}${tries(theirs, theirsRight, false)}</p>`;
  const all = (column) => RACE.flatMap(([, rows]) => rows).reduce((sum, one) => sum + one[column], 0);
  const sum = (column) => `<span class="sum">${t('race.of').replace('{right}', all(column))}</span>`;
  return chart('race', `<div class="race"><p class="top"><span></span><span>Dardo</span><span>Glide</span></p>
    ${RACE.map(([where, rows]) => `<h4>${t(`race.${where}`)}</h4>${rows.map(row).join('')}`).join('')}<p class="end"><span>${t('race.right')}</span>${sum(2)}${sum(4)}</p></div>`);
};
CARDS.push(speed, hours, jobs, race);
