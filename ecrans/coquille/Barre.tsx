import { useEffect, type KeyboardEvent as Touche, type MouseEvent } from 'react';
import { compter } from '../donnees/comptes.ts';
import { useVideos } from '../donnees/dossierChoisi.ts';
import { useLecture } from '../donnees/useLecture.ts';
import { RUBRIQUES } from '../textes/coquille.ts';
import { ChoixDossier } from './ChoixDossier.tsx';
import { NouvelleVersion } from './NouvelleVersion.tsx';
import { ACCUEIL, FAMILLES, REGLAGES, rubriqueDe, type Rubrique } from './rubriques.ts';
import { aller, lien, lireRoute, remplacer } from './route.ts';
import { TravauxEnCours } from './TravauxEnCours.tsx';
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

export function Barre({ chemin, flottante, quandFerme, quandClic, quandEntrer }: { chemin: string; flottante: boolean; quandFerme: () => void; quandClic: (evenement: MouseEvent) => void; quandEntrer: () => void }) {
	const videos = useVideos().donnees;
	const listes = useLecture({ type: 'demarrage' }).donnees?.atelier?.fiche.listes ?? [];
	const comptes = compter(videos ?? [], listes);
	const rubrique = rubriqueDe(chemin, videos, listes);
	useEffect(() => {
		if (!flottante) return;
		// La liste des dossiers ouverte se ferme d'abord, seule.
		const surTouche = ({ key }: KeyboardEvent) => { if (key === 'Escape' && document.querySelector('[popover="auto"]:popover-open') === null) quandFerme(); };
		addEventListener('keydown', surTouche);
		return () => removeEventListener('keydown', surTouche);
	}, [flottante, quandFerme]);
	return (
		<>
			{flottante && <div className="voile" onClick={quandFerme} />}
			<nav className="barre defile" aria-label={RUBRIQUES} data-flottante={flottante || undefined} onClick={quandClic} onKeyDown={(evenement) => surFleche(evenement, quandEntrer)}>
				<div className="haut" data-tauri-drag-region />
				<Ligne rubrique={ACCUEIL} choisie={rubrique === ACCUEIL.chemin} />
				<ChoixDossier chemin={chemin} />
				{FAMILLES.map(({ nom, rubriques }) => (
					<div key={nom} role="group" aria-label={nom}>
						<p aria-hidden>{nom}</p>
						{rubriques.filter((une) => !une.siBesoin || comptes[une.compte!] > 0 || rubrique === une.chemin).map((une) => <Ligne key={une.chemin} rubrique={une} choisie={rubrique === une.chemin} compte={une.compte && comptes[une.compte]} />)}
					</div>
				))}
				<div className="bas"><TravauxEnCours /><NouvelleVersion /><Ligne rubrique={REGLAGES} choisie={rubrique === REGLAGES.chemin} /></div>
			</nav>
		</>
	);
}
