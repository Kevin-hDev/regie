import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { enErreur, ErreurRegie } from './plateforme.ts';

const ECRANS = fileURLToPath(new URL('..', import.meta.url));
const INTERDIT = /@tauri-apps\/|\bfetch\s*\(|\bnew\s+(?:EventSource|XMLHttpRequest|WebSocket)\b|\bsendBeacon\b|dangerouslySetInnerHTML/;

test("seule plateforme/ parle au reste, et aucun texte n'est lu comme du HTML", () => {
	const fautifs = readdirSync(ECRANS, { recursive: true, encoding: 'utf8' })
		.filter((nom) => /\.(?:ts|tsx|html)$/.test(nom) && !nom.endsWith('.test.ts'))
		.map((nom) => relative(ECRANS, join(ECRANS, nom)).replaceAll('\\', '/'))
		.filter((nom) => {
			const code = readFileSync(join(ECRANS, nom), 'utf8');
			return nom.startsWith('plateforme/') ? code.includes('dangerouslySetInnerHTML') : INTERDIT.test(code);
		});
	assert.deepEqual(fautifs, []);
});

test('une erreur de Régie garde son code, un échec inconnu perd son détail', () => {
	const connue = enErreur({ code: 'occupe', message: 'Attends un instant.', reessayable: true });
	assert.ok(connue instanceof ErreurRegie);
	assert.deepEqual([connue.code, connue.message, connue.reessayable], ['occupe', 'Attends un instant.', true]);
	const inconnue = enErreur(new Error('chemin/secret introuvable'));
	assert.equal(inconnue.code, 'interne');
	assert.doesNotMatch(inconnue.message, /secret/);
});
