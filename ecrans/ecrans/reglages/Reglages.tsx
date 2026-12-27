import { Ecran } from '../../coquille/Ecran.tsx';
import { RechercheGlobale } from '../../coquille/RechercheGlobale.tsx';
import { Zone } from '../../composants/Zone.tsx';
import { useLecture } from '../../donnees/useLecture.ts';
import { TITRES } from '../../textes/ecrans.ts';
import { APropos } from './APropos.tsx';
import { Comptes } from './Comptes.tsx';
import { ConnecterIa } from './ConnecterIa.tsx';
import { DossierRegie } from './DossierRegie.tsx';
import { Dossiers } from './Dossiers.tsx';
import { Ecoute } from './Ecoute.tsx';
import { Etapes } from './Etapes.tsx';
import { Historique } from './Historique.tsx';
import { Journal } from './Journal.tsx';
import { Langue } from './Langue.tsx';
import { ZonesReseaux } from './ZonesReseaux.tsx';
import './reglages.css';

export function Reglages() {
	const { donnees, etat, reessayer } = useLecture({ type: 'demarrage' });
	return (
		<Ecran titre={TITRES.reglages} outils={<RechercheGlobale />}>
			<Zone etat={etat} vide={!donnees?.atelier} siVide={null} reessayer={reessayer}>
				{donnees?.atelier && (
					<div className="reglages">
						<Dossiers sources={donnees.atelier.sources} />
						<Comptes comptes={donnees.atelier.fiche.comptes} />
						<Etapes listes={donnees.atelier.fiche.listes} vide={donnees.modeles.find(({ modele }) => modele === 'vide')?.liste} />
						<ZonesReseaux />
						<Ecoute />
						<ConnecterIa />
						<Langue />
						<DossierRegie demarrage={donnees} />
						<Historique />
						<Journal />
						<APropos version={donnees.version_appli} />
					</div>
				)}
			</Zone>
		</Ecran>
	);
}
