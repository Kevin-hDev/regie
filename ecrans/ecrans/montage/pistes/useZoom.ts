// Le zoom des pistes : son échelle, ce qu'on en voit, et tout ce qui la change. En « Voir tout », l'échelle suit la durée du
// montage ; autrement, rien ne bouge tout seul.
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import type { Lecteur } from '../../../lecteur/useLecteur.ts';
import { deCran, facteurDeMolette, palierDe, porteeDe, suivreLaDuree, toutVoir, versCran, versPx, vueDe, zoomer, PX_PAR_IMAGE_MAX, type Echelle } from './echelle.ts';

/** Tant que la page ne s'est pas mesurée. */
const PREMIERE_PX = 1000;
const CRAN = 1.5;
/** Deux échelles à si peu de chose près sont la même. */
const PRES = 1.0001;
/** Le pincement de Safari, que les autres disent par la molette. */
type Pincement = UIEvent & { scale: number; clientX: number };

type Entree = {
	lecteur: Pick<Lecteur, 'instant' | 'dureeS'>; ips: number;
	/** Un geste est en cours : rien ne se resserre sous la souris. */ tenu: boolean;
	/** null : tout le montage. */ depart: Echelle | null; noter: (place: Echelle | null) => void;
};

export function useZoom({ lecteur, ips, tenu, depart, noter }: Entree) {
	const cadre = useRef<HTMLDivElement>(null);
	const [mesuree, setMesuree] = useState(0);
	const [palier, setPalier] = useState(0);
	const [etat, setEtat] = useState({ tout: depart === null, pxParS: depart?.pxParS ?? 0, largeurPx: 0, porteeS: 0 });
	const largeurPx = mesuree || PREMIERE_PX;
	const bornes = { dureeS: lecteur.dureeS, largeurPx, ips };

	let { pxParS } = etat;
	if (etat.tout && !tenu) pxParS = etat.largeurPx === largeurPx && pxParS > 0 ? suivreLaDuree(pxParS, bornes) : toutVoir(bornes);
	const porteeS = Math.max(tenu ? etat.porteeS : 0, porteeDe(pxParS, bornes));
	const largeurVue = tenu ? etat.largeurPx : largeurPx;
	if (pxParS !== etat.pxParS || largeurVue !== etat.largeurPx || porteeS !== etat.porteeS) setEtat({ ...etat, pxParS, largeurPx: largeurVue, porteeS });

	/** Demandée, pas encore à l'écran : plusieurs crans de molette arrivent entre deux images. */
	const attendue = useRef<Echelle | null>(depart);
	const gauche = () => (cadre.current?.scrollLeft ?? 0) / pxParS;
	const auTrait = () => { const x = versPx({ pxParS, gaucheS: gauche() }, lecteur.instant()); return x >= 0 && x <= largeurPx ? x : largeurPx / 2; };
	const changer = (facteur: number, autourPx = auTrait()) => {
		const avant = attendue.current ?? { pxParS, gaucheS: gauche() };
		const min = toutVoir(bornes);
		// Un montage raccourci tient dans moins que la largeur : réduire l'agrandirait.
		if (facteur < 1 && avant.pxParS <= min * PRES) return;
		const apres = zoomer(avant, facteur, Math.max(0, Math.min(largeurPx, autourPx)), bornes);
		if (apres.pxParS === avant.pxParS) return;
		attendue.current = apres;
		setEtat((ici) => ({ ...ici, tout: apres.pxParS <= min * PRES, pxParS: apres.pxParS }));
	};
	const voirTout = () => { attendue.current = { pxParS: toutVoir(bornes), gaucheS: 0 }; setEtat((ici) => ({ ...ici, tout: true, pxParS: 0 })); };

	const surDefile = () => {
		const vue = cadre.current;
		if (vue === null) return;
		setPalier(palierDe(vue.scrollLeft, largeurPx));
		noter(etat.tout ? null : { pxParS, gaucheS: gauche() });
	};
	useLayoutEffect(() => {
		if (mesuree === 0 || cadre.current === null) return;
		if (attendue.current !== null) cadre.current.scrollLeft = attendue.current.gaucheS * pxParS;
		attendue.current = null;
		surDefile();
	}, [pxParS, mesuree, etat.tout]);

	const ici = useRef({ changer, surDefile });
	ici.current = { changer, surDefile };
	useLayoutEffect(() => {
		const vue = cadre.current;
		if (vue === null) return;
		const noms = () => vue.querySelector<HTMLElement>('.piste-nom')?.offsetWidth ?? 0;
		const mesurer = () => setMesuree(Math.max(1, vue.clientWidth - Number.parseFloat(getComputedStyle(vue).paddingInlineEnd) - noms()));
		mesurer();
		const regard = new ResizeObserver(mesurer);
		regard.observe(vue);
		return () => regard.disconnect();
	}, []);
	useEffect(() => {
		const vue = cadre.current;
		if (vue === null) return;
		let avant = 1;
		const autour = (clientX: number) => clientX - (vue.querySelector('.piste-nom')?.getBoundingClientRect().right ?? 0);
		const surMolette = (evenement: WheelEvent) => {
			if (!evenement.ctrlKey && !evenement.metaKey) return;
			evenement.preventDefault();
			ici.current.changer(facteurDeMolette(evenement), autour(evenement.clientX));
		};
		const surPince = (evenement: Event) => {
			const { type, scale, clientX } = evenement as Pincement;
			evenement.preventDefault();
			if (type === 'gesturechange' && scale > 0) ici.current.changer(scale / avant, autour(clientX));
			avant = type === 'gesturechange' ? scale || avant : 1;
		};
		const defiler = () => ici.current.surDefile();
		// Sans `passive: false`, la page entière s'agrandirait.
		vue.addEventListener('wheel', surMolette, { passive: false });
		vue.addEventListener('scroll', defiler, { passive: true });
		for (const type of ['gesturestart', 'gesturechange', 'gestureend']) vue.addEventListener(type, surPince);
		return () => {
			vue.removeEventListener('wheel', surMolette);
			vue.removeEventListener('scroll', defiler);
			for (const type of ['gesturestart', 'gesturechange', 'gestureend']) vue.removeEventListener(type, surPince);
		};
	}, []);

	/** Cet instant, ou le trait, vient de sauter hors de ce qu'on voit : les pistes le rejoignent. */
	const montrer = (t = lecteur.instant()) => {
		const vue = cadre.current;
		if (vue === null) return;
		const x = versPx({ pxParS, gaucheS: gauche() }, t);
		if (x < 0 || x > largeurPx) vue.scrollLeft += x - largeurPx / 2;
	};
	const vue = useMemo(() => vueDe(palier, pxParS, largeurPx, porteeS), [palier, pxParS, largeurPx, porteeS]);
	return {
		cadre, pxParS, porteeS, largeurPx, vue, zoom: Math.max(1, Math.round(((porteeS * pxParS) / largeurPx) * 1e6) / 1e6),
		cran: versCran(pxParS, bornes), poserCran: (cran: number) => changer(deCran(cran, bornes) / pxParS),
		agrandir: () => changer(CRAN), reduire: () => changer(1 / CRAN), voirTout, montrer,
		auPlusPres: pxParS * PRES >= PX_PAR_IMAGE_MAX * ips, auPlusLoin: pxParS <= toutVoir(bornes) * PRES,
	};
}
export type Zoom = ReturnType<typeof useZoom>;
