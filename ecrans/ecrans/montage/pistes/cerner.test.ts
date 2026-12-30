import assert from 'node:assert/strict';
import { test } from 'node:test';
import { neuf } from '../dessus/reglerDessus.ts';
import { bandes, dansLeCadre, parRangee } from './cerner.ts';
import { cibles } from './gestes.ts';
import { montageJoue, pisteJouee, sonJoue } from './montageJoue.ts';

const texte = (id: string, debut_s: number) => ({ ...neuf({ sorte: 'texte', texte: 'Semis', style: montageJoue().sous_titres.style }, debut_s, 30, 2), id });
// a 0-4, b 4-10, c 10-15.
const poses = cibles(montageJoue({ pistes: [pisteJouee('v', 'voix', sonJoue('v1', 1, 2), sonJoue('v2', 5, 3))], dessus: [texte('t1', 1), texte('t2', 2)] }));
const lignes = parRangee(poses);
const rangs = ['dessus 0', 'dessus 1', 'film', 'v'].map((nom, rang) => ({ haut: rang * 40, bas: rang * 40 + 30, poses: lignes.get(nom)! }));

test('chaque rangée porte les siens ; deux textes qui se croisent en ont deux', () => {
	assert.deepEqual([...lignes].map(([nom, les]) => [nom, les.map(({ id }) => id).join(' ')]), [['dessus 0', 't2'], ['dessus 1', 't1'], ['film', 'a b c'], ['v', 'v1 v2']]);
});

test('le cadre prend tout ce qu’il touche, même un peu, et rien d’autre', () => {
	assert.deepEqual(dansLeCadre(rangs, { haut: 85, bas: 125, deS: 3.5, aS: 5.5 }), ['a', 'b', 'v2']);
	assert.deepEqual(dansLeCadre(rangs, { haut: 0, bas: 60, deS: 0, aS: 2.5 }), ['t2', 't1']);
	// Entre deux rangées, ou bord à bord dans le temps, rien n'est touché.
	assert.deepEqual(dansLeCadre(rangs, { haut: 111, bas: 119, deS: 0, aS: 15 }), []);
	assert.deepEqual(dansLeCadre(rangs, { haut: 80, bas: 110, deS: 4, aS: 10 }), ['b']);
});

test('les choisis trop étroits se réunissent ; ceux qui ont un bouton, et ceux qu’on ne voit pas, n’y sont pas', () => {
	const film = lignes.get('film')!;
	const vue = { deS: 0, aS: 15 };
	assert.deepEqual(bandes(film, new Set(['a', 'b', 'c']), new Set(), vue, 2), [{ debutS: 0, finS: 15 }]);
	assert.deepEqual(bandes(film, new Set(['a', 'c']), new Set(), vue, 2), [{ debutS: 0, finS: 4 }, { debutS: 10, finS: 15 }]);
	assert.deepEqual(bandes(film, new Set(['a', 'b', 'c']), new Set(['b']), { deS: 0, aS: 9 }, 2), [{ debutS: 0, finS: 4 }]);
});
