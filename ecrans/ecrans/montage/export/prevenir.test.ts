import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { EtatFichier } from '../../../plateforme/contrat/EtatFichier.ts';
import type { MontageVu } from '../../../plateforme/contrat/MontageVu.ts';
import type { Rayon } from '../../../plateforme/contrat/Rayon.ts';
import { MONTAGE_NEUTRE, PLAN_NEUTRE } from '../../../montage/neutre.ts';
import { avertissements, empechement } from './prevenir.ts';

const media = (id: string, duree_s: number, codec_son: string | null = 'aac') => ({ id, nom: `${id}.mp4`, mesures: { duree_s, codec_son } });
const son = (morceau: string, debut_s: number, duree_s: number | null = null) => ({ id: `s-${morceau}`, morceau, debut_s, depart_s: 0, duree_s, vitesse: 1 });
const piste = (sorte: Rayon, parties: ReturnType<typeof son>[], coupee = false) => ({ id: `${sorte}${parties.length}${coupee}`, sorte, coupee, parties });
/** Six secondes d'image, à 30 images par seconde. */
const vu = (pistes: ReturnType<typeof piste>[] = [], autour: { plans_muets?: boolean; fichiers?: Record<string, EtatFichier> } = {}): MontageVu => {
	const medias = [media('semis', 20), media('pluie', 4), media('guitare', 60)];
	return {
		montage: { ...MONTAGE_NEUTRE, plans_muets: autour.plans_muets ?? false, medias, plans: [{ ...PLAN_NEUTRE, media: 'semis', duree_s: 6 }], pistes },
		medias: Object.fromEntries(medias.map(({ id }) => [id, { fichier: autour.fichiers?.[id] ?? 'present' }])),
	} as unknown as MontageVu;
};

test('rien à dire quand tout s’entend et tient dans la vidéo', () => {
	assert.deepEqual(avertissements(vu([piste('bruitage', [son('pluie', 2)])])), []);
	assert.deepEqual(avertissements(vu([piste('musique', [son('guitare', 0, 6)])])), []);
	assert.deepEqual(avertissements(vu([piste('voix', [], true)])), [], 'une piste coupée et vide n’enlève rien');
});

test('un son dépasse dès qu’il s’entendrait plus d’une image après la dernière', () => {
	assert.deepEqual(avertissements(vu([piste('bruitage', [son('pluie', 2 + 1 / 30)])])), []);
	assert.match(avertissements(vu([piste('bruitage', [son('pluie', 2.1)])])).join(), /^« pluie\.mp4 » dépasse la dernière image/);
	assert.match(avertissements(vu([piste('voix', [son('guitare', 0)]), piste('bruitage', [son('pluie', 5)])])).join(), /^2 sons dépassent/);
	assert.deepEqual(avertissements(vu([piste('musique', [son('guitare', 0)])])), [], 'une musique plus longue finit avec son fondu');
});

test('une piste coupée se nomme, et ce qui y dépasse ne compte plus', () => {
	assert.deepEqual(avertissements(vu([piste('voix', [son('pluie', 0)]), piste('voix', [son('guitare', 0)], true)], { plans_muets: true })), ['Son coupé, absent de la vidéo : Vidéo, Voix 2.']);
});

test('un fichier perdu ou resté en ligne empêche, sauf s’il ne sert pas', () => {
	assert.equal(empechement(vu()), null);
	assert.equal(empechement(vu([], { fichiers: { semis: 'source_absente' } })), 'Il manque « semis.mp4 ». Retrouve-le dans le montage, puis exporte.');
	assert.equal(empechement(vu([piste('musique', [son('guitare', 0)])], { fichiers: { guitare: 'dans_le_nuage' } })), '« guitare.mp4 » est resté en ligne. Télécharge-le sur cet ordinateur, puis exporte.');
	assert.equal(empechement(vu([piste('musique', [son('guitare', 0)], true)], { fichiers: { guitare: 'introuvable', pluie: 'introuvable' } })), null);
});
