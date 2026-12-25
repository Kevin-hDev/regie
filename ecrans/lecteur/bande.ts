// Quelques images de la vidéo, prises à intervalles réguliers, pour la piste « Image ».
import { useEffect, useState } from 'react';

export const IMAGES = 12;
const LARGEUR = 54;
const VIDEOS_GARDEES = 20;
const gardees = new Map<string, string[]>();

const evenement = (video: HTMLVideoElement, nom: string, arret: AbortSignal) => new Promise<void>((suite, refuser) => {
	video.addEventListener(nom, () => suite(), { once: true, signal: arret });
	video.addEventListener('error', () => refuser(new Error('vidéo illisible')), { once: true, signal: arret });
	arret.addEventListener('abort', () => refuser(new DOMException('arrêté', 'AbortError')), { once: true });
});

async function prendre(adresse: string, arret: AbortSignal, montrer: (images: string[]) => void): Promise<void> {
	const video = document.createElement('video');
	// Dans la vraie fenêtre, le média vient d'une autre origine (regie://) : sans cet accord, toDataURL est refusé.
	Object.assign(video, { muted: true, preload: 'auto', playsInline: true, crossOrigin: 'anonymous', src: adresse });
	try {
		await evenement(video, 'loadeddata', arret);
		const toile = document.createElement('canvas');
		toile.width = LARGEUR;
		toile.height = Math.round((LARGEUR * video.videoHeight) / video.videoWidth);
		const images: string[] = [];
		for (let rang = 0; rang < IMAGES; rang += 1) {
			video.currentTime = ((rang + 0.5) / IMAGES) * video.duration;
			await evenement(video, 'seeked', arret);
			toile.getContext('2d')!.drawImage(video, 0, 0, toile.width, toile.height);
			images.push(toile.toDataURL('image/jpeg', 0.7));
			montrer([...images]);
		}
		gardees.set(adresse, images);
		if (gardees.size > VIDEOS_GARDEES) gardees.delete(gardees.keys().next().value!);
	} finally {
		video.removeAttribute('src');
		video.load();
	}
}

/** Les images déjà prises, au plus `IMAGES` ; null : ce fichier n'en donne pas. */
export function useBande(adresse: string | null): string[] | null {
	const [prises, setPrises] = useState<{ adresse: string; images: string[] | null } | null>(null);
	useEffect(() => {
		if (adresse === null || gardees.has(adresse)) return;
		const arret = new AbortController();
		prendre(adresse, arret.signal, (images) => setPrises({ adresse, images })).catch((cause: unknown) => {
			if (arret.signal.aborted) return;
			console.warn('Images de la piste', cause);
			setPrises({ adresse, images: null });
		});
		return () => arret.abort();
	}, [adresse]);
	if (adresse === null) return [];
	return gardees.get(adresse) ?? (prises?.adresse === adresse ? prises.images : []);
}
