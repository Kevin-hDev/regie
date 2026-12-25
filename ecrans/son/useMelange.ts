// Joue les musiques choisies en même temps que la vidéo, et les garde calées sur elle.
import { useCallback, useEffect, useRef, useState } from 'react';
import type { Lecteur } from '../lecteur/useLecteur.ts';
import type { Partie } from '../plateforme/contrat/Partie.ts';
import type { Piste } from '../plateforme/contrat/Piste.ts';
import { sortieDuSon } from './contexte.ts';
import { cleEtire, lacherEtires, lireEtire, lireMorceau } from './ondes.ts';
import { pistesEntendues } from './mixage.ts';
import { monterMelange, type Melange, type SonDePartie } from './monterMelange.ts';

// Au-delà, on entendrait la musique partir de côté.
const ECART_MAX_S = 0.08;
const CONTROLE_MS = 1000;
// Un curseur de vitesse passe par des dizaines de valeurs : seule celle où il s'arrête vaut le calcul.
const POSE_MS = 250;

/** adresses : où lire chaque morceau ; ceux qui manquent se taisent. */
type Voulu = { adresses: ReadonlyMap<string, string>; pistes: Piste[] } | null;
export type EtatMelange = 'rien' | 'lit' | 'pret' | 'panne';

const seEtire = ({ garder_hauteur, vitesse }: Partie) => garder_hauteur && vitesse !== 1;

export function useMelange(lecteur: Lecteur, voulu: Voulu): { etat: EtatMelange; reessayer: () => void } {
	const { element, muet, dureeS } = lecteur;
	const video = element();
	const [sons, setSons] = useState<ReadonlyMap<string, AudioBuffer | null>>(new Map());
	const [tour, setTour] = useState(0);
	const melange = useRef<Melange | null>(null);
	const courant = useRef({ voulu, sons });
	courant.current = { voulu, sons };

	const parties = voulu === null ? [] : pistesEntendues(voulu.pistes).flatMap((piste) => piste.parties).filter(({ morceau }) => voulu.adresses.has(morceau));
	const cles = JSON.stringify([...new Set(parties.map(({ morceau }) => voulu!.adresses.get(morceau)!))]);
	const etires = JSON.stringify([...new Set(parties.filter(seEtire).map((partie) => JSON.stringify([voulu!.adresses.get(partie.morceau), partie.vitesse])))]);
	const garder = useCallback((cle: string, lecture: Promise<AudioBuffer>, encore: () => boolean) => {
		const poser = (son: AudioBuffer | null) => { if (encore()) setSons((avant) => new Map(avant).set(cle, son)); };
		lecture.then(poser, (cause: unknown) => { console.warn('Morceau illisible', cause); poser(null); });
	}, []);

	useEffect(() => {
		const adresses = JSON.parse(cles) as string[];
		if (adresses.length === 0) return;
		let parti = false;
		sortieDuSon();
		// Ce qui ne sert plus est lâché : un son décodé pèse des dizaines de mégaoctets.
		setSons((avant) => new Map([...avant].filter(([cle, son]) => son !== null && adresses.some((adresse) => cle.startsWith(adresse)))));
		for (const adresse of adresses) garder(adresse, lireMorceau(adresse), () => !parti);
		return () => { parti = true; };
	}, [cles, tour, garder]);
	useEffect(() => {
		const voulus = (JSON.parse(etires) as string[]).map((texte) => JSON.parse(texte) as [string, number]);
		const utiles = voulus.map((voulue) => cleEtire(...voulue));
		let parti = false;
		const attente = setTimeout(() => {
			setSons((avant) => new Map([...avant].filter(([cle]) => !cle.includes(' ') || utiles.includes(cle))));
			lacherEtires(utiles);
			for (const [adresse, vitesse] of voulus) garder(cleEtire(adresse, vitesse), lireEtire(adresse, vitesse), () => !parti);
		}, POSE_MS);
		return () => { parti = true; clearTimeout(attente); };
	}, [etires, tour, garder]);

	const sonDe = useCallback((partie: Partie): SonDePartie | null => {
		const { voulu: actuel, sons: lus } = courant.current;
		const adresse = actuel?.adresses.get(partie.morceau);
		if (adresse === undefined) return null;
		const etire = seEtire(partie) ? lus.get(cleEtire(adresse, partie.vitesse)) : undefined;
		// En attendant le son étiré, on entend déjà la bonne vitesse, avec une autre hauteur.
		const tampon = etire ?? lus.get(adresse);
		return tampon ? { tampon, etire: Boolean(etire) } : null;
	}, []);

	const joue = voulu !== null;
	useEffect(() => {
		if (video === null || !joue || muet || dureeS === 0) return;
		const arreter = () => { melange.current?.arreter(); melange.current = null; };
		const demarrer = () => {
			arreter();
			const { voulu: actuel } = courant.current;
			if (video.paused || video.seeking || video.ended || actuel === null) return;
			melange.current = monterMelange(sortieDuSon(), { voix: null, pistes: actuel.pistes, sonDe, depuis: video.currentTime, dureeS, rythme: video.playbackRate });
			melange.current.demarrer();
		};
		const caler = () => { if (melange.current !== null && Math.abs(melange.current.instant() - video.currentTime) > ECART_MAX_S) demarrer(); };
		const departs = ['playing', 'seeked', 'ratechange'];
		const arrets = ['pause', 'waiting', 'seeking', 'ended', 'emptied'];
		for (const nom of departs) video.addEventListener(nom, demarrer);
		for (const nom of arrets) video.addEventListener(nom, arreter);
		const minuteur = setInterval(caler, CONTROLE_MS);
		demarrer();
		return () => {
			clearInterval(minuteur);
			for (const nom of departs) video.removeEventListener(nom, demarrer);
			for (const nom of arrets) video.removeEventListener(nom, arreter);
			arreter();
		};
	}, [video, joue, muet, dureeS, sonDe]);

	const signature = JSON.stringify(voulu?.pistes);
	useEffect(() => { const { voulu: actuel } = courant.current; if (actuel !== null) melange.current?.regler(actuel.pistes); }, [signature, sons]);

	const lus = parties.map((partie) => { const adresse = voulu!.adresses.get(partie.morceau)!; return sons.get(seEtire(partie) ? cleEtire(adresse, partie.vitesse) : adresse); });
	const etat: EtatMelange = lus.length === 0 ? 'rien' : lus.includes(null) ? 'panne' : lus.includes(undefined) ? 'lit' : 'pret';
	return { etat, reessayer: () => setTour((avant) => avant + 1) };
}
