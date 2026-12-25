// Ce qui a été trouvé sur un point, une phrase par constat. Un passage figé y mène.
import { Bouton } from '../../../composants/Bouton.tsx';
import type { Compte } from '../../../plateforme/contrat/Compte.ts';
import type { PointControle } from '../../../plateforme/contrat/PointControle.ts';
import { ETATS, direConstat, nomReseau } from '../../../textes/controle.ts';
import { fr } from '../../../textes/francais.ts';
import { motsDe } from '../../bibliotheque/alertes.ts';

type Props = { point: PointControle; compte: Compte | null; /** null : la vidéo ne se lit pas ici. */ montrer?: ((secondes: number) => void) | null };

export function Constats({ point: { etat, constats }, compte, montrer = null }: Props) {
	if (constats.length === 0) return etat === 'pas_verifie' ? <p>{fr(ETATS.pas_verifie)}</p> : null;
	// Laissé tel quel, ce point n'attend plus qu'on le regarde.
	const dits = etat === 'ecarte' ? constats.filter(({ type }) => type !== 'a_regarder') : constats;
	return dits.length > 0 && (
		<ul className="constats">
			{dits.map((constat, rang) => {
				const texte = direConstat(constat, (reseau) => nomReseau(reseau, compte), (alerte) => motsDe(alerte).phrase);
				return <li key={rang}>{constat.type === 'fige' && montrer ? <Bouton genre="lien" onClick={() => montrer(constat.debut_s)}>{texte}</Bouton> : fr(texte)}</li>;
			})}
		</ul>
	);
}
