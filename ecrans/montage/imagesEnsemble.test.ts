import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Dessus } from '../plateforme/contrat/Dessus.ts';
import { atelier, attendre, film, montageDe, rienNeReste } from './atelierImages.ts';

test('pendant une transition les deux plans se montrent, chacun gardant son bord ; et autant de vidéos dessus qu’il en faut', async () => {
	const montage = montageDe('a', 'b');
	montage.plans[0] = { ...montage.plans[0], transition: { sorte: 'fondu', duree_s: 0.4 } };
	const dessus = (id: string, debut_s: number): Dessus => ({ id, debut_s, duree_s: 0.5, x: 0, y: 0, rotation: 0, opacite: 1, arrivee: 'aucune', depart: 'aucune', contenu: { sorte: 'media', media: id, depart_s: 2, largeur: 0.3 } });
	const noms = ['c', 'd', 'e', 'f', 'g', 'h'];
	montage.medias.push(...noms.map((id) => ({ ...film, id })));
	montage.dessus = noms.map((id) => dessus(id, 1.5));
	const attendues: Record<number, string> = {
		23: 'plan-0 a 23', 24: 'plan-0 a 24,plan-1 b 30', 29: 'plan-0 a 29,plan-1 b 30', 31: 'plan-0 a 29,plan-1 b 31', 35: 'plan-0 a 29,plan-1 b 35', 36: 'plan-1 b 36',
		46: ['plan-1 b 46', ...noms.map((nom) => `${nom} ${nom} 61`)].join(),
	};
	const lieu = atelier(montage);
	for (const [n, attendue] of Object.entries(attendues)) { lieu.viser(Number(n)); await attendre(); assert.equal(lieu.peintes.at(-1), attendue, 'à l’arrêt'); }
	assert.equal(lieu.vivantes.size, 7);
	lieu.viser(0);
	await attendre();
	for (let n = 0; n < 60; n++) {
		lieu.suivre(n);
		await attendre();
		lieu.suivre(n);
		if (attendues[n]) assert.equal(lieu.peintes.at(-1), attendues[n], 'en lecture');
	}
	assert.ok(lieu.ouverts.size <= 7);
	lieu.fermer();
	await attendre();
	rienNeReste(lieu);
	assert.deepEqual(lieu.erreurs, []);
});
