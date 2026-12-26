import assert from 'node:assert/strict';
import { test } from 'node:test';
import { aIgnorer, estDehors, etage, RACINE, trouveesDe } from './choix.ts';

const video = (dossier: string, regarder = 'a.mp4') => ({ titre: dossier, dossier, pieces: { regarder }, fichiers: 1 });
const PROJET = trouveesDe({ decoupe: 'dossier', videos: ['prod/cuisine/un', 'prod/cuisine/deux', 'prod/trois', 'tmp/a/x', 'tmp/a/y', 'tmp/b', 'seule'].map((d) => video(d)) });
const noms = (trouvees: { dossier: string }[]) => trouvees.map(({ dossier }) => dossier);

test('un étage montre ses dossiers, puis les vidéos posées seules', () => {
	const racine = etage(PROJET, RACINE);
	assert.deepEqual(racine.dossiers.map(({ lieu, dedans }) => [lieu, dedans.length]), [['./prod', 3], ['./tmp', 3]]);
	assert.deepEqual(noms(racine.seules), ['seule']);
	const prod = etage(racine.dossiers[0].dedans, './prod');
	assert.deepEqual([prod.dossiers.map(({ lieu }) => lieu), noms(prod.seules)], [['./prod/cuisine'], ['prod/trois']]);
});

test('un dossier décoché en entier s’écrit une fois, le reste vidéo par vidéo', () => {
	const sans = (...dehors: string[]) => aIgnorer(PROJET, ({ dossier }) => dehors.some((d) => `${dossier}/`.startsWith(`${d}/`)));
	assert.deepEqual(sans(), []);
	assert.deepEqual(sans('tmp'), ['tmp']);
	assert.deepEqual(sans('tmp/a', 'prod/cuisine/un', 'seule'), ['prod/cuisine/un', 'tmp/a', 'seule']);
	// Tout décocher puis en reprendre une : chaque autre reste dehors.
	const garde = aIgnorer(PROJET, ({ dossier }) => dossier !== 'prod/cuisine/un');
	assert.deepEqual(garde, ['prod/cuisine/deux', 'prod/trois', 'tmp', 'seule']);
	assert.deepEqual(noms(PROJET.filter((t) => !estDehors(t, new Set(garde)))), ['prod/cuisine/un']);
});

test('un choix de dossier tient quand on change la façon de lire', () => {
	const fichiers = trouveesDe({ decoupe: 'fichier', videos: [video('tmp/a', 'tmp/a/1.mp4'), video('tmporaire', 'tmporaire/2.mp4')] });
	assert.deepEqual(noms(fichiers.filter((t) => estDehors(t, new Set(['tmp'])))), ['tmp/a/1.mp4']);
});
