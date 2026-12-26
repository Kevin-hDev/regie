// Les publications dont Régie ne connaît pas la vidéo : l'utilisateur la dit, ou les met de côté.
import { EyeOff } from 'lucide-react';
import { useState } from 'react';
import { Bouton, BoutonIcone } from '../../composants/Bouton.tsx';
import { useLecture } from '../../donnees/useLecture.ts';
import type { PublicationVue } from '../../plateforme/contrat/PublicationVue.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/metricool.ts';
import { Publication } from './Publication.tsx';
import type { LectureMetricool } from './useMetricool.ts';

/** Un an de publications arrive d'un coup à la première lecture. */
const MONTREES = 20;

export function ARelier({ publications, metricool: { relier, enGeste }, choisir }: { publications: PublicationVue[]; metricool: LectureMetricool; choisir: (une: PublicationVue) => void }) {
	const videos = useLecture({ type: 'videos' }).donnees;
	const [montrees, setMontrees] = useState(MONTREES);
	const proposees = publications.filter(({ video }) => video !== null);
	const autres = publications.filter(({ video }) => video === null);
	const rangees = [...proposees, ...autres];
	const suite = Math.min(MONTREES, rangees.length - montrees);
	const mettreDeCote = (lesquelles: PublicationVue[]) => relier(Object.fromEntries(lesquelles.map(({ publication }) => [publication, null])), T.misesDeCote(lesquelles.length));
	return (
		<section>
			<h2>{fr(T.aRelier(publications.length))}</h2>
			<p className="discret">{fr(T.RELIER_AIDE)}</p>
			<div className="tout">
				{proposees.length > 0 && <Bouton aria-disabled={enGeste || undefined} onClick={() => relier(Object.fromEntries(proposees.map(({ publication, video }) => [publication, video])), T.reliees(proposees.length))}>{T.accepter(proposees.length)}</Bouton>}
				{autres.length > 1 && <Bouton aria-disabled={enGeste || undefined} onClick={() => mettreDeCote(autres)}>{T.toutDeCote(autres.length, proposees.length > 0)}</Bouton>}
			</div>
			<ul className="publications">
				{rangees.slice(0, montrees).map((une) => {
					const titre = videos?.find(({ id }) => id === une.video)?.titre;
					return (
						<Publication key={une.publication} publication={une} precision={titre && T.peutEtre(titre)}>
							{titre !== undefined && <Bouton aria-disabled={enGeste || undefined} onClick={() => relier({ [une.publication]: une.video }, T.reliees(1))}>{T.OUI}</Bouton>}
							<Bouton onClick={() => choisir(une)}>{titre === undefined ? T.CHOISIR : T.UNE_AUTRE}</Bouton>
							<BoutonIcone icone={EyeOff} nom={T.DE_COTE} aria-disabled={enGeste || undefined} onClick={() => mettreDeCote([une])} />
						</Publication>
					);
				})}
			</ul>
			{suite > 0 && <Bouton genre="lien" onClick={() => setMontrees(montrees + MONTREES)}>{T.suivantes(suite)}</Bouton>}
		</section>
	);
}
