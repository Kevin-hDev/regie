import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { chercher, police } from './rien-de-prive.mjs';

const PERSONNE = ['/Users', 'dupont', 'Films'].join('/');
const ADRESSE = ['dupont', 'courrier.fr'].join('@');

test('ce qui est privé est attrapé', () => {
	assert.equal(chercher('a.md', `voir ${PERSONNE}`, []).length, 1);
	for (const barre of ['\\', '\\\\']) assert.equal(chercher('a.md', ['c:', 'Users', 'dupont'].join(barre), []).length, 1);
	assert.equal(chercher('a.txt', [...'Chez Dupont'].join('\0'), ['dupont']).length, 1);
	assert.equal(chercher('a.md', ADRESSE, []).length, 1);
	assert.equal(chercher('a.md', ['claude.ai', 'chat', 'x'].join('/'), []).length, 1);
	assert.equal(chercher('a.md', 'Chez DUPONT', ['dupont']).length, 1);
	assert.equal(chercher('dupont.md', '', ['dupont']).length, 1);
	for (const media of ['film.mp4', 'film.avi', 'photo.tiff', 'tout.zip']) assert.equal(chercher(`ecrans/${media}`, '', []).length, 1);
	assert.equal(chercher('exemple/dupont.mp4', '', ['dupont']).length, 1);
	assert.equal(chercher('exemple/film.mp4', `titre ${PERSONNE}`, []).length, 1);
});

test('ce qui est public passe', () => {
	assert.deepEqual(chercher('LICENSE', 'Kevin-hDev', ['hdev']), []);
	assert.deepEqual(chercher('exemple/film.mp4', '', []), []);
	assert.deepEqual(chercher('a.md', '/Users/<nom>/Films, 1@users.noreply.github.com', []), []);
});

test('un fichier nettoyé sans être redonné à Git est refusé quand même', () => {
	const depot = mkdtempSync(join(tmpdir(), 'regie-prive-'));
	const git = (...suite) => execFileSync('git', suite, { cwd: depot, stdio: 'pipe' });
	const controler = () => spawnSync(process.execPath, [fileURLToPath(new URL('rien-de-prive.mjs', import.meta.url))], { cwd: depot }).status;
	const ecrire = (texte) => writeFileSync(join(depot, 'é.md'), texte);
	try {
		git('init', '--quiet');
		writeFileSync(join(depot, '.git', 'info', 'mots-prives.txt'), 'dupont\n');
		ecrire('Chez Dupont');
		git('add', '.');
		assert.equal(controler(), 1);
		ecrire('Chez personne');
		assert.equal(controler(), 1);
		git('add', '.');
		assert.equal(controler(), 0);
	} finally {
		rmSync(depot, { recursive: true });
	}
});

test('chaque police livrée se lit : son auteur, et rien que des textes', () => {
	const dossier = fileURLToPath(new URL('../ecrans/public/polices/', import.meta.url));
	const polices = readdirSync(dossier).filter((nom) => nom.endsWith('.woff2'));
	assert.ok(polices.length >= 14);
	for (const nom of polices) {
		const dit = police(readFileSync(join(dossier, nom))).toString('latin1').replaceAll('\0', '');
		assert.match(dit, /Copyright|\(c\)|©|SIL Open Font/i, nom);
		assert.deepEqual(chercher(nom, dit, []), []);
	}
});
