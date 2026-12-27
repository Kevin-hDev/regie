import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ecrireHeure, ecrireJour, ecrireMoment, lireHeure, lireJour, lireMoment } from './saisieDate.ts';

const NOEL = '2026-12-25';

test('un jour s’écrit en chiffres ou en lettres', () => {
	for (const texte of ['06/01/2027', ' 6/1/2027 ', '6 janvier 2027', '6 janv. 2027', '2027-01-06', 'mer. 6 janvier 2027', 'Mercredi 6 JANVIER 2027']) assert.equal(lireJour(texte, 'avenir', NOEL), '2027-01-06', texte);
	assert.equal(lireJour('1er août 2027', 'avenir', NOEL), '2027-08-01');
	assert.equal(lireJour('29/02/2028', 'avenir', NOEL), '2028-02-29');
});

test('sans année : le prochain pour ce qui est à venir, le dernier pour ce qui est passé', () => {
	assert.equal(lireJour('25 décembre', 'avenir', '2026-06-17'), '2026-12-25');
	assert.equal(lireJour('25 décembre', 'passe', '2026-06-17'), '2025-12-25');
	assert.equal(lireJour('10 avril', 'passe', '2026-06-17'), '2026-04-10');
	assert.equal(lireJour('2 janvier', 'avenir', NOEL), '2027-01-02');
	assert.equal(lireJour('25 décembre', 'avenir', NOEL), NOEL);
	// Juste à côté d'aujourd'hui, c'est ce jour-là dans les deux sens, même de l'autre côté du nouvel an.
	for (const sens of ['avenir', 'passe'] as const) {
		assert.equal(lireJour('30/12', sens, '2027-01-03'), '2026-12-30');
		assert.equal(lireJour('18 juin', sens, '2026-06-17'), '2026-06-18');
	}
});

test('un jour impossible ou ambigu est refusé', () => {
	for (const texte of ['31/02/2027', '29/02/2027', '00/01/2027', '12/13/2027', '2027-13-06', '6/1/27', '6 jui', '6 brumaire', 'demain', '']) assert.equal(lireJour(texte, 'avenir', NOEL), null, texte);
});

test('une heure s’écrit à la française ou avec deux points', () => {
	for (const texte of ['17:30', '17h30', '17 h 30', '17\u00a0h\u00a030', '17H30']) assert.equal(lireHeure(texte), '17:30', texte);
	assert.deepEqual(['9h', '9', '0:00', '9:05'].map(lireHeure), ['09:00', '09:00', '00:00', '09:05']);
	for (const texte of ['24:00', '17:60', '17:3', 'midi', '', '1730']) assert.equal(lireHeure(texte), null, texte);
});

test('ce que Régie écrit se relit pareil', () => {
	assert.equal(ecrireJour(NOEL), 'ven. 25 décembre 2026');
	assert.equal(ecrireHeure('17:30'), '17\u00a0h\u00a030');
	// Une année entière : chaque mois, chaque jour de la semaine, et le « 1er ».
	for (let rang = 0; rang < 366; rang += 1) {
		const jour = new Date(Date.UTC(2028, 0, 1 + rang)).toISOString().slice(0, 10);
		assert.equal(lireJour(ecrireJour(jour), 'avenir', NOEL), jour);
	}
	assert.equal(lireHeure(ecrireHeure('09:05')), '09:05');
});

test('un jour et une heure font un instant, ou disent ce qui ne va pas', () => {
	const le = '2027-01-06T16:30:00Z';
	assert.deepEqual(lireMoment(ecrireMoment(le)), { le });
	assert.deepEqual(Object.keys((lireMoment({ jour: 'demain', heure: 'midi' }) as { faux: object }).faux), ['jour', 'heure']);
	assert.deepEqual(Object.keys((lireMoment({ jour: '6 janvier 2027', heure: '' }) as { faux: object }).faux), ['heure']);
});

test('« 6:30 PM » et « 18h30 » se lisent pareil, et les heures sur 12 heures de chaque langue', () => {
	for (const ecrite of ['6:30 PM', '18h30', '18:30', '6:30 p.\u00a0m.', '下午6:30']) assert.equal(lireHeure(ecrite), '18:30', ecrite);
	assert.equal(lireHeure('上午12:30'), '00:30');
	assert.equal(lireHeure('下午18:30'), null);
});
