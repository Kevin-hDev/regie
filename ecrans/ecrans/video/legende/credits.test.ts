import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ajouterCredits } from './credits.ts';

const UN = 'Matin, par Alba (CC BY 4.0)';
const DEUX = 'Pluie, par Noé (CC BY 4.0)';

test('les crédits se rangent au bas, une seule fois', () => {
	const une = ajouterCredits('Bonjour\n', [UN]);
	assert.equal(une, `Bonjour\n\n${UN}`);
	assert.equal(ajouterCredits(une, [UN]), une);
	assert.equal(ajouterCredits(une, [UN, DEUX]), `Bonjour\n\n${UN}\n${DEUX}`);
});

test('un crédit déplacé ou espacé autrement par la personne est reconnu', () => {
	const texte = `  ${UN.replace(' par', '  par')} \nBonjour`;
	assert.equal(ajouterCredits(texte, [UN]), texte);
	assert.equal(ajouterCredits(texte, [UN, DEUX]), `${texte}\n\n${DEUX}`);
});

test('rien à ajouter ne change rien ; une légende vide ne commence pas par une ligne blanche', () => {
	assert.equal(ajouterCredits('Bonjour  ', []), 'Bonjour  ');
	assert.equal(ajouterCredits('', [UN, UN]), UN);
	assert.equal(ajouterCredits('', [`${UN}\n${DEUX}`]), `${UN}\n${DEUX}`);
});

test('un crédit s’écrit tel que le moteur le donne, espaces insécables compris', () => {
	const credit = 'Pluie fine\u00a0: merci à  Noé';
	assert.equal(ajouterCredits('Bonjour', [credit]), `Bonjour\n\n${credit}`);
	assert.equal(ajouterCredits('Pluie fine : merci à Noé', [credit]), 'Pluie fine : merci à Noé');
});
