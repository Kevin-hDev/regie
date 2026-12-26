// Une réponse jouée qui invente sa phrase prouve un écran que personne ne verra.
import assert from 'node:assert/strict';
import { globSync, readFileSync } from 'node:fs';
import { test } from 'node:test';
import { QUESTION_POSEE } from '../ecrans/textes/questions.ts';
import { REFUS } from '../essais/motsDuMoteur.ts';

test('chaque phrase reprise du moteur y existe, mot pour mot', () => {
	const moteur = globSync('crates/*/src/**/*.rs').filter((fichier) => !fichier.includes('essais')).map((fichier) => readFileSync(fichier, 'utf8')).join('\n');
	assert.ok(moteur.length > 100_000);
	for (const message of [QUESTION_POSEE, ...Object.values(REFUS).map(({ message }) => message)]) assert.ok(moteur.includes(`"${message}"`), message);
});
