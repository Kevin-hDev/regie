// Des styles à choisir d'un clic, chacun montré tel que la vidéo l'écrira. Celui qu'on survole, ou qui a le clavier, bouge.
import { useEffect, useRef, useState, type RefObject } from 'react';
import { fr } from '../../../textes/francais.ts';
import { HAUTEUR, LARGEUR, peintreDeVignettes, preparer, type PeintreDeVignettes, type Vignette } from './vignettes.ts';
import './grilleDeStyles.css';

/** `dit` : ce que son bouton annonce. `choisi` : absent quand le clic pose quelque chose au lieu de choisir. */
export type StyleMontre = { cle: string; nom: string; dit: string; vignette: Vignette; choisi?: boolean };
export type Famille = { cle: string; nom?: string; styles: StyleMontre[] };

export function GrilleDeStyles({ familles, fige, quand }: { familles: Famille[]; fige: boolean; quand: (cle: string) => void }) {
	const peintre = useRef<Promise<PeintreDeVignettes> | null>(null);
	useEffect(() => () => {
		peintre.current?.then((un) => un.fermer(), () => undefined);
		peintre.current = null;
	}, []);
	return familles.map(({ cle, nom, styles }) => (
		<section key={cle} className="famille-styles" aria-label={nom && fr(nom)}>
			{nom && <h3>{fr(nom)}</h3>}
			<ul className="grille-styles">
				{styles.map((un) => <li key={un.cle}><UnStyle style={un} fige={fige} peintre={peintre} quand={() => quand(un.cle)} /></li>)}
			</ul>
		</section>
	));
}

type Props = { style: StyleMontre; fige: boolean; peintre: RefObject<Promise<PeintreDeVignettes> | null>; quand: () => void };

function UnStyle({ style: { nom, dit, vignette, choisi }, fige, peintre, quand }: Props) {
	const toile = useRef<HTMLCanvasElement>(null);
	const [anime, animer] = useState(false);
	const [sansImage, manquer] = useState(false);
	const bouge = anime && vignette.bouge && !matchMedia('(prefers-reduced-motion: reduce)').matches;
	useEffect(() => {
		let [parti, image] = [false, 0];
		const montrer = async () => {
			try {
				await preparer(vignette);
				if (parti) return;
				const main = await (peintre.current ??= peintreDeVignettes());
				const depart = performance.now();
				const peindre = () => {
					if (parti) return;
					main.peindre(vignette, bouge ? ((performance.now() - depart) / 1000) % vignette.duree : vignette.repos, toile.current!);
					if (bouge) image = requestAnimationFrame(peindre);
				};
				peindre();
			} catch (cause) {
				// Sans carte graphique, il reste le nom : le style se choisit quand même.
				console.warn('Vignette de style non peinte', cause);
				if (!parti) manquer(true);
			}
		};
		const vue = new IntersectionObserver(([ici]) => { if (ici.isIntersecting) { vue.disconnect(); void montrer(); } });
		vue.observe(toile.current!);
		return () => { parti = true; vue.disconnect(); cancelAnimationFrame(image); };
	}, [vignette, bouge, peintre]);
	return (
		<button type="button" className="style-pret" disabled={fige} aria-pressed={choisi} aria-label={fr(dit)} onClick={quand}
			onPointerEnter={() => animer(true)} onPointerLeave={() => animer(false)} onFocus={({ target }) => animer(target.matches(':focus-visible'))} onBlur={() => animer(false)}>
			<canvas ref={toile} width={LARGEUR} height={HAUTEUR} data-sans-image={sansImage || undefined} aria-hidden />
			<span className="petit coupe" aria-hidden>{fr(nom)}</span>
		</button>
	);
}
