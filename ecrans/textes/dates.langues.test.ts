// Une langue par processus dans l'appli ; ici, une copie des modules par langue, relue après `parler`.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { test } from 'node:test';

const LIRE = `
const { parler } = await import('./ecrans/langue/dire.ts');
parler(process.argv[1], {});
const { ecrireHeure, ecrireJour, lireHeure, lireJour } = await import('./ecrans/textes/saisieDate.ts');
const { poids } = await import('./ecrans/textes/temps.ts');
const { fr } = await import('./ecrans/textes/francais.ts');
const perdus = [];
for (let rang = 0; rang < 366; rang += 1) {
	const jour = new Date(Date.UTC(2028, 0, 1 + rang)).toISOString().slice(0, 10);
	if (lireJour(ecrireJour(jour), 'avenir', '2026-12-25') !== jour) perdus.push(ecrireJour(jour));
}
for (let minute = 0; minute < 1440; minute += 7) {
	const lue = String(Math.floor(minute / 60)).padStart(2, '0') + ':' + String(minute % 60).padStart(2, '0');
	if (lireHeure(ecrireHeure(lue)) !== lue) perdus.push(ecrireHeure(lue));
}
const lus = JSON.parse(process.argv[2]).map((texte) => lireJour(texte, 'avenir', '2026-12-25'));
console.log(JSON.stringify({ perdus: perdus.slice(0, 5), lus, heure: ecrireHeure('17:30').replace(/\\s/g, ' '), poids: poids(1250000).replace(/\\s/g, ' '), ponctue: fr('« a : b »') }));
`;
const dans = (langue: string, textes: string[]) => JSON.parse(execFileSync(process.execPath, ['--input-type=module', '-e', LIRE, langue, JSON.stringify(textes)], { encoding: 'utf8' }));

const CAS: Record<string, { textes: string[]; heure: string; poids: string }> = {
	en: { textes: ['January 6, 2027', 'Jan 6 2027', '6 January 2027', '1/6/2027', '2027-01-06', 'Wed, January 6'], heure: '5:30 PM', poids: '1.3 Mo' },
	es: { textes: ['6 de enero de 2027', '6 enero', 'mié, 6 de enero de 2027', '6/1/2027', '2027-01-06'], heure: '17:30', poids: '1,3 Mo' },
	it: { textes: ['6 gennaio 2027', '6 gen', '6/1/2027', '2027-01-06'], heure: '17:30', poids: '1,3 Mo' },
	ru: { textes: ['6 января 2027', '6 янв.', '6 январь', '06.01.2027', '6 января 2027 г.', '2027-01-06'], heure: '17:30', poids: '1,3 Mo' },
	'zh-Hant': { textes: ['2027年1月6日', '1月6日', '2027/1/6', '1/6', '2027-01-06'], heure: '17:30', poids: '1.3 Mo' },
};
for (const [langue, { textes, heure, poids }] of Object.entries(CAS)) {
	test(`${langue} : ce que Régie écrit se relit pareil, et les façons courantes d'écrire un jour se comprennent`, () => {
		assert.deepEqual(dans(langue, textes), { perdus: [], lus: textes.map(() => '2027-01-06'), heure, poids, ponctue: '« a : b »' });
	});
}
