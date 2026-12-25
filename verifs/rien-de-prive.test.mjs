import assert from 'node:assert/strict';
import { test } from 'node:test';
import { chercher } from './rien-de-prive.mjs';

const PERSONNE = ['/Users', 'dupont', 'Films'].join('/');
const ADRESSE = ['dupont', 'courrier.fr'].join('@');

test('ce qui est privé est attrapé', () => {
	assert.equal(chercher('a.md', `voir ${PERSONNE}`, []).length, 1);
	assert.equal(chercher('a.md', ADRESSE, []).length, 1);
	assert.equal(chercher('a.md', ['claude.ai', 'chat', 'x'].join('/'), []).length, 1);
	assert.equal(chercher('a.md', 'Chez DUPONT', ['dupont']).length, 1);
	assert.equal(chercher('dupont.md', '', ['dupont']).length, 1);
	assert.equal(chercher('ecrans/film.mp4', '', []).length, 1);
	assert.equal(chercher('exemple/dupont.mp4', '', ['dupont']).length, 1);
	assert.equal(chercher('exemple/film.mp4', `titre ${PERSONNE}`, []).length, 1);
});

test('ce qui est public passe', () => {
	assert.deepEqual(chercher('LICENSE', 'Kevin-hDev', ['hdev']), []);
	assert.deepEqual(chercher('exemple/film.mp4', '', []), []);
	assert.deepEqual(chercher('a.md', '/Users/<nom>/Films, 1@users.noreply.github.com', []), []);
});
