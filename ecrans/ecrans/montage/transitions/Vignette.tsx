// Une transition du volet : son image au milieu de la course, qui s'anime au survol et au clavier.
import { useEffect, useRef, useState } from 'react';
import { COTE_VIGNETTE, peindreVignette } from '../../../montage/vignettes.ts';
import type { SorteTransition } from '../../../plateforme/contrat/SorteTransition.ts';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/transitions.ts';

// Un peu avant le milieu : au milieu pile, un fondu au noir ou une carte sur la tranche ne montrent rien.
const AU_REPOS = 0.4;
const COURSE_MS = 900;
const PAUSE_MS = 400;

export function Vignette({ sorte, fige, poser }: { sorte: SorteTransition; fige: boolean; poser: (sorte: SorteTransition) => void }) {
	const toile = useRef<HTMLCanvasElement>(null);
	const [anime, setAnime] = useState(false);
	useEffect(() => {
		const dans = toile.current!;
		if (!anime || matchMedia('(prefers-reduced-motion: reduce)').matches) {
			// Chacune à son tour : peindre les cinquante d'un coup figerait l'ouverture du volet.
			const attente = setTimeout(() => peindreVignette(sorte, AU_REPOS, dans));
			return () => clearTimeout(attente);
		}
		const depart = performance.now();
		let image = requestAnimationFrame(function peindre(t) {
			peindreVignette(sorte, Math.max(0, Math.min(1, ((t - depart) % (COURSE_MS + PAUSE_MS)) / COURSE_MS)), dans);
			image = requestAnimationFrame(peindre);
		});
		return () => cancelAnimationFrame(image);
	}, [sorte, anime]);
	return (
		<button type="button" className="passage" data-sorte={sorte} disabled={fige} onClick={() => poser(sorte)}
			onPointerEnter={() => setAnime(true)} onPointerLeave={() => setAnime(false)} onFocus={() => setAnime(true)} onBlur={() => setAnime(false)}>
			<canvas ref={toile} width={COTE_VIGNETTE} height={COTE_VIGNETTE} aria-hidden />
			<span>{fr(T.NOMS_TRANSITIONS[sorte])}</span>
		</button>
	);
}
