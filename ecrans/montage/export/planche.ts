// Les images d'un montage qu'une IA demande : une seule, ou rangées en planche avec leur instant écrit dessous.
import { ENVOI_OCTETS, IMAGES_BANDE_PX } from '../../plateforme/contrat/bornes.ts';
import type { ExportEnCours } from '../../plateforme/contrat/ExportEnCours.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import { peintre } from '../peintre.ts';
import type { Envoi } from './envois.ts';
import { images } from './images.ts';

const QUALITE = 0.85;

/** Autant de colonnes qu'il en faut pour que la planche soit la plus proche d'un carré. */
export function colonnes(total: number, largeur: number, hauteur: number): number {
	const ecart = (c: number) => Math.abs(Math.log((c * largeur) / (Math.ceil(total / c) * (hauteur + IMAGES_BANDE_PX))));
	return Array.from({ length: total }, (_, i) => i + 1).reduce((mieux, c) => (ecart(c) < ecart(mieux) ? c : mieux));
}

/** `0:05,0` : minutes, secondes, dixième. */
export function instantEcrit(secondes: number): string {
	const dixiemes = Math.round(secondes * 10);
	return `${Math.floor(dixiemes / 600)}:${String(Math.floor(dixiemes / 10) % 60).padStart(2, '0')},${dixiemes % 10}`;
}

/** Rend le nombre d'images dessinées ; `null` : arrêté. */
export async function planche(voulu: ExportEnCours, medias: Record<Id, string>, envoi: Envoi, arrete: () => boolean): Promise<number | null> {
	const { largeur: l, hauteur: h, images: total } = voulu;
	const seule = total === 1;
	const par = seule ? 1 : colonnes(total, l, h);
	const caseH = h + (seule ? 0 : IMAGES_BANDE_PX);
	// Du gris entre deux images : collées, on ne voit plus laquelle coupe un mot au bord.
	const caseL = l + IMAGES_BANDE_PX;
	const toile = new OffscreenCanvas(par * caseL - IMAGES_BANDE_PX, Math.ceil(total / par) * caseH);
	const feuille = toile.getContext('2d')!;
	feuille.fillStyle = '#555';
	feuille.fillRect(0, 0, toile.width, toile.height);
	feuille.font = `${IMAGES_BANDE_PX * 0.6}px sans-serif`;
	feuille.textAlign = 'center';
	feuille.textBaseline = 'middle';
	feuille.fillStyle = '#fff';
	const calque = new OffscreenCanvas(l, h);
	const dessin = peintre(calque);
	try {
		let n = 0;
		for await (const couches of images(voulu, medias)) {
			if (arrete()) return null;
			dessin.peindre(voulu.montage.format.fond, couches);
			const [x, y] = [(n % par) * caseL, Math.floor(n / par) * caseH];
			// Sans attendre : la carte graphique efface sa toile dès que la page rend la main.
			feuille.drawImage(calque, x, y);
			if (!seule) feuille.fillText(instantEcrit(voulu.instants![n]), x + l / 2, y + h + IMAGES_BANDE_PX / 2);
			n += 1;
			await envoi(0, n, null);
		}
		const octets = new Uint8Array(await (await toile.convertToBlob({ type: 'image/jpeg', quality: QUALITE })).arrayBuffer());
		for (let place = 0; place < octets.length; place += ENVOI_OCTETS) await envoi(place, n, octets.subarray(place, place + ENVOI_OCTETS));
		return n;
	} finally {
		dessin.fermer();
	}
}
