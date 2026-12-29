import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { STYLES_DE_TEXTE } from './stylesDeTexte.ts';

test('le style « Phrase » de l’écran est celui que la porte des IA donne à un texte sans style', () => {
	const porte: unknown = JSON.parse(readFileSync(new URL('../../../crates/commandes/src/porte_ia/style-phrase.json', import.meta.url), 'utf-8'));
	assert.deepEqual(STYLES_DE_TEXTE.find(({ cle }) => cle === 'phrase')?.style, porte);
});
