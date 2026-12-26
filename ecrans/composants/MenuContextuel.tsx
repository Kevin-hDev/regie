// Le menu d'un clic droit, là où est la souris. Il s'ouvre en apparaissant ; `fermer` le retire de la page.
import { useEffect, useRef, type MouseEvent } from 'react';
import { CoucheMenu, type Section } from './CoucheMenu.tsx';

export type Point = { x: number; y: number; /** Le bouton de la souris est encore enfoncé. */ appuye: boolean };
export const pointDe = ({ clientX, clientY, buttons }: MouseEvent): Point => ({ x: clientX, y: clientY, appuye: buttons !== 0 });

export function MenuContextuel({ nom, point, sections, fermer }: { nom: string; point: Point; sections: Section[]; fermer: () => void }) {
	const couche = useRef<HTMLDivElement>(null);
	useEffect(() => {
		const ouvrir = () => couche.current?.showPopover();
		if (!point.appuye) return ouvrir();
		// Sur Mac, le clic droit s'annonce avant que le bouton remonte : ouvert tout de suite, le navigateur prendrait ce relâchement pour un clic à côté, et refermerait le menu.
		const attente = new AbortController();
		const relache = () => { attente.abort(); setTimeout(ouvrir); };
		addEventListener('pointerup', relache, { signal: attente.signal });
		addEventListener('pointercancel', relache, { signal: attente.signal });
		return () => attente.abort();
	}, [point]);
	return <CoucheMenu couche={couche} nom={nom} sections={sections} ancre={() => ({ getBoundingClientRect: () => new DOMRect(point.x, point.y) })} quandBascule={(ouvert) => { if (!ouvert) fermer(); }} />;
}
