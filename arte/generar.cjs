// Dibuja el arte provisional: genera los SVG y los pasa a PNG dentro de assets/.
// Uso: node arte/generar.cjs   (necesita Playwright con Chromium)
const { chromium } = require('playwright');
const fs = require('fs');
const path = require('path');

const raiz = path.join(__dirname, '..', 'assets');
const ORO = '#e9b949', ORO2 = '#a8741a', TINTA = '#1a1026', HUESO = '#f4ead2';

const defs = `<defs>
<linearGradient id="oro" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffe9a3"/><stop offset=".5" stop-color="${ORO}"/><stop offset="1" stop-color="${ORO2}"/></linearGradient>
<linearGradient id="marmol" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fffaf0"/><stop offset="1" stop-color="#b9a9b8"/></linearGradient>
</defs>`;
const svg = (w, h, cuerpo) =>
  `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}" stroke-linejoin="round" stroke-linecap="round">${defs}${cuerpo}</svg>`;
const rep = (n, f) => Array.from({ length: n }, (_, i) => f(i)).join('');
const giro = (a, r, cx = 0, cy = 0) => [cx + r * Math.cos(a), cy + r * Math.sin(a)].map((v) => v.toFixed(1));

// ---------- La hidra cuñado ----------
const COLOR = {
  sereno: ['#3fa08c', '#1f5f60'], picado: ['#7f9a4c', '#4b5a2a'],
  furioso: ['#d5523a', '#7d1f2b'], triunfal: ['#3fae9a', '#1c5a6b'],
};
function cabeza(x, y, s, rot, gesto, adorno, i) {
  const [claro, oscuro] = COLOR[gesto];
  const ceja = { sereno: [-6, 0], picado: [4, 8], furioso: [16, 20], triunfal: [-16, -6] }[gesto];
  const boca = {
    sereno: `<path d="M-62 48 Q0 74 62 44" fill="none" stroke="${TINTA}" stroke-width="7"/>`,
    picado: `<path d="M-58 58 Q-20 40 10 56 T60 50" fill="none" stroke="${TINTA}" stroke-width="7"/>`,
    furioso: `<path d="M-66 44 Q0 26 66 44 Q58 108 0 112 Q-58 108 -66 44Z" fill="#4a0d1c" stroke="${TINTA}" stroke-width="7"/>
      <path d="M-52 42l10 22 12-25M52 42l-10 22-12-25M-34 106l8-18 10 20M34 106l-8-18-10 20" fill="${HUESO}"/><path d="M-22 98Q0 74 22 98" fill="#e2607a"/>`,
    triunfal: `<path d="M-66 40 Q0 58 66 40 Q50 98 0 100 Q-50 98 -66 40Z" fill="#4a0d1c" stroke="${TINTA}" stroke-width="7"/><path d="M-54 46Q0 62 54 46L48 60Q0 74-48 60Z" fill="${HUESO}"/>`,
  }[gesto];
  const ojo = (dx, m) => gesto === 'triunfal'
    ? `<path d="M${dx - 20} -14 Q${dx} -38 ${dx + 20} -14" fill="none" stroke="${TINTA}" stroke-width="8"/>`
    : `<ellipse cx="${dx}" cy="-16" rx="23" ry="${gesto === 'furioso' ? 19 : 22}" fill="#fff6c9" stroke="${TINTA}" stroke-width="6"/><ellipse cx="${dx + (i - 1) * -5 + 4}" cy="-13" rx="6" ry="13" fill="${gesto === 'furioso' ? '#a3101e' : TINTA}"/>`;
  const cejas = [-1, 1].map((m) =>
    `<path d="M${m * 62} ${-46 - ceja[0]} L${m * 14} ${-46 + ceja[1]}" stroke="${TINTA}" stroke-width="13" fill="none"/>`).join('');
  const extra = {
    gafas: `<g transform="translate(0 -84) rotate(-4)"><path d="M-70 0H70" stroke="${TINTA}" stroke-width="8"/><path d="M-62-12h52v16q-6 22-28 22t-26-22zM10-12h52l2 16q-4 22-26 22T10 4z" fill="#2b2140" stroke="url(#oro)" stroke-width="5"/><path d="M-52-4l14 0M20-4l14 0" stroke="#9fd8ff" stroke-width="5"/></g>`,
    laurel: `<g>${rep(5, (k) => [-1, 1].map((m) => `<ellipse cx="${m * (22 + k * 13)}" cy="${-92 + k * 11}" rx="17" ry="8" transform="rotate(${m * (28 + k * 9)} ${m * (22 + k * 13)} ${-92 + k * 11})" fill="url(#oro)" stroke="${ORO2}" stroke-width="3"/>`).join(''))}</g>`,
    palillo: `<path d="M44 58L104 80" stroke="#f0cf8d" stroke-width="7"/><path d="M-60-70Q-30-112 0-84Q30-112 60-70Q0-88-60-70Z" fill="${TINTA}"/>`,
  }[adorno];
  return `<g transform="translate(${x} ${y}) rotate(${rot}) scale(${s})">
    ${[-1, 1].map((m) => `<path d="M${m * 70} -20 L${m * 138} -62 L${m * 116} -18 L${m * 140} 14 L${m * 104} 18 L${m * 112} 46 L${m * 72} 34Z" fill="${oscuro}" stroke="${TINTA}" stroke-width="7"/>`).join('')}
    <path d="M-34 -80 L-52 -138 L-6 -92 L0 -146 L10 -92 L54 -138 L36 -80Z" fill="url(#oro)" stroke="${TINTA}" stroke-width="6"/>
    <path d="M0 -98 C62 -98 90 -54 88 -6 C100 20 92 66 62 88 Q0 126 -62 88 C-92 66 -100 20 -88 -6 C-90 -54 -62 -98 0 -98Z" fill="${claro}" stroke="${TINTA}" stroke-width="8"/>
    <path d="M-80 22 Q0 -8 80 22 Q92 62 60 84 Q0 118 -60 84 Q-92 62 -80 22Z" fill="#fff" opacity=".13"/>
    <path d="M-17 20l7 9M17 20l-7 9" stroke="${TINTA}" stroke-width="7"/>
    ${boca}${ojo(-36)}${ojo(36)}${cejas}${extra}
    ${gesto === 'furioso' ? `<path d="M-112-96q-26-22-8-46q8 14 20 10q-4-24 14-36q0 24 14 34M112-96q26-22 8-46q-8 14-20 10q4-24-14-36q0 24-14 34" fill="#ff9d3b" opacity=".9"/>` : ''}
  </g>`;
}
function hidra(gesto) {
  const [claro, oscuro] = COLOR[gesto];
  const cuello = (d) => `<path d="${d}" fill="none" stroke="${TINTA}" stroke-width="108"/><path d="${d}" fill="none" stroke="${claro}" stroke-width="92"/><path d="${d}" fill="none" stroke="#fff" opacity=".16" stroke-width="34"/><path d="${d}" fill="none" stroke="${oscuro}" stroke-width="92" stroke-dasharray="5 25" stroke-linecap="butt" opacity=".55"/>`;
  return svg(900, 860, `
    <path d="M640 780 Q860 800 846 640 Q838 560 770 580 Q800 620 768 672 Q720 720 620 690Z" fill="${oscuro}" stroke="${TINTA}" stroke-width="9"/>
    <path d="M770 580l-22-46 58 14 30-36 12 56z" fill="url(#oro)" stroke="${TINTA}" stroke-width="7"/>
    ${cuello('M390 640 C300 560 130 560 176 330')}${cuello('M510 640 C610 560 770 540 724 320')}${cuello('M450 660 C450 520 450 420 450 250')}
    <path d="M250 860 Q220 610 450 590 Q680 610 650 860Z" fill="#f3f0ff" stroke="${TINTA}" stroke-width="9"/>
    ${rep(9, (i) => `<path d="M${276 + i * 44} ${650 - Math.sin((i / 8) * Math.PI) * 34}V860" stroke="#5b79c9" stroke-width="13" opacity=".75"/>`)}
    <path d="M350 612 L450 724 L550 612 L508 592 Q450 624 392 592Z" fill="url(#oro)" stroke="${TINTA}" stroke-width="8"/>
    <circle cx="450" cy="764" r="9" fill="${TINTA}"/><circle cx="450" cy="812" r="9" fill="${TINTA}"/>
    <path d="M610 690 Q730 700 700 800" fill="none" stroke="${TINTA}" stroke-width="84"/><path d="M610 690 Q730 700 700 800" fill="none" stroke="${claro}" stroke-width="68"/>
    <g transform="translate(700 ${gesto === 'triunfal' ? 720 : 760})"><path d="M-46-86H46L36 60H-36Z" fill="#f7b733" stroke="${TINTA}" stroke-width="8"/><path d="M-50-84q-10-40 26-36q24-30 48-2q36-8 28 38z" fill="#fffdf2" stroke="${TINTA}" stroke-width="7"/><path d="M-22-60l6 96" stroke="#fff3b8" stroke-width="9"/><path d="M-60-8q30-16 60 0M-56 24q30-16 56 0" stroke="${claro}" stroke-width="22"/></g>
    ${cabeza(176, 300, 1.02, -10, gesto, 'palillo', 0)}${cabeza(724, 292, 1.02, 10, gesto, 'gafas', 2)}${cabeza(450, 196, 1.2, 0, gesto, 'laurel', 1)}`);
}

// ---------- Las criaturas de las cartas ----------
const ojos = (x, y, d = 20, r = 7, c = '#ffe27a') => `<circle cx="${x - d}" cy="${y}" r="${r}" fill="${c}"/><circle cx="${x + d}" cy="${y}" r="${r}" fill="${c}"/>`;
const T = `stroke="${TINTA}" stroke-width="6"`;
const criaturas = {
  hombre_de_paja: ['#f2a541', '#6b2a1f', `
    ${rep(15, (i) => `<path d="M${90 + i * 8.6} 190l${(i - 7) * 5} 96" stroke="#e8c15a" stroke-width="9"/>`)}
    <path d="M78 190Q150 150 222 190L206 262Q150 284 94 262Z" fill="url(#marmol)" ${T}/><path d="M150 172V272M100 206q50 26 100 0" stroke="${ORO2}" stroke-width="6" fill="none"/>
    <path d="M78 196L30 176M78 206L24 204M80 216L34 232M222 196L270 176M222 206L276 204M220 216L266 232" stroke="#e8c15a" stroke-width="9"/>
    <circle cx="150" cy="116" r="50" fill="#e8c15a" ${T}/>${rep(7, (i) => `<path d="M${108 + i * 14} 150l${(i - 3) * 6} 26" stroke="#c9952f" stroke-width="7"/>`)}
    <path d="M94 116Q92 52 150 48Q208 52 206 116L184 104Q150 90 116 104Z" fill="url(#oro)" ${T}/><path d="M150 50Q120 6 196 14Q216 40 176 60Z" fill="#c0392b" ${T}/>
    <path d="M122 118l18 12M140 118l-18 12M160 118l18 12M178 118l-18 12M128 148h44" stroke="${TINTA}" stroke-width="6"/>`],
  pendiente_resbaladiza: ['#bfe9ff', '#2b4f8f', `
    <path d="M0 300L0 120L300 288V300Z" fill="#eefaff" ${T}/>
    ${rep(6, (i) => `<circle cx="${200 + (i % 3) * 38}" cy="${222 + Math.floor(i / 3) * 40}" r="${26 - i * 2}" fill="#fff" ${T}/>`)}
    <path d="M220 236Q150 250 132 200T60 150T112 84" fill="none" stroke="${TINTA}" stroke-width="50"/><path d="M220 236Q150 250 132 200T60 150T112 84" fill="none" stroke="#7fd0f5" stroke-width="38"/><path d="M220 236Q150 250 132 200T60 150T112 84" fill="none" stroke="#e6f8ff" stroke-width="10" stroke-dasharray="4 18"/>
    <path d="M78 74Q92 24 150 38L196 66Q190 96 140 104Q88 112 78 74Z" fill="#9be0ff" ${T}/><path d="M96 44l-10-34 30 24 14-30 12 34" fill="url(#oro)" ${T}/><circle cx="130" cy="62" r="8" fill="${TINTA}"/><path d="M194 74l30 4-14 8 10 10" stroke="#e24a5a" stroke-width="6" fill="none"/>`],
  ad_hominem: ['#ff8a6b', '#5b1238', `
    <path d="M96 300Q86 180 140 170Q200 176 196 300Z" fill="#8f2745" ${T}/><circle cx="142" cy="116" r="42" fill="#d9a07a" ${T}/><path d="M98 116Q92 58 144 56Q196 60 186 112L150 94Z" fill="url(#oro)" ${T}/><path d="M120 60L144 14L160 58" fill="#c0392b" ${T}/>
    <path d="M150 116l26-6" stroke="${TINTA}" stroke-width="8"/><circle cx="164" cy="124" r="6" fill="${TINTA}"/>
    <path d="M196 60Q290 150 196 246" fill="none" stroke="${TINTA}" stroke-width="20"/><path d="M196 60Q290 150 196 246" fill="none" stroke="url(#oro)" stroke-width="11"/><path d="M196 60L112 152L196 246" fill="none" stroke="${HUESO}" stroke-width="4"/>
    <path d="M112 152H278" stroke="${TINTA}" stroke-width="13"/><path d="M112 152H270" stroke="${HUESO}" stroke-width="6"/><path d="M292 152l-32-17v34z" fill="url(#marmol)" ${T}/><path d="M150 206Q206 206 208 160" stroke="${TINTA}" stroke-width="30" fill="none"/><path d="M150 206Q206 206 208 160" stroke="#d9a07a" stroke-width="19" fill="none"/>
    <g transform="translate(46 226)"><path d="M-34-34H34V4Q30 38 0 50Q-30 38-34 4Z" fill="#6c7aa8" ${T} transform="rotate(-24)"/></g>`],
  falsa_dicotomia: ['#c7a6ff', '#33215f', `
    <path d="M114 300V160Q150 118 186 160V300Z" fill="#fff3b0" ${T}/>
    <path d="M150 170Q40 90 14 210Q20 270 60 292Q70 240 112 262Q110 220 150 230Z" fill="url(#marmol)" ${T}/><path d="M150 170Q260 90 286 210Q280 270 240 292Q230 240 188 262Q190 220 150 230Z" fill="url(#marmol)" ${T}/>
    <path d="M40 196Q80 170 128 196M172 196Q220 170 260 196M48 236q30-22 64-10M252 236q-30-22-64-10" stroke="#8b7a9b" stroke-width="5" fill="none"/>
    <path d="M118 210Q106 150 150 146Q194 150 182 210Q150 240 118 210Z" fill="url(#oro)" ${T}/>
    ${[-1, 1].map((m) => `<g transform="translate(${150 + m * 48} 92) rotate(${m * 14})"><path d="M${-m * 20} 34L${-m * 28} 76" stroke="${TINTA}" stroke-width="38"/><path d="M${-m * 20} 30L${-m * 28} 78" stroke="#8a62cf" stroke-width="26"/><ellipse rx="38" ry="42" fill="#a77ff0" ${T}/><path d="M-34-22L-40-62L-12-38L0-70L12-38L40-62L34-22Q0-38-34-22Z" fill="url(#oro)" ${T}/>${ojos(0, 2, 15, 7, '#fff')}<path d="M-14 24h28" stroke="${TINTA}" stroke-width="6"/></g>`).join('')}`],
  apelacion_autoridad: ['#ffe39a', '#6a3a12', `
    ${rep(12, (i) => { const [a, b] = giro((i * Math.PI) / 6, 190, 150, 140); return `<path d="M150 140L${a} ${b}" stroke="#fff3c4" stroke-width="10" opacity=".3"/>`; })}
    <ellipse cx="150" cy="276" rx="96" ry="14" fill="${TINTA}" opacity=".45"/>
    <path d="M110 214V262h-22M190 214V250h28" fill="none" stroke="${TINTA}" stroke-width="22"/><path d="M110 214V262h-22M190 214V250h28" fill="none" stroke="url(#marmol)" stroke-width="11"/>
    <path d="M44 214L26 84L92 140L150 40L208 140L274 84L256 214Q150 240 44 214Z" fill="url(#oro)" stroke="${TINTA}" stroke-width="8"/><path d="M48 184Q150 212 252 184" stroke="${ORO2}" stroke-width="7" fill="none"/>
    <circle cx="26" cy="80" r="14" fill="#e24a5a" ${T}/><circle cx="150" cy="36" r="17" fill="#59b7e8" ${T}/><circle cx="274" cy="80" r="14" fill="#e24a5a" ${T}/>
    <path d="M100 160q14-14 28 0M172 160q14-14 28 0" stroke="${TINTA}" stroke-width="8" fill="none"/>`],
  generalizacion_apresurada: ['#8fd6b4', '#123f49', `
    <path d="M30 300Q30 40 150 34Q270 40 270 300Z" fill="#4c9b86" stroke="${TINTA}" stroke-width="8"/>
    ${[[80, 110], [118, 72], [182, 72], [222, 112], [62, 162], [240, 166], [58, 214], [242, 220], [96, 246], [150, 262], [204, 248], [92, 186], [208, 188]].map(([x, y]) => `<path d="M${x - 15} ${y}Q${x} ${y + 14} ${x + 15} ${y}M${x - 7} ${y + 9}l-3 7M${x + 7} ${y + 9}l3 7" stroke="${TINTA}" stroke-width="5" fill="none"/>`).join('')}
    <ellipse cx="150" cy="152" rx="56" ry="48" fill="#fffbe6" stroke="${TINTA}" stroke-width="8"/><circle cx="150" cy="152" r="30" fill="url(#oro)" ${T}/><circle cx="150" cy="152" r="13" fill="${TINTA}"/><circle cx="160" cy="142" r="6" fill="#fff"/>`],
  apelacion_mayoria: ['#ffb3a1', '#4a1c55', `
    <path d="M20 300Q30 60 150 44Q270 60 280 300Z" fill="#8c3f7d" stroke="${TINTA}" stroke-width="8"/>
    ${[[150, 86, 25], [98, 120, 23], [204, 120, 23], [150, 146, 24], [64, 172, 22], [112, 190, 23], [190, 192, 23], [238, 174, 22], [52, 234, 23], [100, 250, 24], [152, 238, 24], [204, 252, 24], [250, 236, 22]].map(([x, y, r], i) => `<g transform="translate(${x} ${y})"><circle r="${r}" fill="${['#e8b48c', '#b9784f', '#f3cda6', '#8d5a3b'][i % 4]}" ${T}/><circle cx="-8" cy="-6" r="3.6" fill="${TINTA}"/><circle cx="8" cy="-6" r="3.6" fill="${TINTA}"/><ellipse cy="9" rx="8" ry="9" fill="#4a0d1c"/></g>`).join('')}
    <path d="M104 58L96 14L128 38L150 4L172 38L204 14L196 58Q150 40 104 58Z" fill="url(#oro)" ${T}/>`],
  apelacion_naturaleza: ['#c9ec8f', '#1f4a2c', `
    <path d="M118 96Q60 90 44 22M84 78Q48 84 22 62M62 52Q74 30 70 12M182 96Q240 90 256 22M216 78Q252 84 278 62M238 52Q226 30 230 12" fill="none" stroke="${TINTA}" stroke-width="19"/><path d="M118 96Q60 90 44 22M84 78Q48 84 22 62M62 52Q74 30 70 12M182 96Q240 90 256 22M216 78Q252 84 278 62M238 52Q226 30 230 12" fill="none" stroke="url(#marmol)" stroke-width="9"/>
    <path d="M78 300Q84 214 118 200H182Q216 214 222 300Z" fill="#a5683a" ${T}/><path d="M112 116L64 102Q74 142 114 144M188 116L236 102Q226 142 186 144" fill="#c98a52" ${T}/>
    <path d="M150 88Q202 92 192 150Q186 214 150 232Q114 214 108 150Q98 92 150 88Z" fill="#c98a52" ${T}/><ellipse cx="150" cy="212" rx="19" ry="13" fill="${TINTA}"/>${ojos(150, 148, 25, 8, TINTA)}
    ${[[44, 24], [256, 24], [150, 86], [92, 82]].map(([x, y], k) => `<g transform="translate(${x} ${y})">${rep(5, (i) => { const [a, b] = giro((i * 2 * Math.PI) / 5, 12); return `<circle cx="${a}" cy="${b}" r="9" fill="${['#ff8fb3', '#fff', '#ffd34f', '#fff'][k]}"/>`; })}<circle r="7" fill="${ORO}"/></g>`).join('')}
    ${[[206, 88, 1], [100, 262, 1.4], [204, 268, 1.2]].map(([x, y, s]) => `<g transform="translate(${x} ${y}) scale(${s})"><path d="M-7 0h14l3 20h-20z" fill="${HUESO}" ${T}/><path d="M-24 2Q-20-26 0-26T24 2Z" fill="#d8323c" ${T}/><circle cx="-8" cy="-9" r="4" fill="#fff"/><circle cx="7" cy="-13" r="4" fill="#fff"/></g>`).join('')}`],
  falsa_causa: ['#ffcf5c', '#a33a1f', `
    <circle cx="222" cy="96" r="56" fill="#fff0a8"/>${rep(12, (i) => { const a = (i * Math.PI) / 6, p = giro(a, 68, 222, 96), q = giro(a, 92, 222, 96); return `<path d="M${p}L${q}" stroke="#fff0a8" stroke-width="9"/>`; })}
    <path d="M0 300V262Q150 226 300 262V300Z" fill="#5b2a1c"/>
    <path d="M70 200Q-6 190 18 98Q40 128 58 128Q36 90 66 66Q74 120 110 150Z" fill="#1f6f78" ${T}/>
    <path d="M60 190Q70 262 140 262Q206 254 200 168Q196 128 178 96L124 98Q120 150 60 190Z" fill="#fff4dc" ${T}/><path d="M88 196Q130 236 168 184Q124 190 118 162Z" fill="url(#oro)" ${T}/>
    <path d="M118 104Q116 52 154 50Q190 54 186 104Q184 130 150 130Q120 128 118 104Z" fill="#fff4dc" ${T}/><path d="M118 62Q108 26 134 34Q142 10 158 32Q180 16 180 56Q150 40 118 62Z" fill="#d8323c" ${T}/>
    <path d="M182 74L228 62L190 92L222 108L182 106Z" fill="url(#oro)" ${T}/><path d="M168 122q18 22 4 32q-18-8-4-32z" fill="#d8323c" ${T}/><path d="M142 84q12-10 22 0" stroke="${TINTA}" stroke-width="7" fill="none"/><path d="M120 262v26h-18M156 260v28h20" stroke="${ORO2}" stroke-width="9" fill="none"/>`],
  razonamiento_circular: ['#ffa98f', '#6e1530', `
    <path d="M205 82A88 88 0 1 1 112 74" fill="none" stroke="${TINTA}" stroke-width="60"/><path d="M205 82A88 88 0 1 1 112 74" fill="none" stroke="#c8364a" stroke-width="47"/><path d="M205 82A88 88 0 1 1 112 74" fill="none" stroke="#ffb27a" stroke-width="15" stroke-dasharray="3 19"/>
    ${rep(9, (i) => { const a = 0.05 + i * 0.5, p = giro(a - 0.12, 118, 152, 152), q = giro(a, 144, 152, 152), r = giro(a + 0.12, 118, 152, 152); return `<path d="M${p}L${q}L${r}Z" fill="url(#oro)" ${T}/>`; })}
    <path d="M124 58Q100 70 108 98L70 104Q84 60 124 58Z" fill="#c8364a" ${T}/>
    <g transform="translate(206 74) rotate(14)"><path d="M36 30Q50-26 4-42L-22-34L-86-22Q-96-4-80 0L-30 2L-78 14Q-80 30-62 32Q-10 42 36 30Z" fill="#dd4a55" ${T}/><path d="M0-38L18-80L28-30L58-54L42-8" fill="url(#oro)" ${T}/><circle cx="-18" cy="-18" r="9" fill="#ffe27a" stroke="${TINTA}" stroke-width="4"/><circle cx="-20" cy="-18" r="4" fill="${TINTA}"/><path d="M-70 0l7 10 8-11M-52-2l7 10 7-11" fill="${HUESO}"/></g>`],
};
const carta = ([claro, oscuro, dibujo], id) => svg(300, 300, `
  <radialGradient id="f" cx=".5" cy=".42" r=".75"><stop offset="0" stop-color="${claro}"/><stop offset="1" stop-color="${oscuro}"/></radialGradient>
  <rect width="300" height="300" fill="url(#f)"/>${rep(14, (i) => { const [a, b] = giro((i * Math.PI) / 7, 260, 150, 130), [c, d] = giro((i * Math.PI) / 7 + 0.18, 260, 150, 130); return `<path d="M150 130L${a} ${b}L${c} ${d}Z" fill="#fff" opacity=".08"/>`; })}${dibujo}`);

// ---------- El escenario ----------
const columna = (x, y, h, w) => `<g transform="translate(${x} ${y})"><rect x="${-w * 0.7}" width="${w * 1.4}" height="26" rx="5" fill="url(#marmol)"/><path d="M${-w * 0.62} 26h${w * 1.24}l-${w * 0.12} 24h-${w}z" fill="url(#oro)"/><rect x="${-w / 2}" y="50" width="${w}" height="${h}" fill="url(#marmol)"/>${rep(5, (i) => `<rect x="${-w / 2 + 6 + (i * w) / 5}" y="50" width="${w / 12}" height="${h}" fill="#5d4a72" opacity=".35"/>`)}</g>`;
const escena = svg(1920, 1080, `
  <linearGradient id="cielo" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#1c1240"/><stop offset=".5" stop-color="#5b2a6b"/><stop offset=".78" stop-color="#d9674f"/><stop offset="1" stop-color="#ffbf6b"/></linearGradient>
  <linearGradient id="sombra" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#3a1a3e"/><stop offset="1" stop-color="#150b22"/></linearGradient>
  <rect width="1920" height="1080" fill="url(#cielo)"/>
  ${rep(70, (i) => `<circle cx="${(i * 733) % 1920}" cy="${(i * 191) % 430}" r="${1 + (i % 3)}" fill="#fff" opacity="${0.3 + (i % 5) / 8}"/>`)}
  <circle cx="560" cy="560" r="330" fill="#ffd98a" opacity=".16"/><circle cx="560" cy="560" r="240" fill="#ffd98a" opacity=".22"/>
  <path d="M0 700L220 500L380 620L640 400L900 640L1180 470L1460 660L1700 520L1920 660V1080H0Z" fill="#4a1f55" opacity=".8"/>
  <path d="M0 780Q300 680 620 760T1260 730T1920 770V1080H0Z" fill="#fff" opacity=".12"/>
  ${columna(70, 120, 800, 110)}${columna(1850, 120, 800, 110)}
  <path d="M0 0H1920V96H0Z" fill="#2a1645"/><path d="M0 96H1920V116H0Z" fill="url(#oro)"/>
  <path d="M0 820H1920V1080H0Z" fill="url(#sombra)"/><path d="M0 812H1920V830H0Z" fill="url(#oro)"/>`);

// Los rayos que giran detrás del enemigo en su presentación.
const rayos = svg(900, 900, `
  <radialGradient id="r" gradientUnits="userSpaceOnUse" cx="450" cy="450" r="450"><stop offset="0" stop-color="#ffe9a3" stop-opacity=".95"/><stop offset=".45" stop-color="${ORO}" stop-opacity=".5"/><stop offset="1" stop-color="#d9674f" stop-opacity="0"/></radialGradient>
  ${rep(16, (i) => { const a = (i * Math.PI) / 8, l = i % 2 ? 0.07 : 0.13; return `<path d="M450 450L${giro(a - l, 450, 450, 450).join(' ')}L${giro(a + l, 450, 450, 450).join(' ')}Z" fill="url(#r)"/>`; })}
  <circle cx="450" cy="450" r="230" fill="url(#r)" opacity=".5"/>`);

// ---------- Iconos ----------
const corazon = 'M40 70C8 48 4 30 10 18C18 4 34 8 40 22C46 8 62 4 70 18C76 30 72 48 40 70Z';
const vida = svg(80, 80, `<path d="${corazon}" fill="#e23b4e" stroke="url(#oro)" stroke-width="6"/><path d="M20 26q4-9 12-8" stroke="#ffd0d0" stroke-width="5" fill="none"/>`);
const vidaRota = svg(80, 80, `<path d="${corazon}" fill="#2b1c3c" stroke="#6f5d80" stroke-width="6"/><path d="M40 22l-7 12 12 9-7 14" stroke="#6f5d80" stroke-width="5" fill="none"/>`);

const altavoz = (extra) => svg(80, 80, `<path d="M10 30h14l20-17v54L24 50H10z" fill="url(#oro)" stroke="${TINTA}" stroke-width="4"/>${extra}`);
const vozSuena = altavoz(`<path d="M53 28q8 12 0 24M62 19q15 21 0 42" fill="none" stroke="${ORO}" stroke-width="6"/>`);
const vozMuda = altavoz(`<path d="M54 30l18 20M72 30l-18 20" stroke="#e23b4e" stroke-width="7"/>`);

(async () => {
  const navegador = await chromium.launch();
  const pagina = await navegador.newPage();
  const guardar = async (nombre, dibujo) => {
    const [, w, h] = dibujo.match(/width="(\d+)" height="(\d+)"/).map(Number);
    await pagina.setViewportSize({ width: w, height: h });
    await pagina.setContent(`<style>*{margin:0;background:none}svg{display:block}</style>${dibujo}`);
    const destino = path.join(raiz, `${nombre}.png`);
    fs.mkdirSync(path.dirname(destino), { recursive: true });
    await pagina.screenshot({ path: destino, omitBackground: true });
  };
  for (const gesto of Object.keys(COLOR)) await guardar(`enemigos/hidra_cunado_${gesto}`, hidra(gesto));
  for (const [id, datos] of Object.entries(criaturas)) await guardar(`cartas/${id}`, carta(datos, id));
  await guardar('escena', escena);
  await guardar('rayos', rayos);
  await guardar('iconos/vida', vida);
  await guardar('iconos/vida_rota', vidaRota);
  await guardar('iconos/voz', vozSuena);
  await guardar('iconos/voz_muda', vozMuda);
  await navegador.close();
})();
