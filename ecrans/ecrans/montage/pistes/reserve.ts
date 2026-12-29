// Les images des plans et les niveaux des sons, ouverts une fois pour toutes les pistes et rendus avec l'écran.
import { useCallback, useEffect, useState } from 'react';
import { sonPret } from '../../../montage/son.ts';
import { usePlateforme } from '../../../plateforme/contexte.tsx';
import { MEDIAS_MAX, SONS_MONTAGE_MAX } from '../../../plateforme/contrat/bornes.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { MontageVu } from '../../../plateforme/contrat/MontageVu.ts';
import type { Partie } from '../../../plateforme/contrat/Partie.ts';
import { lireOctets } from '../../../plateforme/octets.ts';
import { introuvable } from '../introuvable.ts';
import { magasin } from './magasin.ts';
import { niveauxLus, type NiveauxDuSon } from './niveaux.ts';
import type { Images } from './peindrePlans.ts';

/** La hauteur d'une bande d'images : une photo entière, gardée pour chaque plan, prendrait cent fois plus de place. */
const PHOTO_PX = 96;

async function ouvrirImage(adresse: string): Promise<HTMLImageElement> {
	const image = new Image();
	image.src = adresse;
	await image.decode();
	return image;
}
async function reduire(adresse: string): Promise<HTMLCanvasElement> {
	const image = await ouvrirImage(adresse);
	const petite = document.createElement('canvas');
	Object.assign(petite, { width: Math.max(1, Math.round((image.naturalWidth / image.naturalHeight) * PHOTO_PX)), height: PHOTO_PX });
	petite.getContext('2d')?.drawImage(image, 0, 0, petite.width, petite.height);
	return petite;
}

/** Ce que les toiles demandent en peignant ; `suivre` les prévient quand ce qui manquait arrive. */
export function useReserve({ montage: { medias: ecrits }, medias, sons }: MontageVu) {
	const plateforme = usePlateforme();
	const [{ bandes, photos, niveaux, suivre, fermer }] = useState(() => {
		const bandes = magasin((adresse) => ouvrirImage(plateforme.media(adresse)), MEDIAS_MAX);
		const photos = magasin((adresse) => reduire(plateforme.media(adresse)), MEDIAS_MAX);
		const niveaux = magasin(async (adresse, arret) => niveauxLus(new Uint8Array(await lireOctets(plateforme.media(adresse), arret))), MEDIAS_MAX + SONS_MONTAGE_MAX);
		const tous = [bandes, photos, niveaux];
		return {
			bandes, photos, niveaux, fermer: () => { for (const un of tous) un.fermer(); },
			suivre: (quand: () => void) => { const arreter = tous.map((un) => un.suivre(quand)); return () => { for (const un of arreter) un(); }; },
		};
	});
	useEffect(() => fermer, [fermer]);
	const imagesDe = useCallback((id: Id): Images => {
		const vu = medias[id];
		if (introuvable(vu)) return { type: 'manque' };
		if (vu?.bande) {
			const image = bandes.lire(vu.bande.adresse);
			return image === null ? { type: 'rien' } : { type: 'bande', bande: vu.bande, image };
		}
		const adresse = ecrits.find((media) => media.id === id)?.genre === 'image' ? vu?.legere ?? vu?.original : null;
		const photo = adresse ? photos.lire(adresse) : null;
		return photo === null ? { type: 'rien' } : { type: 'photo', image: photo };
	}, [bandes, photos, medias, ecrits]);
	const niveauxDe = useCallback((partie: Partie): NiveauxDuSon | null => {
		const { son, etire } = sonPret(sons, partie);
		const lus = son ? niveaux.lire(son.niveaux) : null;
		return lus === null ? null : { ...lus, etire };
	}, [niveaux, sons]);
	return { imagesDe, niveauxDe, suivre };
}
export type Reserve = ReturnType<typeof useReserve>;
