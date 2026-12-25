import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ecrireDate, lireDate, lueLe, noterLicence, saisieDe } from './licence.ts';

test('une date s’écrit jj/mm/aaaa et se note AAAA-MM-JJ', () => {
	assert.equal(lireDate('06/01/2027'), '2027-01-06');
	assert.equal(lireDate(' 6/1/2027 '), '2027-01-06');
	assert.equal(lireDate('29/02/2028'), '2028-02-29');
	assert.equal(ecrireDate('2027-01-06'), '06/01/2027');
});

test('une date impossible est refusée', () => {
	for (const texte of ['31/02/2027', '29/02/2027', '00/01/2027', '12/13/2027', '2027-01-06', '6/1/27', 'demain', '']) assert.equal(lireDate(texte), null, texte);
});

test('Régie ne dit avoir lu que la version 4.0 des Creative Commons', () => {
	assert.match(lueLe('cc_by', '4.0') ?? '', /^\d{4}-\d{2}-\d{2}$/);
	for (const version of ['3.0', '2.5', '2.0'] as const) assert.equal(lueLe('cc_by', version), null, version);
	assert.equal(lueLe('pixabay', '4.0'), lueLe('pixabay', '2.0'), 'ailleurs, la version ne veut rien dire');
	assert.equal(lueLe('achat', '4.0'), null);
});

const saisie = saisieDe(null);
test('Creative Commons garde sa version', () => {
	assert.deepEqual(noterLicence({ ...saisie, licence: 'cc_by_sa', version: '3.0' }), { licence: { licence: 'cc_by_sa', version_cc: '3.0', precision: '', fin: null } });
});

test('« autre » demande une précision', () => {
	assert.equal('precision' in noterLicence({ ...saisie, licence: 'autre', precision: '  ' }), true);
	assert.deepEqual(noterLicence({ ...saisie, licence: 'autre', precision: ' Licence du studio ' }), { licence: { licence: 'autre', version_cc: '4.0', precision: 'Licence du studio', fin: null } });
});

test('un abonnement peut finir, un achat aussi ; une date impossible ne part pas', () => {
	assert.deepEqual(noterLicence({ ...saisie, licence: 'abonnement', fin: '06/01/2027' }), { licence: { licence: 'abonnement', version_cc: '4.0', precision: '', fin: '2027-01-06' } });
	assert.deepEqual(noterLicence({ ...saisie, licence: 'achat', fin: '' }), { licence: { licence: 'achat', version_cc: '4.0', precision: '', fin: null } });
	assert.equal('fin' in noterLicence({ ...saisie, licence: 'abonnement', fin: '31/02/2027' }), true);
});

test('ce qui n’a pas de sens pour la licence choisie ne part pas', () => {
	assert.deepEqual(noterLicence({ licence: 'pixabay', version: '2.0', precision: "reste d'avant", fin: '31/02/2027' }), { licence: { licence: 'pixabay', version_cc: '4.0', precision: '', fin: null } });
	assert.deepEqual(noterLicence(saisie), { licence: null });
});

test('la fenêtre reprend ce qui est noté', () => {
	assert.deepEqual(saisieDe({ licence: 'abonnement', version_cc: '4.0', precision: 'n° 12', fin: '2027-01-06' }), { licence: 'abonnement', version: '4.0', precision: 'n° 12', fin: '06/01/2027' });
});
