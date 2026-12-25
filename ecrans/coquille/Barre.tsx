import { useEffect, type KeyboardEvent as Touche, type MouseEvent } from 'react';
import { EtatSynchro } from '../synchro/EtatSynchro.tsx';
import { ACCUEIL, FAMILLES, REGLAGES, type Rubrique } from './rubriques.ts';
import { aller, lien, lireRoute, remplacer } from './route.ts';
import { useComptes } from './useComptes.ts';
import './barre.css';

function Ligne({ rubrique: { chemin, nom, icone: Icone }, choisie, compte = 0 }: { rubrique: Rubrique; choisie: boolean; compte?: number }) {
	return <a href={lien(chemin)} aria-current={choisie ? 'page' : undefined}><Icone className="icone" aria-hidden /><span className="coupe">{nom}</span>{compte > 0 && <em>{compte}</em>}</a>;
}

/** Le dernier écran ouvert aux flèches : tant qu'on y est, la suivante le remplace, et le retour arrière saute toute la suite. */
let passage: string | null = null;

/** ↑ et ↓ changent de rubrique tout de suite, Début et Fin vont aux bouts, → entre dans l'écran. */
function surFleche(evenement: Touche<HTMLElement>, quandEntrer: () => void): void {
	const liens = [...evenement.currentTarget.querySelectorAll('a')];
	const rang = liens.indexOf(evenement.target as HTMLAnchorElement);
	if (rang < 0 || evenement.metaKey || evenement.ctrlKey || evenement.altKey || evenement.shiftKey) return;
	if (evenement.key === 'ArrowRight') {
		evenement.preventDefault();
		// La rubrique ouverte ne se rouvre pas : sa recherche et ses filtres restent.
		return liens[rang].hasAttribute('aria-current') ? quandEntrer() : liens[rang].click();
	}
	const vise = { ArrowUp: rang - 1, ArrowDown: rang + 1, Home: 0, End: liens.length - 1 }[evenement.key];
	if (vise === undefined) return;
	evenement.preventDefault();
	const suivant = liens[Math.max(0, Math.min(liens.length - 1, vise))];
	suivant.focus();
	const vers = suivant.getAttribute('href')!;
	(lireRoute(location.hash).chemin === passage ? remplacer : aller)(vers);
	passage = lireRoute(vers).chemin;
}

export function Barre({ rubrique, flottante, quandFerme, quandClic, quandEntrer }: { rubrique: string; flottante: boolean; quandFerme: () => void; quandClic: (evenement: MouseEvent) => void; quandEntrer: () => void }) {
	const comptes = useComptes();
	useEffect(() => {
		if (!flottante) return;
		const surTouche = ({ key }: KeyboardEvent) => { if (key === 'Escape') quandFerme(); };
		addEventListener('keydown', surTouche);
		return () => removeEventListener('keydown', surTouche);
	}, [flottante, quandFerme]);
	return (
		<>
			{flottante && <div className="voile" onClick={quandFerme} />}
			<nav className="barre defile" aria-label="Rubriques" data-flottante={flottante || undefined} onClick={quandClic} onKeyDown={(evenement) => surFleche(evenement, quandEntrer)}>
				<div className="haut" data-tauri-drag-region />
				<Ligne rubrique={ACCUEIL} choisie={rubrique === ACCUEIL.chemin} />
				{FAMILLES.map(({ nom, rubriques }) => (
					<div key={nom} role="group" aria-label={nom}>
						<p aria-hidden>{nom}</p>
						{rubriques.map((une) => <Ligne key={une.chemin} rubrique={une} choisie={rubrique === une.chemin} compte={comptes[une.chemin]} />)}
					</div>
				))}
				<div className="bas"><EtatSynchro /><Ligne rubrique={REGLAGES} choisie={rubrique === REGLAGES.chemin} /></div>
			</nav>
		</>
	);
}
