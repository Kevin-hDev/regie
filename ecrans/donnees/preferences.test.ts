import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { lirePreference, noterPreference } from './preferences.ts';

let memoire = new Map<string, string>();
Object.defineProperty(globalThis, 'localStorage', { configurable: true, value: { getItem: (cle: string) => memoire.get(cle) ?? null, setItem: (cle: string, valeur: string) => void memoire.set(cle, valeur) } });
beforeEach(() => { memoire = new Map(); });

const enregistre = () => JSON.parse(memoire.get('regie-preferences')!);

test('une préférence se garde avec un numéro de version, null la retire', () => {
	noterPreference('zoom', 125);
	assert.equal(lirePreference('zoom'), 125);
	assert.equal(enregistre().version, 1);
	noterPreference('zoom', null);
	assert.equal(lirePreference('zoom'), undefined);
});

test('une mémoire abîmée, d’une autre version ou mal typée repart des réglages de départ', () => {
	for (const contenu of ['{', '"x"', '{"version":9,"valeurs":{"zoom":125}}', '{"version":1,"valeurs":null}']) {
		memoire.set('regie-preferences', contenu);
		assert.equal(lirePreference('zoom'), undefined);
	}
	memoire.set('regie-preferences', '{"version":1,"valeurs":{"zoom":{"a":1},"barre":false}}');
	assert.equal(lirePreference('zoom'), undefined);
	assert.equal(lirePreference('barre'), false);
});

test('le nombre de préférences est borné, les plus anciennes partent', () => {
	for (let rang = 0; rang < 210; rang += 1) noterPreference(`groupe-${rang}`, true);
	assert.equal(Object.keys(enregistre().valeurs).length, 200);
	assert.equal(lirePreference('groupe-0'), undefined);
	assert.equal(lirePreference('groupe-209'), true);
});
