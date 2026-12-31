// Le lecteur d'un montage, sous la même forme que celui d'une vidéo (`useLecteur`) : les pistes et le clavier s'en servent sans
// savoir lequel ils ont. L'horloge est celle du son ; l'image la suit, et saute quand elle est en retard.
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import type { Lecteur } from '../lecteur/useLecteur.ts';
import type { FormatMontage } from '../plateforme/contrat/FormatMontage.ts';
import type { Id } from '../plateforme/contrat/Id.ts';
import type { MontageVu } from '../plateforme/contrat/MontageVu.ts';
import { sortieDuSon } from '../son/contexte.ts';
import type { Taille } from './cadrage.ts';
import { chargerPolicesDe, policesManquantes } from './chargerPolices.ts';
import { images, type Regarde } from './images.ts';
import { peintre } from './peintre.ts';
import { jouerMontage, type SonEnLecture } from './son.ts';
import { dureeDe, dureeMesuree, imageVue, instantDe } from './temps.ts';

export type LecteurMontage = Lecteur & { toile: (element: HTMLCanvasElement | null) => void };

/** Le petit côté de la toile. Les copies de lecture font 540 ; une photo, elle, gagne à être plus fine. */
const COTE = 1080;
function cadreDe({ proportions }: FormatMontage): Taille {
	const [l, h] = proportions.split(':').map(Number);
	return { l: (COTE * l) / Math.min(l, h), h: (COTE * h) / Math.min(l, h) };
}

type Etat = Pick<Lecteur, 'pret' | 'panne' | 'lecture' | 'vitesse' | 'muet'>;
type Entree = { vu: MontageVu; dureeS: number; adresse: (media: string) => string };
type Conduite = Pick<Lecteur, 'instant' | 'lire' | 'pause' | 'aller'> & {
	/** Le montage a changé. En lecture, l'horloge ne bouge pas : l'image et le son prennent la suite. */
	changer: () => void;
	muter: () => void; fermer: () => void;
};

/** Tout ce qu'un montage ouvre s'ouvre ici, et `fermer` le referme. `place` survit à la toile. */
function conduire(toile: HTMLCanvasElement, place: { instant: number; vitesse: number; muet: boolean }, entree: () => Entree, dire: (etat: Partial<Etat>) => void, prevenir: () => void): Conduite {
	let son: SonEnLecture | null = null;
	let passage = 0;
	const rang = (t: number) => imageVue(t, entree().vu.montage.format.images_par_s);
	/** À la fin exacte du montage il n'y a plus d'image : on garde la dernière. */
	const aMontrer = (t: number) => Math.max(0, Math.min(rang(t), rang(entree().dureeS) - 1));
	const instant = () => (son === null ? place.instant : Math.min(entree().dureeS, son.instant()));
	const regarde = (): Regarde => {
		const { vu: { montage, medias }, adresse } = entree();
		return { montage, cadre: cadreDe(montage.format), adresse: (id) => { const lue = medias[id]?.legere ?? medias[id]?.original; return lue ? adresse(lue) : null; } };
	};
	const echec = (cause: unknown) => {
		console.warn('Lecture du montage interrompue', cause);
		taire();
		dire({ panne: true, lecture: false });
		prevenir();
	};
	const main = peintre(toile);
	const vues = images(regarde(), ({ montage, cadre }, couches) => {
		try {
			// Changer sa taille efface la toile : seulement quand il y a de quoi la repeindre.
			if (toile.width !== cadre.l || toile.height !== cadre.h) Object.assign(toile, { width: cadre.l, height: cadre.h });
			main.peindre(montage.format.fond, couches);
			dire({ pret: true });
		} catch (cause) { echec(cause); }
	}, echec);

	function taire(): void {
		place.instant = instant();
		son?.arreter();
		son = null;
		cancelAnimationFrame(passage);
	}
	/** À l'arrêt, l'instant est celui de l'image qu'on voit : couper là, ou avancer d'une image, part du bon endroit. */
	function poser(t: number): void {
		const { vu, dureeS } = entree();
		place.instant = Math.max(0, Math.min(dureeS, instantDe(rang(t), vu.montage.format.images_par_s)));
		dire({ panne: false });
		vues.viser(aMontrer(place.instant));
	}
	function partir(): void {
		const { vu, adresse } = entree();
		son = jouerMontage(sortieDuSon(), vu, { depuis: place.instant, rythme: place.vitesse, muet: place.muet, adresse, echec });
		dire({ lecture: true });
		passage = requestAnimationFrame(suivre);
	}
	function suivre(): void {
		if (instant() >= entree().dureeS) return pause();
		passage = requestAnimationFrame(suivre);
		vues.suivre(aMontrer(instant()));
		prevenir();
	}
	function aller(secondes: number): void {
		const lisait = son !== null;
		taire();
		poser(secondes);
		if (lisait && place.instant < entree().dureeS) partir(); else dire({ lecture: false });
		prevenir();
	}
	const pause = () => { if (son !== null) { taire(); aller(place.instant); } };
	const perdue = (evenement: Event) => { evenement.preventDefault(); echec('La carte graphique ne répond plus'); };
	toile.addEventListener('webglcontextlost', perdue);
	poser(place.instant);
	return {
		instant, aller, pause,
		lire: () => {
			if (son !== null) return;
			// Un son peut finir entre deux images : la fin se juge à l'image, comme la place où la lecture s'arrête.
			poser(rang(place.instant) >= rang(entree().dureeS) ? 0 : place.instant);
			partir();
		},
		changer: () => {
			vues.changer(regarde());
			if (son === null) poser(place.instant); else son.regler(entree().vu);
			prevenir();
		},
		muter: () => son?.muter(place.muet),
		fermer: () => {
			toile.removeEventListener('webglcontextlost', perdue);
			taire();
			vues.fermer();
			main.fermer();
		},
	};
}

const AUCUNE_POLICE: Record<Id, string> = {};

/** `adresse` : celle de la plateforme (`Plateforme.media`). `polices` : les adresses de celles de l'utilisateur, par clé ; le même objet tant
 * qu'elles ne changent pas. */
export function useLecteurMontage(vu: MontageVu, adresse: (media: string) => string, polices = AUCUNE_POLICE): LecteurMontage {
	const [toile, setToile] = useState<HTMLCanvasElement | null>(null);
	const [tour, setTour] = useState(0);
	const [etat, setEtat] = useState<Etat>({ pret: false, panne: false, lecture: false, vitesse: 1, muet: false });
	const dureeS = useMemo(() => dureeDe(vu.montage, dureeMesuree(vu.montage)), [vu]);
	const entree = useRef<Entree>({ vu, dureeS, adresse });
	entree.current = { vu, dureeS, adresse };
	const place = useRef({ instant: 0, vitesse: 1, muet: false });
	const lettres = useRef(polices);
	lettres.current = polices;
	const conduite = useRef<Conduite | null>(null);
	const abonnes = useRef(new Set<() => void>());

	useEffect(() => {
		if (toile === null) return;
		// Appelé à chaque image peinte : rien de neuf, rien à redessiner.
		const dire = (neuf: Partial<Etat>) => setEtat((avant) => (Object.entries(neuf).every(([nom, valeur]) => avant[nom as keyof Etat] === valeur) ? avant : { ...avant, ...neuf }));
		const reprendre = () => setTour((avant) => avant + 1);
		toile.addEventListener('webglcontextrestored', reprendre);
		let parti = false;
		// Un texte peint avant sa police changerait de forme sous les yeux.
		void chargerPolicesDe(entree.current.vu.montage, lettres.current).then(() => {
			if (parti) return;
			try {
				conduite.current = conduire(toile, place.current, () => entree.current, dire, () => { for (const quand of abonnes.current) quand(); });
			} catch (cause) {
				console.warn('Montage impossible à montrer', cause);
				dire({ panne: true });
			}
		});
		return () => {
			parti = true;
			toile.removeEventListener('webglcontextrestored', reprendre);
			conduite.current?.fermer();
			conduite.current = null;
			dire({ pret: false, lecture: false });
		};
	}, [toile, tour]);
	useEffect(() => {
		const changer = () => conduite.current?.changer();
		if (policesManquantes(vu.montage).length === 0) { changer(); return; }
		let depasse = false;
		void chargerPolicesDe(vu.montage, polices).then(() => { if (!depasse) changer(); });
		return () => { depasse = true; };
	}, [vu, polices]);

	const { proportions, images_par_s } = vu.montage.format;
	const instant = useCallback(() => conduite.current?.instant() ?? place.current.instant, []);
	return useMemo((): LecteurMontage => {
		const { l, h } = cadreDe({ proportions } as FormatMontage);
		const lire = () => conduite.current?.lire();
		const pause = () => conduite.current?.pause();
		return {
			...etat, dureeS, format: l / h, imageS: 1 / images_par_s, toile: setToile, poser: () => undefined, element: () => null, instant,
			suivre: (quand) => { abonnes.current.add(quand); return () => abonnes.current.delete(quand); },
			lire, pause, basculer: etat.lecture ? pause : lire,
			aller: (secondes) => { if (conduite.current) conduite.current.aller(secondes); else place.current.instant = secondes; },
			changerVitesse: (vitesse) => {
				place.current.vitesse = vitesse;
				setEtat((avant) => ({ ...avant, vitesse }));
				if (etat.lecture) conduite.current?.aller(instant());
			},
			changerMuet: () => {
				place.current.muet = !etat.muet;
				setEtat((avant) => ({ ...avant, muet: !etat.muet }));
				conduite.current?.muter();
			},
			recharger: () => setTour((avant) => avant + 1),
		};
	}, [etat, dureeS, proportions, images_par_s, instant]);
}
