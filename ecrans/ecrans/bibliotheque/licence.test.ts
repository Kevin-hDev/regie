import assert from 'node:assert/strict';
import { test } from 'node:test';
import { lueLe, noterLicence, saisieDe } from './licence.ts';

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
	assert.deepEqual(saisieDe({ licence: 'abonnement', version_cc: '4.0', precision: 'n° 12', fin: '2027-01-06' }), { licence: 'abonnement', version: '4.0', precision: 'n° 12', fin: 'mer. 6 janvier 2027' });
});
