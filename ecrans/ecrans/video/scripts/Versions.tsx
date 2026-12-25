// Une version gardée, montrée avant d'être reprise.
import { Bouton } from '../../../composants/Bouton.tsx';
import { Zone } from '../../../composants/Zone.tsx';
import { useLecture } from '../../../donnees/useLecture.ts';
import type { VersionTexte } from '../../../plateforme/contrat/VersionTexte.ts';
import { FERMER } from '../../../textes/composants.ts';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/scripts.ts';
import { jourHeure } from '../../../textes/temps.ts';

type Props = { video: string; chemin: string; version: VersionTexte; fermer: () => void; reprendre: ((contenu: string) => void) | null };

export function VersionGardee({ video, chemin, version, fermer, reprendre }: Props) {
	const { donnees, etat, reessayer } = useLecture({ type: 'lire_version', video, chemin, version: version.id });
	const titre = fr(T.versionDu(jourHeure(version.le)));
	return (
		<section className="version-gardee" aria-label={titre}>
			<h3>{titre}</h3>
			<Zone etat={etat} vide={donnees === undefined} siVide={null} reessayer={reessayer}><pre className="defile texte-libre" tabIndex={0}>{donnees}</pre></Zone>
			<div className="boutons">
				<Bouton onClick={fermer}>{FERMER}</Bouton>
				{reprendre && donnees !== undefined && <Bouton genre="fort" onClick={() => reprendre(donnees)}>{T.REPRENDRE_VERSION}</Bouton>}
			</div>
		</section>
	);
}
