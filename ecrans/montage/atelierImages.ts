// Réservé aux essais : de fausses vidéos et de fausses photos, qui disent ce qu'on en a lu, peint, et laissé ouvert.
import assert from 'node:assert/strict';
import { setImmediate as souffler } from 'node:timers/promises';
import type { Montage } from '../plateforme/contrat/Montage.ts';
import type { Plan } from '../plateforme/contrat/Plan.ts';
import { images, type Ouvrir } from './images.ts';
import type { APeindre } from './peintre.ts';
import { vecteurs } from './vecteurs.ts';

const { avant } = vecteurs<{ avant: Montage }>('vecteurs-changer.json');
export const film = avant.medias.find(({ id }) => id === 'film')!;
const modele = avant.plans[0];
/** Des plans d'une seconde, chacun sur son média : `a`, `b`… ; 30 images par seconde. */
export const montageDe = (...noms: string[]): Montage => ({
	...avant, medias: [...new Set(noms)].map((id) => ({ ...film, id, genre: id === 'photo' ? 'image' as const : 'video' as const })),
	plans: noms.map((media, rang): Plan => ({ ...modele, id: `plan-${rang}`, media, debut_s: rang, duree_s: 1 })),
});

/** Passé la fin du fichier, c'est toujours sa dernière image. */
const rangDe = (instantS: number) => Math.floor(Math.min(instantS, film.mesures.duree_s - 1 / 60) * 30);

/** Un faux lecteur de médias, qui compte ce qui reste ouvert. `retenir` : les ouvertures attendent `laisser`. Fermé, le média `coupe` refuse ce qu'il lisait. */
export function atelier(montage: Montage, retenir = false) {
	const [ouverts, vivantes, erreurs] = [new Set<string>(), new Set<object>(), [] as unknown[]];
	const [peintes, lues, ouvertures, decodees]: string[][] = [[], [], [], []];
	let [laisser, plusOuverts, plusVivantes] = [() => {}, 0, 0];
	const porte = new Promise<void>((suite) => { laisser = suite; if (!retenir) suite(); });
	const image = (media: string, instantS: number) => {
		const nom = `${media} ${rangDe(instantS)}`;
		const rendue = { timestamp: 0, nom, close: () => { assert.ok(vivantes.delete(rendue), `${nom} fermée deux fois`); } };
		decodees.push(nom);
		vivantes.add(rendue);
		plusVivantes = Math.max(plusVivantes, vivantes.size);
		return rendue as unknown as VideoFrame;
	};
	const ouvrir: Ouvrir = {
		video: async (media) => {
			ouvertures.push(media);
			await porte;
			if (media === 'casse') throw new Error('illisible');
			ouverts.add(media);
			plusOuverts = Math.max(plusOuverts, ouverts.size);
			return {
				imageA: async (instantS) => { lues.push(media); await souffler(); if (media === 'coupe' && !ouverts.has(media)) throw new Error('fermé'); return image(media, instantS); },
				suite: async function* (instants) {
					// Comme la vraie : elle ne rend une image qu'en voyant la suivante, et prend sans frein les instants qui n'en apportent pas.
					let memes: number[] = [];
					for (const instantS of instants) {
						if (memes.length > 0 && rangDe(instantS) !== rangDe(memes[0])) { for (const un of memes) { await souffler(); yield image(media, un); } memes = []; }
						memes.push(instantS);
						assert.ok(memes.length < 1000, `${media} : lecture emballée, la page serait figée`);
					}
					for (const un of memes) { await souffler(); yield image(media, un); }
				},
				fermer: () => ouverts.delete(media),
			};
		},
		photo: async (media) => { await porte; ouverts.add(media); return { width: 4, close: () => { assert.ok(ouverts.delete(media)); } } as unknown as ImageBitmap; },
	};
	const peindre = (_: unknown, couches: APeindre[]) => {
		for (const { couche, image: une } of couches) if (couche.sorte === 'image' && une && !('timestamp' in une)) assert.ok(ouverts.has(couche.media), 'une photo peinte est ouverte');
		peintes.push(couches.flatMap(({ couche, image: une }) => (couche.sorte === 'texte' ? [couche.texte] : une ? [`${couche.cle.split(' ')[1]} ${(une as unknown as { nom?: string }).nom ?? 'photo'}`] : [])).join() || 'fond');
	};
	const regarde = { montage, cadre: { l: 1080, h: 1920 }, adresse: (id: string) => (id === 'absent' ? null : id) };
	return { ...images(regarde, peindre, (cause) => erreurs.push(cause), ouvrir), regarde, laisser, ouverts, vivantes, peintes, erreurs, lues, ouvertures, decodees, maxima: () => ({ medias: plusOuverts, images: plusVivantes }) };
}
export const attendre = async () => { for (let i = 0; i < 40; i++) await souffler(); };
export const rienNeReste = ({ ouverts, vivantes }: ReturnType<typeof atelier>) => assert.deepEqual([ouverts.size, vivantes.size], [0, 0], 'tout est fermé');
