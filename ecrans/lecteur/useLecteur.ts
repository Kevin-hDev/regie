// Le lecteur : une vidéo, son état réel et son instant. L'instant se suit à part, pour ne pas redessiner l'écran 60 fois par seconde.
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { useAvis } from '../composants/Avis.tsx';
import { LECTURE_REFUSEE } from '../textes/video.ts';

export const VITESSES = [0.5, 1, 1.5, 2];
/** Quand la cadence du fichier n'est pas connue. */
const IMAGES_PAR_S = 30;

export type Lecteur = {
	poser: (video: HTMLVideoElement | null) => void; element: () => HTMLVideoElement | null; pret: boolean; panne: boolean;
	lecture: boolean; dureeS: number; vitesse: number; muet: boolean; format: number; /** La durée d'une image, en secondes. */ imageS: number;
	instant: () => number; suivre: (quand: () => void) => () => void;
	lire: () => void; pause: () => void; basculer: () => void; aller: (secondes: number) => void;
	changerVitesse: (vitesse: number) => void; changerMuet: () => void; recharger: () => void;
};

type Fichier = { dureeConnue: number | null; imagesParS?: number | null; /** Ce fichier a une image, et pas seulement du son. */ avecImage: boolean; /** Où commencer. */ departS?: number };

export function useLecteur({ dureeConnue, imagesParS = null, avecImage, departS = 0 }: Fichier): Lecteur {
	const [video, setVideo] = useState<HTMLVideoElement | null>(null);
	const [etat, setEtat] = useState({ pret: false, panne: false, lecture: false, dureeS: 0, vitesse: 1, muet: false, format: 9 / 16 });
	const abonnes = useRef(new Set<() => void>());
	// Pendant un déplacement, la vidéo rend encore l'ancien instant : on montre celui qui est demandé.
	const cible = useRef<number | null>(null);
	const suivante = useRef<number | null>(null);
	// Un autre fichier de la même vidéo reprend où l'on était.
	const dernier = useRef({ instant: departS, lisait: false });

	const prevenir = useCallback(() => { for (const quand of abonnes.current) quand(); }, []);
	useEffect(() => {
		if (video === null) return;
		let image = 0;
		const boucle = () => { prevenir(); image = video.paused ? 0 : requestAnimationFrame(boucle); };
		const relire = () => {
			// Un navigateur qui ne connaît pas l'image d'un fichier peut en lire le son seul, sans signaler d'erreur.
			const sansImage = avecImage && video.readyState >= 2 && video.videoWidth === 0;
			if (sansImage) video.pause();
			setEtat({
				pret: video.readyState >= 1, panne: sansImage || video.error !== null, lecture: !video.paused && !video.ended,
				dureeS: Number.isFinite(video.duration) ? video.duration : 0, vitesse: video.playbackRate, muet: video.muted,
				format: video.videoWidth > 0 ? video.videoWidth / video.videoHeight : 9 / 16,
			});
			if (!video.paused && image === 0) image = requestAnimationFrame(boucle);
			// À 1, un nouveau fichier est encore à zéro : le noter perdrait l'instant à reprendre.
			if (video.readyState >= 2) dernier.current = { instant: video.currentTime, lisait: !video.paused && !video.ended };
			prevenir();
		};
		const arrive = () => {
			cible.current = null;
			// Un seul déplacement à la fois : le dernier demandé part quand le précédent est fini.
			if (suivante.current !== null) { cible.current = suivante.current; video.currentTime = suivante.current; suivante.current = null; }
			relire();
		};
		const charge = () => {
			const { instant, lisait } = dernier.current;
			// Un déplacement coupé par le changement de fichier ne finit jamais : il se refait sur le nouveau.
			const vise = Math.min(suivante.current ?? cible.current ?? instant, video.duration);
			suivante.current = null;
			cible.current = vise > 0.05 ? vise : null;
			if (cible.current !== null) video.currentTime = cible.current;
			if (lisait) video.play().catch(() => relire());
			relire();
		};
		const evenements = ['loadeddata', 'play', 'playing', 'pause', 'ended', 'durationchange', 'ratechange', 'volumechange', 'emptied', 'error', 'timeupdate'];
		for (const nom of evenements) video.addEventListener(nom, relire);
		video.addEventListener('loadedmetadata', charge);
		video.addEventListener('seeked', arrive);
		// Une pause décidée par le téléphone pendant que l'écran était caché n'envoie pas toujours d'événement.
		document.addEventListener('visibilitychange', relire);
		relire();
		return () => {
			cancelAnimationFrame(image);
			for (const nom of evenements) video.removeEventListener(nom, relire);
			video.removeEventListener('loadedmetadata', charge);
			video.removeEventListener('seeked', arrive);
			document.removeEventListener('visibilitychange', relire);
			cible.current = null;
			suivante.current = null;
			video.pause();
			// Sortie de l'écran avec sa source, le navigateur continuerait à la charger.
			if (!video.isConnected) { video.removeAttribute('src'); video.load(); }
		};
	}, [video, prevenir, avecImage]);

	const dureeS = etat.dureeS || dureeConnue || 0;
	const dire = useAvis();
	return useMemo((): Lecteur => {
		const instant = () => suivante.current ?? cible.current ?? video?.currentTime ?? 0;
		const lire = () => {
			video?.play().catch((cause: DOMException) => {
				if (cause.name === 'AbortError') return;
				console.warn('Lecture refusée', cause.name);
				// Un fichier illisible se dit déjà à la place de la vidéo.
				if (video.error === null) dire(LECTURE_REFUSEE, { erreur: true });
			});
		};
		const pause = () => video?.pause();
		return {
			...etat, dureeS, imageS: 1 / (imagesParS || IMAGES_PAR_S), poser: setVideo, element: () => video, instant,
			suivre: (quand) => { abonnes.current.add(quand); return () => abonnes.current.delete(quand); },
			lire, pause, basculer: () => (video?.paused === false ? pause() : lire()),
			aller: (secondes) => {
				if (video === null) return;
				const vise = Math.max(0, Math.min(dureeS, secondes));
				if (video.seeking) suivante.current = vise;
				else { cible.current = vise; video.currentTime = vise; }
				prevenir();
			},
			changerVitesse: (vitesse) => { if (video) { video.defaultPlaybackRate = vitesse; video.playbackRate = vitesse; } },
			changerMuet: () => { if (video) video.muted = !video.muted; },
			recharger: () => { video?.load(); },
		};
	}, [video, etat, dureeS, imagesParS, prevenir, dire]);
}
