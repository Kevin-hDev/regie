// Changer un onglet de place : à la souris il suit le pointeur et les autres s'écartent ; au clavier il saute d'un rang.
import { useEffect, useState, type CSSProperties, type PointerEvent, type RefObject } from 'react';
import { flushSync } from 'react-dom';
import { useTirer } from '../composants/useTirer.ts';
import { choisirOnglet, rangerOnglet, type Onglet } from './onglets.ts';

/** Si près d'un bout, une rangée trop pleine défile d'elle-même. */
const BORD = 40;
const PAS_DEFILE = 10;
const RYTHME_MS = 16;
const GLISSE_MS = 150;

/** L'onglet pris, sa place et celle de la rangée à cet instant ; `pas` : la largeur d'un onglet, la même pour tous. */
type Prise = { li: HTMLElement; id: string; rang: number; dernier: number; x: number; defile: number; pas: number };

const ecart = ({ rang, dernier, pas, ...depart }: Prise, x: number, defile: number) => Math.min((dernier - rang) * pas, Math.max(-rang * pas, x - depart.x + defile - depart.defile));
const rangVise = (prise: Prise, x: number, defile: number) => prise.rang + Math.round(ecart(prise, x, defile) / prise.pas);

/** À la souris, l'onglet rejoint sa place depuis l'endroit où on l'a lâché. Au clavier il y est aussitôt : répétée, la touche le mesurerait en chemin. */
export function changerDeRang(li: HTMLElement, id: string, rang: number): void {
	const avant = li.getBoundingClientRect().left;
	const clavier = li.contains(document.activeElement) ? (document.activeElement as HTMLElement) : null;
	const auClavier = clavier?.matches(':focus-visible');
	// Changé de place avec le clavier, il fait sauter ses voisins d'une largeur, et l'infobulle reste à l'ancienne.
	clavier?.blur();
	flushSync(() => rangerOnglet(id, rang));
	clavier?.focus();
	li.scrollIntoView({ block: 'nearest', inline: 'nearest' });
	if (auClavier || matchMedia('(prefers-reduced-motion: reduce)').matches) return;
	const reste = avant - li.getBoundingClientRect().left;
	if (reste !== 0) li.animate([{ transform: `translateX(${reste}px)` }, { transform: 'none' }], { duration: GLISSE_MS, easing: 'ease-out' });
}

export function useDeplacerOnglet(liste: RefObject<HTMLUListElement | null>, onglets: readonly Onglet[]) {
	const [defile, setDefile] = useState(0);
	const { tirage, prendre } = useTirer<Prise>(
		({ li, id }, rang) => changerDeRang(li, id, Number(rang)),
		(x, _, prise) => String(rangVise(prise, x, liste.current!.scrollLeft)),
	);
	const tire = tirage?.objet.id;
	// Pas dès l'appui : un simple clic choisit au relâcher, comme partout.
	useEffect(() => { if (tire !== undefined) choisirOnglet(tire); }, [tire]);
	useEffect(() => {
		if (tire === undefined) return;
		const rangee = liste.current!;
		const suivre = () => setDefile(rangee.scrollLeft);
		suivre();
		rangee.addEventListener('scroll', suivre);
		return () => rangee.removeEventListener('scroll', suivre);
	}, [tire]);
	useEffect(() => {
		if (tirage === null) return;
		const rangee = liste.current!;
		const { left, right } = rangee.getBoundingClientRect();
		const sens = Number(tirage.x > right - BORD) - Number(tirage.x < left + BORD);
		if (sens === 0) return;
		const horloge = setInterval(() => { rangee.scrollLeft += sens * PAS_DEFILE; }, RYTHME_MS);
		return () => clearInterval(horloge);
	}, [tirage]);

	const prendreOnglet = (evenement: PointerEvent, id: string) => {
		const li = evenement.currentTarget.closest('li')!;
		const rang = onglets.findIndex((onglet) => onglet.id === id);
		prendre(evenement, { li, id, rang, dernier: onglets.length - 1, x: evenement.clientX, defile: liste.current!.scrollLeft, pas: li.getBoundingClientRect().width });
	};
	const styleDe = (rang: number): CSSProperties | undefined => {
		// Fermé pendant qu'on le tire : son rang est à un autre.
		if (tirage === null || onglets[tirage.objet.rang]?.id !== tirage.objet.id) return undefined;
		const { objet, x } = tirage;
		if (rang === objet.rang) return { transform: `translateX(${ecart(objet, x, defile)}px)`, transition: 'none' };
		const vise = rangVise(objet, x, defile);
		const sens = Number(rang < objet.rang && rang >= vise) - Number(rang > objet.rang && rang <= vise);
		return sens === 0 ? undefined : { transform: `translateX(${sens * objet.pas}px)` };
	};
	return { enCours: tirage !== null, prendreOnglet, styleDe };
}
