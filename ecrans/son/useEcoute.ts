// Un élément <audio> et son état réel : ce que partagent l'écran Musiques et la bibliothèque d'une vidéo.
import { useEffect, useRef, useState } from 'react';

/** Le dernier son lancé : un seul joue à la fois, dans toute la fenêtre. */
let enCours: HTMLAudioElement | null = null;

/** Arrête le son d'à côté, s'il joue : Espace l'arrête avant d'en lancer un autre. */
export function arreterAilleurs(ici: HTMLAudioElement | null): boolean {
	if (enCours === null || enCours === ici || enCours.paused) return false;
	enCours.pause();
	return true;
}

export function useEcoute() {
	const son = useRef<HTMLAudioElement>(null);
	const [etat, setEtat] = useState({ lecture: false, instant: 0, duree: 0, panne: false });
	useEffect(() => { const element = son.current; return () => element?.pause(); }, []);
	const relire = () => { const element = son.current; if (element) setEtat({ lecture: !element.paused && !element.ended, instant: element.currentTime, duree: Number.isFinite(element.duration) ? element.duration : 0, panne: element.error !== null }); };
	/** Sans adresse : celle que l'élément a déjà. */
	const jouer = (adresse?: string) => {
		const element = son.current;
		if (!element) return;
		arreterAilleurs(element);
		enCours = element;
		if (adresse !== undefined && element.getAttribute('src') !== adresse) element.src = adresse;
		else if (element.error) element.load();
		element.play().catch(relire);
	};
	const arreter = () => son.current?.pause();
	const branchements = { ref: son, preload: 'none' as const, onLoadedMetadata: relire, onPlay: relire, onPause: relire, onTimeUpdate: relire, onEnded: relire, onError: relire };
	return { son, etat, relire, jouer, arreter, branchements };
}
