// Choisir plusieurs éléments à la souris : un clic avec Maj ou la commande, un cadre tiré dans le vide. Et tirer ensemble tout ce
// qui est choisi. Un seul élément se tire par sa piste.
import { useMemo, useRef, useState, type MouseEvent, type PointerEvent } from 'react';
import { useAvis } from '../../../composants/Avis.tsx';
import { instantSous } from '../../../lecteur/Pistes.tsx';
import type { Lecteur } from '../../../lecteur/useLecteur.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import { commandeTenue } from '../../../plateforme/surMac.ts';
import { impossible } from '../../../textes/musique.ts';
import { DEPLACER, RAISONS } from '../../../textes/pistesMontage.ts';
import { SEUIL_COLLE_PX } from '../../video/pistes/PistesMusique.tsx';
import { useGlisser } from '../../video/pistes/useGlisser.ts';
import type { EtatMontage } from '../useMontage.ts';
import { dansLeCadre, parRangee } from './cerner.ts';
import { cibleDe, type Cible } from './gestes.ts';
import { tirerGroupe, type TirageGroupe } from './glisserGroupe.ts';
import { nommerPistes } from './groupe.ts';
import type { Zoom } from './useZoom.ts';

/** `x` et `y` : d'où part le cadre, sur les pistes entières. `avant` : le choix qu'Échap rend. `garde` : ce qui reste choisi quoi qu'il touche. */
type Objet = { quoi: 'cerner'; x: number; y: number; avant: Id[]; garde: Id[] } | { quoi: 'groupe'; id: Id; idPiste: TirageGroupe['idPiste'] };
const entre = (valeur: number, max: number) => Math.max(0, Math.min(max, valeur));
const ajoute = (evenement: MouseEvent) => evenement.shiftKey || commandeTenue(evenement);

type Entree = { montage: EtatMontage; lecteur: Lecteur; zoom: Zoom; poses: Cible[]; /** Tout ce qui est choisi, quand il y en a plusieurs. */ groupe: ReadonlySet<Id> };
export function useSelection({ montage, lecteur, zoom: { cadre: vue, pxParS, porteeS }, poses, groupe }: Entree) {
	const { base, aimant, choisis, choisir } = montage;
	const dire = useAvis();
	const zone = useRef<HTMLDivElement>(null);
	const cerne = useRef<HTMLSpanElement>(null);
	const lignes = useMemo(() => parRangee(poses), [poses]);
	/** Ce que le geste donnera en lâchant. */
	const dernier = useRef<Id[] | TirageGroupe | null>(null);
	const enCours = useRef<Objet | null>(null);
	/** L'appui était dans le vide. */
	const vide = useRef(false);
	/** Le clic qui suit un geste ne choisit rien. */
	const aBouge = useRef(false);
	const [ecartS, setEcartS] = useState<number | null>(null);

	const cerner = ({ x, y, garde }: Extract<Objet, { quoi: 'cerner' }>, dx: number, yIci: number) => {
		const large = cerne.current!.parentElement!;
		const { top, left, width, height } = large.getBoundingClientRect();
		// Sorti des pistes, il les agrandirait.
		const [versX, versY] = [entre(x + dx, width), entre(yIci - top, height)];
		const [gauche, haut, droite, bas] = [Math.min(x, versX), Math.min(y, versY), Math.max(x, versX), Math.max(y, versY)];
		Object.assign(cerne.current!.style, { display: 'block', left: `${gauche}px`, top: `${haut}px`, width: `${droite - gauche}px`, height: `${bas - haut}px` });
		let auRail = 0;
		const rangs = [...large.querySelectorAll<HTMLElement>('[data-rangee]')].map((rangee) => {
			const rail = rangee.querySelector('.rail')!.getBoundingClientRect();
			auRail = rail.left - left;
			return { haut: rail.top - top, bas: rail.bottom - top, poses: lignes.get(rangee.dataset.rangee!) ?? [] };
		});
		const touches = dansLeCadre(rangs, { haut, bas, deS: (gauche - auRail) / pxParS, aS: (droite - auRail) / pxParS });
		dernier.current = [...garde, ...touches.filter((id) => !garde.includes(id))];
		choisir(dernier.current);
	};
	const { tire, prendre, ecouteurs } = useGlisser<Objet>(zone, {
		enHauteur: ({ quoi }) => quoi === 'cerner',
		bouger: (objet, dx, y) => {
			[aBouge.current, enCours.current] = [true, objet];
			if (objet.quoi === 'cerner') { cerner(objet, dx, y); return true; }
			// Retiré ailleurs, il n'y a plus rien à tirer.
			if (cibleDe(base.montage, objet.id) === null) return false;
			dernier.current = { id: objet.id, idPiste: objet.idPiste, ecartS: dx / pxParS, lectureS: lecteur.instant(), seuilS: aimant ? SEUIL_COLLE_PX / pxParS : 0 };
			const changements = tirerGroupe(base.montage, aimant, groupe, dernier.current);
			// Refusé en chemin, le dernier état permis reste sous la main ; le refus se dit en lâchant.
			if (typeof changements !== 'string') montage.essayer(changements);
			setEcartS(dx / pxParS);
			return true;
		},
		oublier: () => {
			if (enCours.current?.quoi === 'cerner') choisir(enCours.current.avant);
			if (enCours.current?.quoi === 'groupe') montage.abandonner();
			enCours.current = null;
			if (cerne.current !== null) cerne.current.style.display = 'none';
			setEcartS(null);
		},
		lacher: () => {
			const voulu = dernier.current;
			if (voulu === null) return;
			if (Array.isArray(voulu)) return choisir(voulu);
			// Refait sur le montage du moment : ce qui a changé ailleurs pendant le geste reste.
			const changements = tirerGroupe(montage.actuel().montage, aimant, groupe, voulu);
			if (typeof changements === 'string') dire(impossible(DEPLACER, RAISONS[changements]), { erreur: true });
			else montage.faire('deplacer', changements);
		},
	}, vue);

	/** L'élément sous la souris, même trop étroit pour porter un bouton ; null dans le vide ; undefined là où rien ne se choisit. */
	const sous = ({ target, clientX }: MouseEvent): Id | null | undefined => {
		const ici = target as Element;
		if (ici.closest('.pistes-large') === null || ici.closest('.piste.haut, .piste-nom, .retrouver') !== null) return undefined;
		const bouton = ici.closest('.morceau')?.querySelector<HTMLElement>('[data-partie]');
		if (bouton != null) return bouton.dataset.partie;
		const rangee = ici.closest<HTMLElement>('[data-rangee]');
		if (rangee === null) return null;
		const t = instantSous({ clientX, currentTarget: rangee.querySelector('.rail')! }, porteeS);
		return lignes.get(rangee.dataset.rangee!)?.findLast(({ debutS, finS }) => t >= debutS && t < finS)?.id ?? null;
	};
	const surAppui = (evenement: PointerEvent) => {
		const id = sous(evenement);
		[aBouge.current, vide.current, dernier.current] = [false, false, null];
		if (evenement.button !== 0 || id === undefined) return;
		if (id === null) {
			// Au doigt, le vide fait défiler les pistes.
			if (evenement.pointerType === 'touch') return;
			const { left, top } = cerne.current!.parentElement!.getBoundingClientRect();
			vide.current = true;
			prendre(evenement, { quoi: 'cerner', x: evenement.clientX - left, y: evenement.clientY - top, avant: [...choisis], garde: ajoute(evenement) ? [...choisis] : [] });
		} else if (!ajoute(evenement)) {
			if (!groupe.has(id) || base.lecture_seule) return;
			prendre(evenement, { quoi: 'groupe', id, idPiste: nommerPistes() });
		}
		evenement.stopPropagation();
	};
	const surClic = (evenement: MouseEvent) => {
		const id = sous(evenement);
		// `detail` vaut 0 quand le clic vient du clavier.
		if (aBouge.current && evenement.detail > 0) return evenement.stopPropagation();
		if (id === undefined) return;
		if (ajoute(evenement)) {
			evenement.stopPropagation();
			if (id !== null) montage.basculer(id);
		} else if (vide.current) {
			const balayage = (evenement.target as Element).closest('.balayage');
			if (balayage === null) choisir(null);
			else lecteur.aller(instantSous({ clientX: evenement.clientX, currentTarget: balayage }, porteeS));
		}
	};
	return {
		zone, cerne, sous, /** Un geste est en cours. */ occupe: tire !== null,
		/** De combien la main a tiré le groupe ; null quand on ne le tient pas. */ ecartS: tire?.quoi === 'groupe' ? ecartS : null,
		ecouteurs: { ...ecouteurs, onPointerDownCapture: surAppui, onClickCapture: surClic },
	};
}
