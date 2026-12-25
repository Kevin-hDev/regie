import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ecart, lireChiffre, phrase, valeur } from './chiffres.ts';

/** Les espaces insécables redeviennent des espaces : l'essai se lit. */
const lu = (texte: string) => texte.replace(/\s/g, ' ');

test('valeur : jamais 0 pour ce qui n’est pas noté, et chaque mesure à sa façon', () => {
	assert.equal(valeur('vues', null), 'pas noté');
	assert.equal(valeur('vues', 0), '0');
	assert.equal(lu(valeur('vues', 12400)), '12 400');
	assert.equal(lu(valeur('temps_moyen_s', 12.7)), '12,7 s');
	assert.equal(lu(valeur('partis_avant_3_s', 37.6)), '37,6 %');
});

test('phrase : le nombre avec ses mots', () => {
	assert.equal(lu(phrase('vues', 12400)), '12 400 vues');
	assert.equal(lu(phrase('vues', 1)), '1 vue');
	assert.equal(lu(phrase('commentaires', 2)), '2 commentaires');
	assert.equal(lu(phrase('jaime', 23)), "23 J'aime");
	assert.equal(lu(phrase('temps_moyen_s', 12.7)), '12,7 s en moyenne');
	assert.equal(lu(phrase('partis_avant_3_s', 37.6)), '37,6 % partis avant 3 s');
});

test('lireChiffre : vide, faux, et ce qui se comprend', () => {
	assert.equal(lireChiffre('vues', '  '), null);
	assert.equal(lireChiffre('vues', '12 400'), 12400);
	assert.equal(lireChiffre('vues', '12\u202f400'), 12400);
	assert.equal(lireChiffre('temps_moyen_s', '12,7'), 12.7);
	assert.equal(lireChiffre('partis_avant_3_s', '37.6 %'), 37.6);
	for (const faux of ['-1', 'douze', '1,5', '1e3', '1000000000001']) assert.equal(lireChiffre('vues', faux), 'faux', faux);
	assert.equal(lireChiffre('partis_avant_3_s', '140'), 'faux');
	assert.equal(lireChiffre('partis_avant_3_s', '100'), 100);
});

test('ecart : le signe, l’égalité, et rien quand une valeur manque', () => {
	assert.equal(lu(ecart('vues', 800, 2000)), '+ 1 200');
	assert.equal(lu(ecart('partis_avant_3_s', 37.8, 35.7)), '− 2,1 %');
	assert.equal(ecart('vues', 5, 5), '=');
	assert.equal(ecart('vues', null, 5), '');
	assert.equal(ecart('vues', 5, null), '');
});
