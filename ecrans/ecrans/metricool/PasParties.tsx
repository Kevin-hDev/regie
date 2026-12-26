// Ce que Metricool n'a pas réussi à publier : Régie le dit, l'utilisateur le relance là-bas.
import { EyeOff } from 'lucide-react';
import { BoutonIcone } from '../../composants/Bouton.tsx';
import type { PublicationVue } from '../../plateforme/contrat/PublicationVue.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/metricool.ts';
import { garder, Publication } from './Publication.tsx';
import type { LectureMetricool } from './useMetricool.ts';

export const PasParties = ({ publications, metricool: { relier, enGeste } }: { publications: PublicationVue[]; metricool: LectureMetricool }) => (
	<section>
		<h2>{fr(T.pasParties(publications.length))}</h2>
		<p className="discret">{fr(T.PAS_PARTIES_AIDE)}</p>
		<ul className="publications">
			{publications.map((une) => (
				<Publication key={une.publication} publication={une}>
					<BoutonIcone icone={EyeOff} nom={T.DE_COTE} aria-disabled={enGeste || undefined} onClick={({ currentTarget }) => relier({ [une.publication]: null }, T.misesDeCote(1), garder(currentTarget))} />
				</Publication>
			))}
		</ul>
	</section>
);
