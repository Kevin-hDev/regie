import assert from 'node:assert/strict';
import { test } from 'node:test';
import { aTraduire, catalogue, defauts, FORMES } from './langues.mjs';

const phrases = aTraduire();

test('les phrases des deux côtés se lisent dans le code', () => {
	assert.ok(phrases.ecrans.size > 1500 && phrases.moteur.size > 650);
});

for (const langue of Object.keys(FORMES)) {
	test(`${langue} : chaque phrase est traduite, avec ses trous et ses accords, et rien n'est en trop`, () => {
		for (const [cote, voulues] of Object.entries(phrases)) {
			const faites = catalogue(cote, langue);
			assert.deepEqual([...voulues.keys()].filter((phrase) => !Object.hasOwn(faites, phrase)), [], `${cote} : à traduire`);
			assert.deepEqual(Object.keys(faites).filter((phrase) => !voulues.has(phrase)), [], `${cote} : phrases qui ne servent plus`);
			assert.deepEqual(Object.entries(faites).flatMap(([phrase, traduite]) => defauts(phrase, traduite, langue).map((defaut) => `${phrase} : ${defaut}`)), []);
		}
	});
}

test('une traduction bancale est vue', () => {
	assert.deepEqual(defauts('{0} {0#vidéo|vidéos}', '{0} {0#video|videos}', 'en'), []);
	assert.deepEqual(defauts('{} sur {}', '{1} / {0}', 'en'), []);
	assert.deepEqual(defauts('{taille:.1} Mo', '{taille:.1} MB', 'en'), []);
	for (const [francais, traduite, langue] of [['Vu {0}', 'Seen', 'en'], ['{0} {0#a|b}', '{0} {0#x|y}', 'ru'], ['{0} {0#a|b}', '{0} {1#x|y}', 'en'], ['Oui', '', 'es'], [' et ', 'and', 'en'], ['« a »', '« a »', 'en'], ['Quoi ?', 'What ?', 'en']]) assert.equal(defauts(francais, traduite, langue).length, 1, traduite);
});
