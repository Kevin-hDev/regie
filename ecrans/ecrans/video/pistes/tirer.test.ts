import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Piste } from '../../../plateforme/contrat/Piste.ts';
import { trouver, type Cadre, type EtatPistes } from './montage.ts';
import { coller, tirer, type Tirage } from './tirer.ts';

const cadre: Cadre = { dureeS: 60, dureeDe: () => 100 };
const base = { morceau: 'm', depart_s: 0, vitesse: 1, garder_hauteur: true, volume: -19, fondu_debut_s: 0, fondu_fin_s: 0 };
const pistes: Piste[] = [{ id: 'p', coupee: false, parties: [{ ...base, id: 'a', debut_s: 10, duree_s: 10 }, { ...base, id: 'b', debut_s: 30, duree_s: 10 }] }];
const apres = (tirage: Partial<Tirage>) => trouver((tirer(pistes, 'a', { prise: 'corps', deltaS: 0, versPiste: 0, idPiste: 'neuve', lectureS: 50, seuilS: 0.5, ...tirage }, cadre) as EtatPistes).pistes, 'a')!.partie;

test('un bord se colle au trait, au début, à la fin et aux autres morceaux', () => {
	assert.equal(coller(9.6, [0, 10], 0.5), 10);
	assert.equal(coller(9.4, [0, 10], 0.5), 9.4);
	assert.equal(apres({ deltaS: -9.7 }).debut_s, 0, 'le début de la vidéo');
	assert.equal(apres({ deltaS: 9.8 }).debut_s, 20, 'sa fin sur le début du voisin');
	assert.equal(apres({ deltaS: 30.3 }).debut_s, 40, 'la fin du voisin');
	assert.equal(apres({ deltaS: 5 }).debut_s, 15, 'rien à portée');
	assert.equal(apres({ prise: 'fin', deltaS: 4.7, lectureS: 25 }).duree_s, 15, 'le trait');
});

test('les coins règlent les fondus, au dixième, dans la longueur du morceau', () => {
	assert.equal(apres({ prise: 'fonduDebut', deltaS: 2.04 }).fondu_debut_s, 2);
	assert.equal(apres({ prise: 'fonduFin', deltaS: -3.3 }).fondu_fin_s, 3.3);
	assert.equal(apres({ prise: 'fonduFin', deltaS: 5 }).fondu_fin_s, 0);
	assert.equal(apres({ prise: 'fonduDebut', deltaS: 50 }).fondu_debut_s, 10);
});

test('vers le vide d’en dessous, la nouvelle piste garde le même nom pendant tout le geste', () => {
	const noms = [1, 2].map((deltaS) => (tirer(pistes, 'a', { prise: 'corps', deltaS, versPiste: 1, idPiste: 'neuve', lectureS: 50, seuilS: 0 }, cadre) as EtatPistes).pistes[1].id);
	assert.deepEqual(noms, ['neuve', 'neuve']);
});
