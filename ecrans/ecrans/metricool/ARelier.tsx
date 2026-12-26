// Les publications dont Régie croit reconnaître la vidéo : l'utilisateur dit si c'est elle.
import { Bouton } from '../../composants/Bouton.tsx';
import type { PublicationVue } from '../../plateforme/contrat/PublicationVue.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/metricool.ts';
import { Lignes, type PropsLignes } from './Lignes.tsx';
import { garder } from './Publication.tsx';

/** Celles qui sont seules à vouloir leur vidéo sur chacun de leurs réseaux : acceptées ensemble, les autres se contrediraient. */
function sansDoublon(proposees: PublicationVue[]): PublicationVue[] {
	const places = ({ video, reseaux }: PublicationVue) => Object.entries(reseaux).filter(([, ici]) => ici.etat !== 'echouee').map(([reseau]) => `${video} ${reseau}`);
	const demandes = new Map<string, number>();
	for (const place of proposees.flatMap(places)) demandes.set(place, (demandes.get(place) ?? 0) + 1);
	return proposees.filter((une) => places(une).every((place) => demandes.get(place) === 1));
}

export function ARelier({ publications, metricool, choisir }: PropsLignes) {
	const acceptables = sansDoublon(publications);
	const accepter = (bouton: HTMLElement) => metricool.relier(Object.fromEntries(acceptables.map(({ publication, video }) => [publication, video])), T.reliees(acceptables.length), garder(bouton));
	return (
		<section>
			<h2>{fr(T.aRelier(publications.length))}</h2>
			<p className="discret">{fr(T.RELIER_AIDE)}</p>
			{(acceptables.length > 1 || publications.length === 1) && <Bouton aria-disabled={metricool.enGeste || undefined} onClick={({ currentTarget }) => accepter(currentTarget)}>{T.accepter(acceptables.length, publications.length)}</Bouton>}
			<Lignes publications={publications} metricool={metricool} choisir={choisir} />
		</section>
	);
}
