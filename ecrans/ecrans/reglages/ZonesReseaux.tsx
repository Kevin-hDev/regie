// Ce que Régie sait des boutons des réseaux, en lecture seule.
import { NomReseau } from '../../composants/Logo.tsx';
import { RESEAUX } from '../../plateforme/contrat/reseaux.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/zones.ts';

export function ZonesReseaux() {
	return (
		<section aria-label={T.TITRE}>
			<h2>{fr(T.TITRE)}</h2>
			<p>{fr(T.PHRASE_REGLAGES)}</p>
			<ul className="rangees">
				{RESEAUX.filter(({ zones }) => zones.length > 0).map(({ reseau, lu_le }) => (
					<li key={reseau}><span className="nom"><span><NomReseau reseau={reseau} /></span></span><span className="discret petit">{fr(T.luLe(lu_le))}</span></li>
				))}
			</ul>
			<p className="discret petit">{fr(T.NOTE_REGLAGES)}</p>
		</section>
	);
}
