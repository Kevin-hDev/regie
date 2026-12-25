// Une réponse jouée qui invente sa phrase prouve un écran que personne ne verra.
import assert from 'node:assert/strict';
import { globSync, readFileSync } from 'node:fs';
import { test } from 'node:test';
import { REFUS } from '../essais/motsDuMoteur.ts';

test('chaque refus joué existe mot pour mot dans le moteur', () => {
	const moteur = globSync('crates/*/src/**/*.rs').filter((fichier) => !fichier.includes('essais')).map((fichier) => readFileSync(fichier, 'utf8')).join('\n');
	assert.ok(moteur.length > 100_000);
	for (const { message } of Object.values(REFUS)) assert.ok(moteur.includes(`"${message}"`), message);
});
