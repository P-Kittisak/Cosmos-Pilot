// ดึงองค์ประกอบวงโคจรจาก JPL Horizons แล้วเขียน crates/sim/data/orbits.txt
// ใช้: node scripts/make-orbits.mjs   (ต้องต่อเน็ต ไม่ต้องรันถ้าไม่เปลี่ยนรายการดาว)
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const JD = 2461397.5; // 2026-12-23 TDB
const moons = {
  phobos: [401, 499], deimos: [402, 499],
  io: [501, 599], europa: [502, 599], ganymede: [503, 599], callisto: [504, 599],
  mimas: [601, 699], enceladus: [602, 699], tethys: [603, 699], dione: [604, 699], rhea: [605, 699], titan: [606, 699], iapetus: [608, 699],
  ariel: [701, 799], umbriel: [702, 799], titania: [703, 799], oberon: [704, 799], miranda: [705, 799],
  triton: [801, 899], charon: [901, 999],
};
const small = {
  pluto: '999', ceres: '1;', vesta: '4;', psyche: '16;', eros: '433;', haumea: '136108;', makemake: '136472;', eris: '136199;',
  sedna: '90377;', bennu: '101955;', ryugu: '162173;', apophis: '99942;', didymos: '65803;', arrokoth: '486958;',
  churyumov: 'DES=67P;CAP;NOFRAG', halley: 'DES=1P;CAP;NOFRAG', comet: 'DES=C/1995 O1;', oumuamua: 'DES=1I;', borisov: 'DES=2I;', '3i-atlas': 'DES=3I;',
  'voyager-1': '-31',
};
async function elements(command, center, unit) {
  const q = new URLSearchParams({
    format: 'text', COMMAND: `'${command}'`, OBJ_DATA: 'NO', EPHEM_TYPE: 'ELEMENTS', CENTER: `'500@${center}'`,
    REF_PLANE: 'ECLIPTIC', OUT_UNITS: unit, TLIST: String(JD), CSV_FORMAT: 'YES',
  });
  const text = await (await fetch('https://ssd.jpl.nasa.gov/api/horizons.api?' + q)).text();
  const row = text.split('$$SOE')[1]?.split('$$EOE')[0]?.trim();
  if (!row) throw new Error(`${command}: ${text.slice(0, 1500)}`);
  // JD, date, EC, QR, IN, OM, W, Tp, N, MA, TA, A, AD, PR
  const f = row.split(',').map((s) => s.trim());
  return [2, 3, 4, 5, 6, 7, 8].map((i) => Number(f[i]));
}
const out = [
  '# องค์ประกอบวงโคจรจาก NASA/JPL Horizons ณ วันจูเลียน ' + JD + ' (สร้างด้วย scripts/make-orbits.mjs)',
  '# ระนาบอ้างอิงสุริยวิถี J2000 ศูนย์กลาง sun หน่วย au, ดาวเคราะห์หน่วย กม.',
  '# ชื่อ ศูนย์กลาง e q i Ω ω Tp(JD) n(องศา/วัน)',
];
const parent = { 499: 'mars', 599: 'jupiter', 699: 'saturn', 799: 'uranus', 899: 'neptune', 999: 'pluto' };
for (const [slug, [id, c]] of Object.entries(moons)) out.push([slug, parent[c], ...(await elements(id, c, 'KM-D'))].join(' '));
for (const [slug, id] of Object.entries(small)) {
  try { out.push([slug, 'sun', ...(await elements(id, '10', 'AU-D'))].join(' ')); } catch (e) { console.error(slug, e.message); }
}
writeFileSync(fileURLToPath(new URL('../crates/sim/data/orbits.txt', import.meta.url)), out.join('\n') + '\n');
console.log(out.join('\n'));
