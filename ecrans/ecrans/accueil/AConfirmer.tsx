// Les sorties dont l'heure est passée : Régie ne sait pas si elles sont en ligne, elle le demande.
import { useRef, useState } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Groupe } from '../../composants/Groupe.tsx';
import type { Sortie } from '../../donnees/sorties.ts';
import { deuxPoints } from '../../langue/ponctuation.ts';
import { fr } from '../../textes/francais.ts';
import { DEPLACER, EST_ELLE_EN_LIGNE, OUI, nombreSorties } from '../../textes/sorties.ts';
import { EnLigne } from '../sorties/EnLigne.tsx';
import { LigneSortie } from '../sorties/LigneSortie.tsx';
import { Planifier } from '../sorties/Planifier.tsx';

export function AConfirmer({ sorties, maintenant }: { sorties: Sortie[]; maintenant: number }) {
	const [ouverte, setOuverte] = useState<{ quoi: 'constater' | 'deplacer'; sortie: Sortie } | null>(null);
	const liste = useRef<HTMLUListElement>(null);
	const fermer = () => {
		setOuverte(null);
		// La sortie réglée s'en va avec le bouton qui avait le clavier.
		requestAnimationFrame(() => { if (document.activeElement === document.body) (liste.current?.querySelector('button') ?? document.querySelector('main'))?.focus(); });
	};
	const pour = (geste: string, { video }: Sortie) => fr(deuxPoints(geste, video.titre));
	return (
		<>
			{sorties.length > 0 && (
				<Groupe nom={EST_ELLE_EN_LIGNE} memoire="accueil-a-confirmer" resume={nombreSorties(sorties.length)}>
					<ul ref={liste} className="dernieres a-confirmer" aria-label={EST_ELLE_EN_LIGNE}>
						{sorties.map((sortie) => (
							<li key={sortie.cle}>
								<LigneSortie sortie={sortie} maintenant={maintenant} />
								<div className="boutons">
									<Bouton genre="fort" aria-label={pour(OUI, sortie)} onClick={() => setOuverte({ quoi: 'constater', sortie })}>{OUI}</Bouton>
									<Bouton aria-label={pour(DEPLACER, sortie)} onClick={() => setOuverte({ quoi: 'deplacer', sortie })}>{DEPLACER}</Bouton>
								</div>
							</li>
						))}
					</ul>
				</Groupe>
			)}
			{ouverte?.quoi === 'constater' && <EnLigne video={ouverte.sortie.video} reseaux={ouverte.sortie.reseaux} quandFerme={fermer} />}
			{ouverte?.quoi === 'deplacer' && <Planifier video={ouverte.sortie.video} sortie={ouverte.sortie} quandFerme={fermer} />}
		</>
	);
}
