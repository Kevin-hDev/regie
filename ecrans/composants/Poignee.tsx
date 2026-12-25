// La séparation réglable, pour toute l'appli : elle pose une variable du thème sur son conteneur et la garde sur l'appareil.
import { useLayoutEffect, useRef, useState, type KeyboardEvent, type PointerEvent, type WheelEvent } from 'react';
import { zoomPose } from '../coquille/zoom.ts';
import { lirePreference, noterPreference } from '../donnees/preferences.ts';
import { fr } from '../textes/francais.ts';
import './poignee.css';

const PAS = 10;
const GRAND_PAS = 50;

type Props = {
	nom: string; /** Le nom sous lequel la taille est gardée. */ garde: string; variable: `--${string}`; /** La zone réglée, fille du même conteneur. */ zone: string;
	/** De quel côté tirer pour l'agrandir. */ vers: 'droite' | 'gauche' | 'haut';
	/** En pixels à 100 % de zoom, comme la taille gardée. */ min: number; max: number;
};

export function Poignee({ nom, garde, variable, zone, vers, min, max }: Props) {
	const poignee = useRef<HTMLDivElement>(null);
	const tire = useRef<{ pointeur: number; depuis: number; taille: number; avant: string; bouge: boolean; clavier: Element | null } | null>(null);
	const [taille, setTaille] = useState(0);
	const [enCours, setEnCours] = useState(false);
	const cle = `taille ${garde}`;
	const haut = vers === 'haut';
	/* Un parent marqué `data-passe` n'a pas de boîte : le conteneur est au-dessus. */
	const conteneur = () => poignee.current!.parentElement!.closest<HTMLElement>(':not([data-passe])')!;
	const reglee = () => conteneur().querySelector<HTMLElement>(`:scope > ${zone}`)!;
	const mesurer = () => Math.round(reglee().getBoundingClientRect()[haut ? 'height' : 'width'] / zoomPose());
	const borner = (voulue: number) => Math.max(min, Math.min(max, Math.round(voulue)));

	// Une variable vide revient à la valeur du thème. L'attribut dit à la feuille de style qu'une taille est choisie.
	const ecrire = (valeur: string) => {
		conteneur().style.setProperty(variable, valeur);
		conteneur().toggleAttribute(`data-regle-${variable.slice(2)}`, valeur !== '');
	};
	const poser = (voulue: number) => ecrire(`calc(${borner(voulue)}px * var(--zoom))`);
	// La fenêtre peut tenir moins que demandé : on garde ce qui se voit.
	const noter = () => noterPreference(cle, borner(mesurer()));
	const revenir = () => { ecrire(''); noterPreference(cle, null); };

	useLayoutEffect(() => {
		const lue = lirePreference(cle);
		if (typeof lue === 'number' && Number.isFinite(lue)) poser(lue);
		const veille = new ResizeObserver(() => setTaille(mesurer()));
		veille.observe(reglee(), { box: 'border-box' });
		return () => { veille.disconnect(); ecrire(''); };
	}, [cle]);

	/** Le tirage a pris le clavier, pour Échap : il le rend, sinon les flèches régleraient la séparation au lieu de piloter l'écran. */
	const finir = () => {
		const clavier = tire.current!.clavier;
		tire.current = null;
		setEnCours(false);
		poignee.current!.blur();
		if (clavier instanceof HTMLElement) clavier.focus({ preventScroll: true });
	};
	const lacher = () => {
		if (tire.current === null) return;
		if (tire.current.bouge) noter();
		finir();
	};
	const prendre = (evenement: PointerEvent<HTMLDivElement>) => {
		if (evenement.button !== 0) return;
		evenement.preventDefault();
		const clavier = document.activeElement;
		evenement.currentTarget.focus({ preventScroll: true });
		evenement.currentTarget.setPointerCapture(evenement.pointerId);
		tire.current = { pointeur: evenement.pointerId, depuis: haut ? evenement.clientY : evenement.clientX, taille: mesurer(), avant: conteneur().style.getPropertyValue(variable), bouge: false, clavier };
		setEnCours(true);
	};
	const bouger = (evenement: PointerEvent) => {
		const geste = tire.current;
		if (geste === null || evenement.pointerId !== geste.pointeur) return;
		const ecart = ((haut ? evenement.clientY : evenement.clientX) - geste.depuis) * (vers === 'droite' ? 1 : -1);
		if (ecart === 0 && !geste.bouge) return;
		geste.bouge = true;
		poser(geste.taille + ecart / zoomPose());
	};
	/** La séparation est posée sur une zone qui défile : la molette va à cette zone. */
	const surMolette = ({ clientX, clientY, deltaX, deltaY }: WheelEvent) => document.elementsFromPoint(clientX, clientY)
		.find((zone) => zone.scrollHeight > zone.clientHeight && ['auto', 'scroll'].includes(getComputedStyle(zone).overflowY))?.scrollBy(deltaX, deltaY);
	const surTouche = (evenement: KeyboardEvent) => {
		if (evenement.metaKey || evenement.ctrlKey || evenement.altKey) return;
		const pas = evenement.shiftKey ? GRAND_PAS : PAS;
		const [plus, moins] = { droite: ['ArrowRight', 'ArrowLeft'], gauche: ['ArrowLeft', 'ArrowRight'], haut: ['ArrowUp', 'ArrowDown'] }[vers];
		const faire = {
			[plus]: () => { poser(mesurer() + pas); noter(); },
			[moins]: () => { poser(mesurer() - pas); noter(); },
			Home: () => { poser(min); noter(); },
			End: () => { poser(max); noter(); },
			Enter: revenir,
			...(tire.current && { Escape: () => { ecrire(tire.current!.avant); finir(); } }),
		}[evenement.key];
		if (faire === undefined) return;
		// Sinon le lecteur avancerait aussi d'une image.
		evenement.preventDefault();
		evenement.stopPropagation();
		faire();
	};

	return (
		<div ref={poignee} className="poignee" data-vers={vers} data-tire={enCours || undefined} role="separator" tabIndex={0} aria-label={fr(nom)} aria-orientation={haut ? 'horizontal' : 'vertical'} aria-valuenow={borner(taille)} aria-valuemin={min} aria-valuemax={max}
			onPointerDown={prendre} onPointerMove={bouger} onPointerUp={lacher} onLostPointerCapture={lacher} onDoubleClick={revenir} onWheel={surMolette} onKeyDown={surTouche} />
	);
}
