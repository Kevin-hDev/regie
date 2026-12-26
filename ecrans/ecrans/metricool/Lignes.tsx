// Des publications à examiner une par une : la bonne vidéo si Régie en propose une, une autre, ou de côté.
import { EyeOff } from 'lucide-react';
import { useState } from 'react';
import { Bouton, BoutonIcone } from '../../composants/Bouton.tsx';
import { useLecture } from '../../donnees/useLecture.ts';
import type { PublicationVue } from '../../plateforme/contrat/PublicationVue.ts';
import * as T from '../../textes/metricool.ts';
import { garder, Publication } from './Publication.tsx';
import type { LectureMetricool } from './useMetricool.ts';

/** Un an de publications arrive d'un coup à la première lecture. */
const MONTREES = 20;

export type PropsLignes = { publications: PublicationVue[]; metricool: LectureMetricool; choisir: (une: PublicationVue, apres: () => void) => void };

export function Lignes({ publications, metricool: { relier, enGeste }, choisir }: PropsLignes) {
	const videos = useLecture({ type: 'videos' }).donnees;
	const [montrees, setMontrees] = useState(MONTREES);
	const suite = Math.min(MONTREES, publications.length - montrees);
	return (
		<>
			<ul className="publications">
				{publications.slice(0, montrees).map((une) => {
					const titre = videos?.find(({ id }) => id === une.video)?.titre;
					return (
						<Publication key={une.publication} publication={une} precision={titre && T.peutEtre(titre)}>
							{titre !== undefined && <Bouton aria-disabled={enGeste || undefined} onClick={({ currentTarget }) => relier({ [une.publication]: une.video }, T.reliees(1), garder(currentTarget))}>{T.OUI}</Bouton>}
							<Bouton onClick={({ currentTarget }) => choisir(une, garder(currentTarget))}>{titre === undefined ? T.CHOISIR : T.UNE_AUTRE}</Bouton>
							<BoutonIcone icone={EyeOff} nom={T.DE_COTE} aria-disabled={enGeste || undefined} onClick={({ currentTarget }) => relier({ [une.publication]: null }, T.misesDeCote(1), garder(currentTarget))} />
						</Publication>
					);
				})}
			</ul>
			{suite > 0 && <Bouton genre="lien" onClick={() => setMontrees(montrees + MONTREES)}>{T.suivantes(suite)}</Bouton>}
		</>
	);
}
